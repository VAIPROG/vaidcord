//! A single-purpose Discord peer for local_voice. All IDs and keys are local.
use davey::{DaveSession, MediaType, ProposalsOperationType};
use futures_util::{SinkExt, StreamExt};
use openmls::prelude::{tls_codec::Serialize, *};
use openmls_basic_credential::SignatureKeyPair;
use openmls_rust_crypto::OpenMlsRustCrypto;
use serde_json::{Value, json};
use std::num::NonZeroU16;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream, UdpSocket},
};
use tokio_tungstenite::{WebSocketStream, accept_async, tungstenite::Message};
use vaidcord::voice::{
    MODE_AES256_GCM, SILENCE_FRAME, build_rtp_header, create_voice_box, opus::Decoder,
};

type Socket = WebSocketStream<TcpStream>;
async fn send(socket: &mut Socket, payload: Value) {
    socket
        .send(Message::Text(payload.to_string()))
        .await
        .unwrap();
}
async fn read(socket: &mut Socket, op: u8) -> Value {
    loop {
        let packet = socket.next().await.unwrap().unwrap();
        let value: Value = serde_json::from_str(packet.to_text().unwrap()).unwrap();
        if value["op"] == op {
            return value["d"].clone();
        }
    }
}
async fn accept(listener: &TcpListener) -> Socket {
    accept_async(listener.accept().await.unwrap().0)
        .await
        .unwrap()
}

pub async fn serve(listener: TcpListener) {
    let addr = listener.local_addr().unwrap();
    let (mut http, _) = listener.accept().await.unwrap();
    let mut headers = Vec::new();
    while !headers.ends_with(b"\r\n\r\n") {
        headers.push(http.read_u8().await.unwrap());
    }
    let body = json!({"url":format!("ws://{addr}")}).to_string();
    http.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",body.len()).as_bytes()).await.unwrap();
    drop(http);
    let mut gateway = accept(&listener).await;
    send(
        &mut gateway,
        json!({"op":10,"d":{"heartbeat_interval":60000}}),
    )
    .await;
    read(&mut gateway, 2).await;
    send(
        &mut gateway,
        json!({"op":0,"s":1,"t":"READY","d":{"session_id":"main","user":{"id":"30"}}}),
    )
    .await;
    let mut legs = Vec::new();
    for i in 0..2u64 {
        let channel = 20 + i;
        let guild = (10 + i).to_string();
        let request = read(&mut gateway, 4).await;
        assert_eq!(request["guild_id"], guild);
        assert_eq!(request["channel_id"], channel.to_string());
        assert_eq!(request["self_deaf"], i == 1);
        assert_eq!(request["self_mute"], i == 0);
        // Server update arrives first. Ignore another user's session.
        for (seq, name, data) in [
            (
                2,
                "VOICE_SERVER_UPDATE",
                json!({"guild_id":guild,"endpoint":format!("ws://{addr}"),"token":"local"}),
            ),
            (
                3,
                "VOICE_STATE_UPDATE",
                json!({"guild_id":guild,"channel_id":channel.to_string(),"user_id":"40","session_id":"other"}),
            ),
            (
                4,
                "VOICE_STATE_UPDATE",
                json!({"guild_id":guild,"channel_id":channel.to_string(),"user_id":"30","session_id":"mine"}),
            ),
        ] {
            send(&mut gateway, json!({"op":0,"s":seq+i*3,"t":name,"d":data})).await;
        }
        let ws = accept(&listener).await;
        legs.push(tokio::spawn(media(ws, channel)));
        if i == 0 {
            let unmute = read(&mut gateway, 4).await;
            assert_eq!(unmute["guild_id"], guild);
            assert_eq!(unmute["channel_id"], channel.to_string());
            assert_eq!(unmute["self_deaf"], false);
            assert_eq!(unmute["self_mute"], false);
        }
    }
    for guild in ["10", "11"] {
        let leave = read(&mut gateway, 4).await;
        assert_eq!(leave["guild_id"], guild);
        assert_eq!(leave["channel_id"], Value::Null);
    }
    for leg in legs {
        leg.await.unwrap();
    }
}

