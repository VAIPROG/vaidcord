mod control;
mod media;
type AudioRooms = std::collections::HashMap<u64, broadcast::Sender<(u64, axum::body::Bytes)>>;
mod fixtures;
mod workspace;
use workspace::channel;
mod identity;
mod rich;
mod scenario;
mod search;
use axum::{
    Json, Router,
    extract::{
        Path, State, WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    http::{HeaderMap, StatusCode},
    response::{Html, IntoResponse},
    routing::{get, post},
};
use serde_json::{Value, json};
use std::{
    collections::VecDeque,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
};
use tokio::sync::broadcast;

#[derive(Clone)]
struct Room {
    fixtures: Arc<Mutex<fixtures::Fixtures>>,
    controls: Arc<Mutex<control::Controls>>,
    bus: broadcast::Sender<Option<Value>>,
    messages: Arc<Mutex<workspace::Channels>>,
    audio: Arc<Mutex<AudioRooms>>,
    media: Arc<Mutex<media::Store>>,
}

type Failure = (StatusCode, Json<Value>);
fn error(status: StatusCode, code: u32, message: &str) -> Failure {
    (status, Json(json!({"code":code,"message":message})))
}

fn invalid() -> Failure {
    error(StatusCode::BAD_REQUEST, 50035, "Invalid Form Body")
}

async fn history(
    State(room): State<Room>,
    Path(id): Path<String>,
    axum::extract::Query(query): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> Result<Json<VecDeque<Value>>, Failure> {
    let number = |name: &str| {
        query
            .get(name)
            .map(|v| v.parse::<u64>().map_err(|_| invalid()))
            .transpose()
    };
    let (before, after, around) = (number("before")?, number("after")?, number("around")?);
    let limit = number("limit")?.unwrap_or(100);
    if !(1..=100).contains(&limit) || [before, after, around].into_iter().flatten().count() > 1 {
        return Err(invalid());
    }
    let rows = channel(&room, &id)?;
    let key = |m: &Value| m["id"].as_str().unwrap().parse::<u64>().unwrap();
    let rows: Vec<_> = rows
        .iter()
        .filter(|m| key(m) < before.unwrap_or(u64::MAX) && key(m) > after.unwrap_or(0))
        .collect();
    let limit = limit as usize;
    let end = rows.len().saturating_sub(limit);
    let start = if after.is_some() {
        end
    } else if let Some(mid) = around {
        rows.partition_point(|m| key(m) > mid)
            .saturating_sub(limit / 2)
            .min(end)
    } else {
        0
    };
    Ok(Json(
        rows.into_iter().skip(start).take(limit).cloned().collect(),
    ))
}

fn insert(room: &Room, id: &str, user: &str, body: &Value) -> Result<Json<Value>, Failure> {
    publish(room, id, room.profile(user), body, None)
}

fn publish(
    room: &Room,
    id: &str,
    author: Value,
    body: &Value,
    hook: Option<&str>,
) -> Result<Json<Value>, Failure> {
    static NEXT: AtomicU64 = AtomicU64::new(1000);
    let mut messages = channel(room, id)?;
    let stickers = room.media.lock().unwrap().stickers(
        messages.guild().as_str().ok_or_else(invalid)?,
        &body["sticker_ids"],
    )?;
    if body.get("sticker_items").is_some() {
        return Err(invalid());
    }
    rich::validate(body)?;
    let content = body["content"].as_str().unwrap_or_default();

    let mut message = json!({
        "id":NEXT.fetch_add(1, Ordering::Relaxed).to_string(), "channel_id":id,"guild_id":messages.guild(),
        "content":content,"type":0,"tts":false,"mention_everyone":false,"attachments":[],"embeds":body.get("embeds").cloned().unwrap_or(json!([])),"components":body.get("components").cloned().unwrap_or(json!([])),"mentions":[],
        "author":author
    });
    if !stickers.is_empty() {
        message["sticker_items"] = json!(stickers);
    }
    if let Some(reference) = body.get("message_reference") {
        let mid = reference["message_id"].as_str().ok_or_else(invalid)?;
        if reference.get("channel_id").is_some_and(|v| v != id) {
            return Err(invalid());
        }
        let mut target = messages
            .iter()
            .find(|m| m["id"] == mid)
            .cloned()
            .ok_or_else(|| error(StatusCode::NOT_FOUND, 10008, "Unknown Message"))?;
        target.as_object_mut().unwrap().remove("referenced_message");
        message["type"] = json!(19);
        message["message_reference"] =
            json!({"message_id":mid,"channel_id":id,"guild_id":messages.guild()});
        message["referenced_message"] = target;
    }
    if let Some(id) = hook {
        message["webhook_id"] = json!(id);
    }
    messages.push_front(message.clone());
    if messages.len() > 100
        && let Some(old) = messages.pop_back()
    {
        messages.forget_votes(old["id"].as_str().unwrap());
    }
    room.emit("MESSAGE_CREATE", message.clone());
    Ok(Json(message))
}

async fn send(
    State(room): State<Room>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, Failure> {
    insert(
        &room,
        &id,
        if headers.contains_key("authorization") {
            workspace::caller(&room, &headers)?
        } else if let Some(raw) = headers.get("x-mock-user") {
            let user = raw.to_str().map_err(|_| invalid())?;
            if user.parse::<u64>().unwrap_or_default() < 2 || room.profile(user)["bot"] == true {
                return Err(invalid());
            }
            user
        } else {
            "2"
        },
        &body,
    )
}

async fn inject(State(room): State<Room>, Json(body): Json<Value>) -> Result<Json<Value>, Failure> {
    let user = body["user_id"].as_str().ok_or_else(invalid)?;
    if room.profile(user)["bot"] == true
        || !user.bytes().all(|b| b.is_ascii_digit())
        || user.starts_with('0')
        || user.parse::<u64>().unwrap_or(0) < 2
    {
        return Err(invalid());
    }
    insert(
        &room,
        body["channel_id"].as_str().ok_or_else(invalid)?,
        user,
        &body,
    )
}

async fn reset(State(room): State<Room>, Json(body): Json<Value>) -> Result<Json<Value>, Failure> {
    let mut messages = channel(&room, body["channel_id"].as_str().ok_or_else(invalid)?)?;
    let count = messages.len();
    messages.reset();
    room.record(
        "CHANNEL_RESET",
        json!({"channel_id":body["channel_id"],"removed":count}),
    );
    Ok(Json(json!({"removed": count})))
}

async fn message(
    State(room): State<Room>,
    Path((id, mid)): Path<(String, String)>,
    method: axum::http::Method,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> Result<axum::response::Response, Failure> {
    access(
        &room,
        &id,
        &mid,
        method,
        if headers.contains_key("authorization") {
            workspace::caller(&room, &headers)?
        } else if let Some(raw) = headers.get("x-mock-user") {
            let user = raw.to_str().map_err(|_| invalid())?;
            if user.parse::<u64>().unwrap_or_default() < 2 || room.profile(user)["bot"] == true {
                return Err(invalid());
            }
            user
        } else {
            "2"
        },
        &body,
        false,
    )
}

fn access(
    room: &Room,
    id: &str,
    mid: &str,
    method: axum::http::Method,
    caller: &str,
    body: &[u8],
    hook: bool,
) -> Result<axum::response::Response, Failure> {
    use axum::http::Method;
    let mut rows = channel(room, id)?;
    let index = rows
        .iter()
        .position(|row| row["id"] == mid && (!hook || row["webhook_id"] == caller))
        .ok_or_else(|| error(StatusCode::NOT_FOUND, 10008, "Unknown Message"))?;
    match method {
        Method::DELETE => {
            rows.remove(index);
            rows.forget_votes(mid);
            room.emit(
                "MESSAGE_DELETE",
                json!({"id":mid,"channel_id":id,"guild_id":rows.guild()}),
            );
            return Ok(StatusCode::NO_CONTENT.into_response());
        }
        Method::PATCH => {
            if rows[index]["author"]["id"] != caller {
                return Err(error(
                    StatusCode::FORBIDDEN,
                    50005,
                    "Cannot edit a message authored by another user",
                ));
            }
            let patch: Value = serde_json::from_slice(body).map_err(|_| invalid())?;
            let mut edited = rows[index].clone();
            let mut changed = false;
            for key in ["content", "components", "embeds"] {
                if let Some(value) = patch.get(key) {
                    edited[key] = value.clone();
                    changed = true;
                }
            }
            if !changed {
                return Err(invalid());
            }
            rich::validate(&edited)?;
            rows[index] = edited;
            room.emit("MESSAGE_UPDATE", rows[index].clone());
        }
        _ => {}
    }
    Ok(Json(&rows[index]).into_response())
}

async fn typing(
    State(room): State<Room>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<StatusCode, Failure> {
    let user = workspace::caller(&room, &headers)?;
    let guild = channel(&room, &id)?.guild();
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    room.emit(
        "TYPING_START",
        json!({"channel_id":id,"user_id":user,"guild_id":guild,"timestamp":timestamp}),
    );
    Ok(StatusCode::NO_CONTENT)
}

async fn pin(
    State(room): State<Room>,
    Path((id, mid)): Path<(String, String)>,
    method: axum::http::Method,
    headers: HeaderMap,
) -> Result<StatusCode, Failure> {
    workspace::caller(&room, &headers)?;
    let mut rows = channel(&room, &id)?;
    let row = rows
        .iter_mut()
        .find(|m| m["id"] == mid)
        .ok_or_else(|| error(StatusCode::NOT_FOUND, 10008, "Unknown Message"))?;
    let pinned = method == axum::http::Method::PUT;
    if row["pinned"].as_bool().unwrap_or(false) != pinned {
        row["pinned"] = json!(pinned);
        room.emit("MESSAGE_UPDATE", row.clone());
        room.emit(
            "CHANNEL_PINS_UPDATE",
            json!({"channel_id":id,"guild_id":row["guild_id"]}),
        );
    }
    Ok(StatusCode::NO_CONTENT)
}

struct VoicePeer {
    channel: u64,
    rooms: Arc<Mutex<AudioRooms>>,
    frames: Option<broadcast::Receiver<(u64, axum::body::Bytes)>>,
}

impl VoicePeer {
    fn subscribe(rooms: Arc<Mutex<AudioRooms>>, channel: u64) -> Self {
        let frames = rooms
            .lock()
            .unwrap()
            .entry(channel)
            .or_insert_with(|| broadcast::channel(32).0)
            .subscribe();
        Self {
            channel,
            rooms,
            frames: Some(frames),
        }
    }
}

impl Drop for VoicePeer {
    fn drop(&mut self) {
        // Also runs if the HTTP upgrade fails or the socket task is cancelled.
        let mut rooms = self.rooms.lock().unwrap();
        drop(self.frames.take());
        if rooms
            .get(&self.channel)
            .is_some_and(|tx| tx.receiver_count() == 0)
        {
            rooms.remove(&self.channel);
        }
    }
}

fn voice_upgrade(ws: WebSocketUpgrade, room: Room, channel: u64) -> axum::response::Response {
    // Queue the first frame even if the peer sends before on_upgrade runs.
    let peer = VoicePeer::subscribe(room.audio, channel);
    ws.max_message_size(1920)
        .max_frame_size(1920)
        .on_upgrade(move |socket| voice(socket, peer))
}

async fn voice(mut ws: WebSocket, mut subscription: VoicePeer) {
    static PEER: AtomicU64 = AtomicU64::new(1);
    let peer = PEER.fetch_add(1, Ordering::Relaxed);
    let frames = subscription.frames.as_mut().unwrap();
    loop {
        tokio::select! {
            incoming = ws.recv() => match incoming {
                Some(Ok(Message::Binary(bytes))) if bytes.len() == 1920 => {
                    if let Some(tx)=subscription.rooms.lock().unwrap().get(&subscription.channel){let _=tx.send((peer,bytes));}
                }
                Some(Ok(Message::Ping(_) | Message::Pong(_))) => {}
                _ => break,
            },
            frame = frames.recv() => match frame {
                Ok((sender, bytes)) if sender != peer => {
                    if !matches!(tokio::time::timeout(std::time::Duration::from_millis(500),ws.send(Message::Binary(bytes))).await,Ok(Ok(()))) { break; }
                }
                Err(broadcast::error::RecvError::Closed) => break,
                _ => {}
            }
        }
    }
}

#[tokio::main]
async fn main() {
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 18081))
        .await
        .unwrap_or_else(|error| {
            eprintln!("MockCord cannot listen on 127.0.0.1:18081. {error}");
            std::process::exit(1);
        });
    let room = Room {
        fixtures: Default::default(),
        messages: Arc::new(Mutex::new(workspace::initial())),
        audio: Default::default(),
        media: Default::default(),
        controls: Default::default(),
        bus: broadcast::channel(128).0,
    };
    let app = Router::new()
        .route("/api/v10/guilds/{id}/roles",get(fixtures::roles).post(fixtures::roles))
        .route("/api/v10/guilds/{id}/roles/{role}",get(fixtures::role).patch(fixtures::role).delete(fixtures::role))
        .route("/api/v10/guilds/{id}/members",get(fixtures::members))
        .route("/api/v10/guilds/{id}/members/{user}/roles/{role}",axum::routing::put(fixtures::assign).delete(fixtures::assign))
        .route("/api/v10/guilds/{id}/members/{user}",get(fixtures::member))
        .route("/api/v10/mock/guilds",post(fixtures::create).get(fixtures::list))
        .route("/api/v10/users/@me/guilds",get(fixtures::list))
        .route("/api/v10/mock/guilds/{id}/boosts",axum::routing::put(fixtures::boost))
        .route("/voice/{id}",get(|State(room):State<Room>,Path(id):Path<u64>,ws:WebSocketUpgrade|async move{
            let valid=room.messages.lock().unwrap().get(&id.to_string()).is_some_and(|c|c.info["type"]==2);
            if !valid{return Err(invalid())}
            Ok(voice_upgrade(ws,room,id))
        }))
        .route("/api/v10/guilds/{id}",get(fixtures::guild).patch(fixtures::guild))
        .route("/api/v10/guilds/{id}/invites",get(fixtures::invites))
        .route("/api/v10/channels/{id}/invites",get(fixtures::invites).post(fixtures::invites))
        .route("/api/v10/invites/{code}",get(fixtures::invite).delete(fixtures::invite))
        .route("/api/v10/guilds/{id}/templates",get(fixtures::templates).post(fixtures::templates))
        .route("/api/v10/guilds/templates/{code}",get(fixtures::templates))
        .route("/api/v10/guilds/{id}/templates/{code}",axum::routing::put(fixtures::templates).patch(fixtures::templates).delete(fixtures::templates))
        .route("/api/v10/oauth2/@me",get(identity::oauth))
        .route("/api/v10/oauth2/keys",get(identity::oauth))
        .route("/api/v10/oauth2/userinfo",get(identity::oauth))
        .route("/api/v10/oauth2/applications/@me",get(identity::oauth))
        .route("/api/v10/guilds/{id}/widget.png",get(identity::widget))
        .route("/api/v10/users/@me",get(control::me).patch(control::edit_me))
        .route("/api/v10/users/{id}",get(control::public_user))
        .route("/api/v10/guilds/{id}/channels",get(workspace::list).post(workspace::create))
        .route("/api/v10/channels/{id}",get(workspace::manage).patch(workspace::manage).delete(workspace::manage))
        .route("/api/v10/stage-instances/{id}",get(workspace::stage))
        .route("/api/v10/channels/{id}/typing",post(typing))
        .route("/api/v10/channels/{id}/messages/pins/{mid}",axum::routing::put(pin).delete(pin))
        .route("/api/v10/channels/{id}/pins/{mid}",axum::routing::put(pin).delete(pin))
        .route("/api/v10/channels/{id}/messages/{mid}/reactions/{emoji}/@me",axum::routing::put(workspace::reactions).delete(workspace::reactions))
        .route("/api/v10/channels/{id}/messages/{mid}/reactions/{emoji}",get(workspace::reactions).delete(workspace::reactions))
        .route("/api/v10/mock/bots",post(workspace::bot))
        .route("/api/v10/guilds/{id}/emojis",get(media::collection).post(media::collection))
        .route("/api/v10/guilds/{id}/stickers",get(media::collection).post(media::collection))
        .route("/mock-media/{id}",get(media::image))
        .route("/microphone.js", get(|| async { ([("content-type","text/javascript")],include_str!("microphone.js")) }))
        .route("/media.js", get(|| async { ([("content-type","text/javascript")],include_str!("media.js")) }))
        .route("/api/v10/mock/reaction",post(workspace::toggle))
        .route("/api/v10/mock/users",get(control::profiles))
        .route("/api/v10/guilds/{id}/messages/search",get(search::search))
        .route("/api/v10/mock/events",get(control::events))
        .route("/api/v10/mock/fsm",get(control::states).post(control::transition))
        .route("/api/v10/mock/fault",post(control::fault).get(control::pending))
        .route("/api/v10/mock/users/{id}",get(control::profile).patch(control::update))
        .route("/avatars/{id}/{key}",get(control::image))
        .route("/gateway",get(|State(room):State<Room>,ws:WebSocketUpgrade|async move{ws.on_upgrade(move |socket|control::gateway(socket,room))}))
        .route("/api/v10/gateway/bot",get(||async{Json(json!({"url":control::URL,"shards":1,"session_start_limit":{"total":1000,"remaining":1000,"reset_after":60000,"max_concurrency":1}}))}))
        .route("/runner.js", get(|| async { ([("content-type","text/javascript")],include_str!("runner.js")) }))
        .route("/signup.json", get(|| async { ([("content-type","application/json")],include_str!("../scenarios/signup.json")) }))
        .route("/appearance.css", get(|| async { ([("content-type","text/css")],include_str!("appearance.css")) }))
        .route("/appearance.js", get(|| async { ([("content-type","text/javascript")],include_str!("appearance.js")) }))
        .route("/api/v10/mock/click",post(rich::click))
        .route("/api/v10/interactions/{id}/{token}/callback",post(rich::callback))
        .route("/scenario.js", get(|| async { ([("content-type","text/javascript")],include_str!("scenario.js")) }))
        .route("/", get(|| async { Html(include_str!("index.html")) }))
        .route(
            "/favicon.svg",
            get(|| async {
                (
                    [("content-type", "image/svg+xml")],
                    include_str!("favicon.svg"),
                )
            }),
        )
        .route("/health", get(|| async { Json(json!({"mockcord":1})) }))
        .route("/api/v10/mock/wait", post(scenario::wait))
        .route("/api/v10/webhooks/{id}/{token}",get(scenario::fetch).post(scenario::execute))
        .route("/api/v10/webhooks/{id}/{token}/messages/{mid}",get(scenario::message).patch(scenario::message).delete(scenario::message))
        .route("/api/v10/mock/messages", post(inject))
        .route("/api/v10/mock/reset", post(reset))
        .route(
            "/api/v10/channels/{id}/messages/{mid}",
            get(message).patch(message).delete(message),
        )
        .route("/api/v10/channels/{id}/messages", get(history).post(send))
        .route(
            "/voice",
            get(
                |State(room): State<Room>, ws: WebSocketUpgrade| async move {
                    voice_upgrade(ws,room,0)
                },
            ),
        )
        .layer(axum::middleware::from_fn_with_state(room.clone(),control::inspect))
        .layer(axum::middleware::from_fn(
            |req: axum::extract::Request, next: axum::middleware::Next| async move {
                let headers = req.headers();
                if headers.get("host").is_none_or(|v| v != "127.0.0.1:18081")
                    || headers
                        .get("origin")
                        .is_some_and(|v| v != "http://127.0.0.1:18081")
                {
                    return StatusCode::FORBIDDEN.into_response();
                }
                let mut response = next.run(req).await;
                response
                    .headers_mut()
                    .insert("x-frame-options", "DENY".parse().unwrap());
                response
            },
        ))
        .with_state(room);
    println!("MockCord http://127.0.0.1:18081");
    axum::serve(listener, app).await.unwrap();
}

#[test]
fn voice_subscription_buffers_first_frame_and_releases_aborted_upgrades() {
    let rooms = Arc::new(Mutex::new(AudioRooms::new()));
    let mut first = VoicePeer::subscribe(rooms.clone(), 10);
    let second = VoicePeer::subscribe(rooms.clone(), 10);
    let other = VoicePeer::subscribe(rooms.clone(), 11);
    rooms.lock().unwrap()[&10]
        .send((7, axum::body::Bytes::from_static(b"first")))
        .unwrap();
    assert_eq!(first.frames.as_mut().unwrap().try_recv().unwrap().0, 7);
    drop(second);
    assert_eq!(rooms.lock().unwrap()[&10].receiver_count(), 1);
    drop(first);
    assert!(!rooms.lock().unwrap().contains_key(&10));
    drop(other);
    assert!(rooms.lock().unwrap().is_empty());
}
