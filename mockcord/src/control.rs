use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};
use std::collections::HashMap;

pub const URL: &str = "ws://127.0.0.1:18081/gateway";

#[derive(Default)]
pub struct Controls {
    pub pending: VecDeque<rich::Pending>,
    log: VecDeque<Value>,
    states: VecDeque<(String, Value)>,
    pub(super) profiles: HashMap<String, Value>,
    images: HashMap<String, (String, Vec<u8>)>,
    seq: u64,
    drop_next: bool,
    http: Option<u16>,
    indexing: Option<(u64, u64)>,
}

impl Room {
    pub fn profile(&self, id: &str) -> Value {
        let mut user = self.local_profile(id);
        user.as_object_mut().unwrap().remove("bio");
        user.as_object_mut().unwrap().remove("status");
        user
    }

    pub(super) fn local_profile(&self, id: &str) -> Value {
        self.controls.lock().unwrap().profiles.get(id).cloned().unwrap_or_else(||json!({
            "id":id,"username":if id=="1" {"VIA"} else {"Guest"},"bot":id=="1","avatar":null,"global_name":null,"discriminator":"0"
        }))
    }

    pub fn record(&self, kind: &str, data: Value) {
        let mut c = self.controls.lock().unwrap();
        c.seq += 1;
        let seq = c.seq;
        let time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        c.log
            .push_front(json!({"id":seq,"time":time,"type":kind,"data":data}));
        c.log.truncate(100);
    }

    pub fn emit(&self, kind: &str, data: Value) {
        self.record(kind, data.clone());
        let _ = self.bus.send(Some(json!({"op":0,"t":kind,"d":data})));
    }
}

pub async fn events(State(room): State<Room>) -> Json<VecDeque<Value>> {
    Json(room.controls.lock().unwrap().log.clone())
}

pub async fn profile(State(room): State<Room>, Path(id): Path<String>) -> Json<Value> {
    Json(room.local_profile(&id))
}

pub async fn public_user(
    State(room): State<Room>,
    Path(id): Path<String>,
) -> Result<Json<Value>, Failure> {
    if !matches!(id.as_str(), "1" | "2")
        && !room.controls.lock().unwrap().profiles.contains_key(&id)
    {
        return Err(error(StatusCode::NOT_FOUND, 10013, "Unknown User"));
    }
    Ok(Json(room.profile(&id)))
}

pub async fn image(
    State(room): State<Room>,
    Path((id, key)): Path<(String, String)>,
) -> axum::response::Response {
    let c = room.controls.lock().unwrap();
    if c.profiles.get(&id).is_some_and(|p| p["avatar"] == key)
        && let Some((mime, bytes)) = c.images.get(&id)
    {
        return (
            [
                ("content-type", mime.as_str()),
                ("x-content-type-options", "nosniff"),
                ("cache-control", "no-store"),
            ],
            bytes.clone(),
        )
            .into_response();
    }
    StatusCode::NOT_FOUND.into_response()
}

