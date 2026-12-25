//! Real HTTP requests to a loopback peer, one per resource method.
use crate::{Client, Config, resources::*};
use serde_json::json;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::time::Duration;

#[tokio::test]
async fn resource_contracts() {
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut config = Config::new("test");
    config.base_url = format!("http://{}/api", server.local_addr().unwrap());
    let client = Client::new(config);
    let peer = std::thread::spawn(move || {
        for row in include_str!("../../tools/routes.txt").lines() {
            let fields: Vec<_> = row.split_whitespace().collect();
            let (mut socket, _) = server.accept().unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut reader = BufReader::new(&socket);
            let mut path = fields[2].to_owned();
            let mut id = 101;
            while let Some(open) = path.find('{') {
                let end = path.find('}').unwrap();
                let sample=if path[open..end].ends_with("_code") || matches!(&path[open+1..end], "provider_type" | "provider_issued_user_id") { "a%2Fb%20%3F%23%25%E7%8C%AB".to_string() }else{id.to_string()};
                path.replace_range(open..=end, &sample);
                id += 1;
            }
            if fields.len() > 5 {
                let mut params = Vec::new();
                for spec in &fields[5..] {
                    let (name, kind) = spec.split_once(':').unwrap();
                    let value = match kind.trim_end_matches('!') {
                        "ids" => {
                            params.push(format!("{name}=42"));
                            "43"
                        }
                        "strings" => {
                            params.push(format!("{name}=a%2Bb"));
                            "cat"
                        }
                        "id" => "42",
                        "bool" => "false",
                        "uint" => "7",
                        "str" => "%D0%AF+%2B%26%E7%8C%AB",
                        _ => panic!("unknown query type"),
                    };
                    params.push(format!("{name}={value}"));
                }
                path.push('?');
                path.push_str(&params.join("&"));
            }
            let mut request = String::new();
            reader.read_line(&mut request).unwrap();
            assert_eq!(
                request,
                format!("{} /api/v10{path} HTTP/1.1\r\n", fields[1]),
                "{row}"
            );
            let mut size = 0;
            for line in Read::by_ref(&mut reader).lines() {
                let line = line.unwrap().to_lowercase();
                if line.is_empty() {
                    break;
                }
                if let Some(n) = line.strip_prefix("content-length: ") {
                    size = n.parse().unwrap();
                }
            }
            let mut data = vec![0; size];
            reader.read_exact(&mut data).unwrap();
            assert_eq!(
                data,
                if fields[3] == "body" {
                    br#"{"name":"test"}"#.as_slice()
                } else {
                    b""
                },
                "{row}"
            );
            let (status, body) = match fields[4] {
                "empty" => ("204 No Content", ""),
                "list" => ("200 OK", r#"[{"id":"42"}]"#),
                _ => ("200 OK", r#"{"id":"42"}"#),
            };
            write!(
                socket,
                "HTTP/1.1 {status}\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
        }
    });
    let payload = json!({"name":"test"});
    include!("resource_calls.in");
    peer.join().unwrap();
}

#[test]
fn typed_examples_decode_without_losing_snowflakes() {
    let models: serde_json::Value =
        serde_json::from_str(include_str!("../../tools/models.json")).unwrap();
    let example = |name: &str| models[name]["example"].clone();
    let stage: StageInstance = serde_json::from_value(example("StageInstance")).unwrap();
    assert_eq!(stage.id, "123456789012345678");
    assert_eq!(stage.discoverable_disabled, Some(false));
    assert_eq!(stage.guild_scheduled_event_id, None);
    let sticker: Sticker = serde_json::from_value(example("Sticker")).unwrap();
    assert_eq!(sticker.r#type, 2);
    let sound: SoundboardSound = serde_json::from_value(example("SoundboardSound")).unwrap();
    assert_eq!(sound.guild_id, None);
    assert_eq!(sound.volume, 0.75);
    let region: VoiceRegion = serde_json::from_value(example("VoiceRegion")).unwrap();
    assert!(region.optimal);
    let sku: SKU = serde_json::from_value(example("SKU")).unwrap();
    assert_eq!(sku.flags, 4);
}

#[test]
fn typed_subscription_keeps_id_arrays() {
    let models: serde_json::Value =
        serde_json::from_str(include_str!("../../tools/models.json")).unwrap();
    let sub: Subscription =
        serde_json::from_value(models["Subscription"]["example"].clone()).unwrap();
    assert_eq!(sub.sku_ids, ["123456789012345681"]);
    assert_eq!(sub.renewal_sku_ids, None);
    assert_eq!(sub.status, 0);
}