async fn media(mut ws: Socket, channel: u64) {
    let udp = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let id = read(&mut ws, 0).await;
    assert_eq!(id["session_id"], "mine");
    assert_eq!(id["max_dave_protocol_version"], 1);
    send(&mut ws, json!({"op":8,"d":{"heartbeat_interval":60000}})).await;
    send(&mut ws,json!({"op":2,"d":{"ssrc":33,"ip":"127.0.0.1","port":udp.local_addr().unwrap().port(),"modes":[MODE_AES256_GCM]}})).await;
    let mut buf = [0; 4096];
    let (n, addr) = udp.recv_from(&mut buf).await.unwrap();
    assert_eq!(n, 74);
    buf[1] = 2;
    buf[8..17].copy_from_slice(b"127.0.0.1");
    buf[72..74].copy_from_slice(&addr.port().to_be_bytes());
    udp.send_to(&buf[..74], addr).await.unwrap();
    assert_eq!(read(&mut ws, 1).await["data"]["port"], addr.port());
    let key = [channel as u8; 32];
    send(
        &mut ws,
        json!({"op":4,"d":{"mode":MODE_AES256_GCM,"secret_key":key,"dave_protocol_version":1}}),
    )
    .await;
    send(
        &mut ws,
        json!({"op":5,"d":{"ssrc":44,"user_id":"40","speaking":1}}),
    )
    .await;
    let mut peer = join_group(&mut ws, channel).await;
    let cipher = create_voice_box(MODE_AES256_GCM, &key).unwrap();
    let mut decoder = Decoder::new().unwrap();
    let mut pcm = Vec::new();
    for i in 0..45 {
        let (n, _) = udp.recv_from(&mut buf).await.unwrap();
        let (header, data) = cipher.open_packet(&buf[..n]).unwrap();
        assert_eq!(header.timestamp, i * 960);
        if i >= 40 {
            assert_eq!(data, SILENCE_FRAME);
            continue;
        }
        let opus = peer.decrypt(30, MediaType::AUDIO, &data).unwrap();
        pcm.extend(decoder.decode(Some(&opus), false).unwrap());
        if i == 10 && channel == 20 {
            let mut payload = peer.encrypt_opus(&opus).unwrap().into_owned();
            payload.extend([0, 0, 0, 4]);
            let mut h = build_rtp_header(120, 1, 960, 44);
            h[0] |= 0x20;
            let mut reply = h.to_vec();
            reply.extend(cipher.seal(&h, &payload, 99));
            // Tampering must be counted and discarded before DAVE sees this frame.
            let mut bad = reply.clone();
            bad[12] ^= 1;
            udp.send_to(&bad, addr).await.unwrap();
            udp.send_to(&reply, addr).await.unwrap();
        }
    }
    for (note, expected) in pcm.as_chunks::<38400>().0.iter().zip([523, 659]) {
        let crossings = note[9600..28800]
            .windows(3)
            .step_by(2)
            .filter(|w| w[0] <= 0 && w[2] > 0)
            .count();
        assert!((crossings * 5).abs_diff(expected) < 15);
    }
}

async fn join_group(ws: &mut Socket, channel: u64) -> DaveSession {
    let package = loop {
        if let Message::Binary(packet) = ws.next().await.unwrap().unwrap() {
            assert_eq!(packet[0], 26);
            break packet;
        }
    };
    let signer = SignatureKeyPair::new(
        Ciphersuite::MLS_128_DHKEMP256_AES128GCM_SHA256_P256.signature_algorithm(),
    )
    .unwrap();
    let sender = ExternalSender::new(
        signer.public().into(),
        BasicCredential::new(b"local".to_vec()).into(),
    )
    .tls_serialize_detached()
    .unwrap();
    let mut peer = DaveSession::new(NonZeroU16::MIN, 40, channel, None).unwrap();
    peer.set_external_sender(&sender).unwrap();
    let provider = OpenMlsRustCrypto::default();
    let kp = KeyPackageIn::tls_deserialize_exact_bytes(&package[1..])
        .unwrap()
        .validate(provider.crypto(), ProtocolVersion::Mls10)
        .unwrap();
    let add = ExternalProposal::new_add::<OpenMlsRustCrypto>(
        kp,
        GroupId::from_slice(&channel.to_be_bytes()),
        GroupEpoch::from(0),
        &signer,
        SenderExtensionIndex::new(0),
    )
    .unwrap();
    let proposals = VLBytes::new(add.tls_serialize_detached().unwrap())
        .tls_serialize_detached()
        .unwrap();
    let result = peer
        .process_proposals(ProposalsOperationType::APPEND, &proposals, Some(&[30, 40]))
        .unwrap()
        .unwrap();
    peer.process_commit(&result.commit).unwrap();
    peer.prepare_transition(0, 1).unwrap();
    let mut external = vec![0, 1, 25];
    external.extend(sender);
    ws.send(Message::Binary(external)).await.unwrap();
    let mut welcome = vec![0, 2, 30, 0, 7];
    welcome.extend(result.welcome.unwrap());
    ws.send(Message::Binary(welcome)).await.unwrap();
    assert_eq!(read(ws, 23).await["transition_id"], 7);
    send(ws, json!({"op":22,"d":{"transition_id":7}})).await;
    peer
}