pub async fn update(
    State(room): State<Room>,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, Failure> {
    if id.parse::<u64>().unwrap_or(0) == 0
        || !id.bytes().all(|b| b.is_ascii_digit())
        || id.starts_with('0')
        || !body.is_object()
    {
        return Err(invalid());
    }
    let mut user = room.local_profile(&id);
    let guild = body
        .get("guild_id")
        .map_or(Some("999"), Value::as_str)
        .ok_or_else(invalid)?;
    if let Some(status) = body.get("status") {
        if !matches!(
            status.as_str(),
            Some("online" | "idle" | "dnd" | "invisible" | "offline")
        ) || !fixtures::exists(&room, guild)
        {
            return Err(invalid());
        }
        user["status"] = status.clone();
    }
    for (field, limit) in [("global_name", 32), ("bio", 190)] {
        if let Some(raw) = body.get(field) {
            let text = if raw.is_null() {
                ""
            } else {
                raw.as_str().ok_or_else(invalid)?.trim()
            };
            if text.encode_utf16().count() > limit {
                return Err(invalid());
            }
            if field == "bio" && text.is_empty() {
                user.as_object_mut().unwrap().remove(field);
            } else {
                user[field] = if text.is_empty() {
                    Value::Null
                } else {
                    json!(text)
                };
            }
        }
    }
    if let Some(name) = body.get("username") {
        let text = name.as_str().ok_or_else(invalid)?.trim();
        if text.is_empty() || text.chars().count() > 32 {
            return Err(invalid());
        }
        user["username"] = json!(text);
    }
    let mut c = room.controls.lock().unwrap();
    if c.profiles.len() >= 64 && !c.profiles.contains_key(&id) {
        return Err(invalid());
    }
    if let Some(avatar) = body.get("avatar") {
        if avatar.is_null() {
            user["avatar"] = Value::Null;
            c.images.remove(&id);
        } else {
            let (prefix, raw) = avatar
                .as_str()
                .ok_or_else(invalid)?
                .split_once(";base64,")
                .ok_or_else(invalid)?;
            let bytes = STANDARD.decode(raw).map_err(|_| invalid())?;
            let mime = match prefix {
                "data:image/png" if bytes.starts_with(b"\x89PNG\r\n\x1a\n") => "image/png",
                "data:image/jpeg" if bytes.starts_with(&[255, 216, 255]) => "image/jpeg",
                "data:image/webp"
                    if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") =>
                {
                    "image/webp"
                }
                _ => return Err(invalid()),
            };
            if bytes.len() > 131072 {
                return Err(invalid());
            }
            static NEXT: AtomicU64 = AtomicU64::new(1);
            user["avatar"] = json!(format!("{:032x}", NEXT.fetch_add(1, Ordering::Relaxed)));
            c.images.insert(id.clone(), (mime.into(), bytes));
        }
    }
    c.profiles.insert(id.clone(), user.clone());
    drop(c);
    let local = user.clone();
    user.as_object_mut().unwrap().remove("bio");
    user.as_object_mut().unwrap().remove("status");
    for channel in room.messages.lock().unwrap().values_mut() {
        for msg in channel
            .history
            .iter_mut()
            .filter(|m| m["author"]["id"] == id)
        {
            msg["author"] = user.clone();
        }
    }
    if user["bot"] == true {
        room.emit("USER_UPDATE", user.clone());
    } else {
        room.record("USER_PROFILE", user.clone());
    }
    if let Some(status) = body.get("status") {
        let public = if status == "invisible" {
            json!("offline")
        } else {
            status.clone()
        };
        room.emit("PRESENCE_UPDATE",json!({"guild_id":guild,"user":{"id":id},"status":public,"activities":[],"client_status":{}}));
    }
    Ok(Json(local))
}

pub async fn fault(
    State(room): State<Room>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, Failure> {
    let mut c = room.controls.lock().unwrap();
    match body["kind"].as_str() {
        Some("drop_connection") => {
            if body["next"] == true {
                c.drop_next = true;
            } else {
                let _ = room.bus.send(None);
            }
        }
        Some("http_error") => {
            let status = body["status"].as_u64().ok_or_else(invalid)?;
            if !matches!(status, 403 | 429 | 500 | 503) {
                return Err(invalid());
            }
            c.http = Some(status as u16);
        }
        Some("index_pending") => {
            let count = body["count"]
                .as_u64()
                .filter(|n| (1..=20).contains(n))
                .ok_or_else(invalid)?;
            let delay = body["retry_after"]
                .as_u64()
                .filter(|n| *n <= 60)
                .ok_or_else(invalid)?;
            c.indexing = Some((count, delay));
        }
        Some("clear") => {
            c.indexing = None;
            c.http = None;
            c.drop_next = false;
        }
        _ => return Err(invalid()),
    }
    drop(c);
    room.record(
        "FAULT_CONTROL",
        json!({"kind":body["kind"],"status":body["status"],"next":body["next"]}),
    );
    Ok(Json(json!({"ok":true})))
}

pub async fn inspect(
    State(room): State<Room>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    let path = req.uri().path().to_owned();
    let search = path.starts_with("/api/v10/guilds/")
        && path.ends_with("/messages/search")
        && req.method() == "GET";
    if !(search || path.starts_with("/api/v10/channels/"))
        || !req.headers().contains_key("authorization")
    {
        return next.run(req).await;
    }
    let method = req.method().to_string();
    let (status, pending) = {
        let mut c = room.controls.lock().unwrap();
        if search {
            let delay = c.indexing.map(|(count, delay)| {
                c.indexing = (count > 1).then_some((count - 1, delay));
                delay
            });
            (None, delay)
        } else {
            (c.http.take(), None)
        }
    };
    let response = if let Some(delay) = pending {
        (StatusCode::ACCEPTED,Json(json!({"code":110000,"message":"Index not ready","documents_indexed":0,"retry_after":delay}))).into_response()
    } else if let Some(code) = status {
        (StatusCode::from_u16(code).unwrap(),Json(json!({"message":"MockCord injected error","code":if code==403 {50013}else{0},"retry_after":0.1,"global":false}))).into_response()
    } else {
        next.run(req).await
    };
    room.record("REST",json!({"method":method,"path":path,"status":response.status().as_u16(),"injected":status.is_some() || pending.is_some()}));
    response
}

pub async fn gateway(mut ws: WebSocket, room: Room) {
    let mut events = room.bus.subscribe();
    let mut seq = 0u64;
    let mut ready = false;
    let mut own_id = String::from("1");
    let mut last_members: Option<std::time::Instant> = None;
    if ws
        .send(Message::Text(
            json!({"op":10,"d":{"heartbeat_interval":10000}})
                .to_string()
                .into(),
        ))
        .await
        .is_err()
    {
        return;
    }
    loop {
        let mut packet = tokio::select! {
            incoming=ws.recv()=> {
                let text=match incoming {
                    Some(Ok(Message::Text(text)))=>text,
                    Some(Ok(Message::Ping(_) | Message::Pong(_)))=>continue,
                    _=>break,
                };
                let Ok(frame)=serde_json::from_str::<Value>(&text) else {break};
                match frame["op"].as_u64() {
                    Some(1)=>json!({"op":11,"d":null}),
                    Some(2) if !ready=>{
                        ready=true;
                        let Ok(id)=workspace::identity(&room,frame["d"]["token"].as_str().unwrap_or_default()) else {
                            let _=ws.send(Message::Close(Some(axum::extract::ws::CloseFrame{code:4004,reason:"Unknown local bot".into()}))).await;
                            break
                        };
                        own_id=id.to_owned();
                        room.record("READY",json!({"bot_id":id}));
                        json!({"op":0,"t":"READY","d":{"v":10,"session_id":"mockcord","resume_gateway_url":URL,"user":room.profile(id),"guilds":fixtures::all(&room),"application":{"id":id,"flags":0}}})
                    }
                    Some(8) if ready && frame["d"]["guild_id"].as_str().is_some_and(|id|fixtures::exists(&room,id))=>{
                        let nonce=&frame["d"]["nonce"];
                        let elapsed=last_members.map(|t|t.elapsed().as_secs_f64()).unwrap_or(1.0);
                        if elapsed<1.0{
                            json!({"op":0,"t":"RATE_LIMITED","d":{"opcode":8,"retry_after":1.0-elapsed,"meta":{"guild_id":frame["d"]["guild_id"],"nonce":nonce}}})
                        }else{
                            last_members=Some(std::time::Instant::now());
                            let users=profiles(State(room.clone())).await.0;
                            let query=frame["d"]["query"].as_str().unwrap_or_default().to_lowercase();
                            let limit=frame["d"]["limit"].as_u64().filter(|v| *v>0).unwrap_or(1000);
                            let members:Vec<_>=users.iter().filter(|u|u["username"].as_str().unwrap_or_default().to_lowercase().starts_with(&query))
                                .take(limit as usize).map(|u|json!({"user":room.profile(u["id"].as_str().unwrap()),"roles":[]})).collect();
                            json!({"op":0,"t":"GUILD_MEMBERS_CHUNK","d":{"guild_id":frame["d"]["guild_id"],"chunk_index":0,"chunk_count":1,"members":members,"nonce":nonce}})
                        }
                    }
                    Some(6) if !ready=>{
                        let Ok(id)=workspace::identity(&room,frame["d"]["token"].as_str().unwrap_or_default()) else { break };
                        own_id=id.to_owned();
                        ready=true;
                        seq=frame["d"]["seq"].as_u64().unwrap_or_default();
                        room.record("RESUMED",json!({}));
                        json!({"op":0,"t":"RESUMED","d":{}})
                    }
                    _=>continue
                }
            },
            event=events.recv()=>match event {
                Ok(Some(data)) if ready && data["t"]=="INTERACTION_CREATE" && data["d"]["application_id"]!=own_id=>continue,
                Ok(Some(data)) if ready && data["t"]=="USER_UPDATE" && data["d"]["id"]!=own_id=>continue,
                Ok(Some(data)) if ready=>data,
                Ok(Some(_))=>continue,
                _=>break
            }
        };
        if packet["op"] == 0 {
            seq = seq.saturating_add(1);
            packet["s"] = json!(seq);
        }
        let identified = packet["t"] == "READY" || packet["t"] == "RESUMED";
        if ws
            .send(Message::Text(packet.to_string().into()))
            .await
            .is_err()
        {
            break;
        }
        if identified && std::mem::take(&mut room.controls.lock().unwrap().drop_next) {
            break;
        }
    }
    room.record("GATEWAY_DISCONNECT", json!({"sequence":seq}));
}

pub async fn profiles(State(room): State<Room>) -> Json<Vec<Value>> {
    let mut rows = vec![room.local_profile("1"), room.local_profile("2")];
    let c = room.controls.lock().unwrap();
    rows.extend(
        c.profiles
            .iter()
            .filter(|(id, _)| !matches!(id.as_str(), "1" | "2"))
            .map(|(_, row)| row.clone()),
    );
    rows.sort_by_key(|row| {
        row["id"]
            .as_str()
            .unwrap_or_default()
            .parse::<u64>()
            .unwrap_or_default()
    });
    Json(rows)
}

pub async fn me(State(room): State<Room>, headers: HeaderMap) -> Result<Json<Value>, Failure> {
    Ok(Json(room.profile(workspace::caller(&room, &headers)?)))
}

pub async fn edit_me(
    room: State<Room>,
    headers: HeaderMap,
    body: Json<Value>,
) -> Result<Json<Value>, Failure> {
    let mut data = body.0;
    if let Some(fields) = data.as_object_mut() {
        fields.retain(|k, _| matches!(k.as_str(), "avatar" | "username"));
    }
    let id = workspace::caller(&room, &headers)?;
    let _ = update(room.clone(), Path(id.into()), Json(data)).await?;
    Ok(Json(room.0.profile(id)))
}

pub async fn pending(State(room): State<Room>) -> Json<Value> {
    let c = room.controls.lock().unwrap();
    Json(
        json!({"status":c.http,"index_pending":c.indexing.map(|v|v.0),"drop_next":c.drop_next,"connections":room.bus.receiver_count()}),
    )
}

/// Resolve identity from stored messages and accept only state labels from a bot.
pub async fn transition(
    State(room): State<Room>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, Failure> {
    let channel_id = body["channel_id"].as_str().ok_or_else(invalid)?;
    let message_id = body["message_id"].as_str().ok_or_else(invalid)?;
    let scope = body["scope"].as_str().ok_or_else(invalid)?;
    if !matches!(scope, "member" | "user" | "guild" | "channel") {
        return Err(invalid());
    }
    for name in ["before", "after"] {
        match body.get(name) {
            Some(Value::Null) => (),
            Some(Value::String(s)) if !s.is_empty() && s.len() <= 256 => (),
            _ => return Err(invalid()),
        }
    }
    let messages = channel(&room, channel_id)?;
    let message = messages
        .iter()
        .find(|m| m["id"] == message_id && m["author"]["bot"] == false)
        .ok_or_else(|| error(StatusCode::NOT_FOUND, 10008, "Unknown Message"))?;
    let user = &message["author"]["id"];
    let guild = &message["guild_id"];
    let key = match scope {
        "member" => format!("member:{guild}:{user}"),
        "user" => format!("user:{user}"),
        "channel" => format!("channel:{channel_id}"),
        _ => format!("guild:{guild}"),
    };
    let row = json!({"channel_id":channel_id,"message_id":message_id,"scope":scope,
        "user_id":user,"guild_id":guild,"before":body["before"],"after":body["after"]});
    let mut c = room.controls.lock().unwrap();
    c.states.retain(|(id, _)| *id != key);
    c.states.push_front((key, row.clone()));
    c.states.truncate(64);
    drop(c);
    room.record("FSM_STEP", row.clone());
    Ok(Json(row))
}

pub async fn states(State(room): State<Room>) -> Json<Vec<Value>> {
    Json(
        room.controls
            .lock()
            .unwrap()
            .states
            .iter()
            .map(|(_, v)| v.clone())
            .collect(),
    )
}
