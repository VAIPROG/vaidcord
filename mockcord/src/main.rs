use axum::{
    Json, Router,
    extract::{
        Path, State, WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    http::{HeaderMap, StatusCode},
    response::{Html, IntoResponse},
    routing::get,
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
    messages: Arc<Mutex<VecDeque<Value>>>,
    audio: broadcast::Sender<(u64, axum::body::Bytes)>,
}

type Failure = (StatusCode, Json<Value>);
fn channel(id: &str) -> Result<(), Failure> {
    if id != "123" {
        return Err((
            StatusCode::NOT_FOUND,
            Json(json!({"code":10003,"message":"Unknown Channel"})),
        ));
    }
    Ok(())
}

async fn history(
    State(room): State<Room>,
    Path(id): Path<String>,
) -> Result<Json<VecDeque<Value>>, Failure> {
    channel(&id)?;
    Ok(Json(room.messages.lock().unwrap().clone()))
}

async fn send(
    State(room): State<Room>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, Failure> {
    channel(&id)?;
    let content = body["content"].as_str().unwrap_or_default();
    if content.trim().is_empty() || content.chars().count() > 2000 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"code":50035,"message":"Invalid Form Body"})),
        ));
    }
    let bot = headers.contains_key("authorization");
    static NEXT: AtomicU64 = AtomicU64::new(1000);
    let mut messages = room.messages.lock().unwrap();
    let message = json!({
        "id":NEXT.fetch_add(1, Ordering::Relaxed).to_string(), "channel_id":id,"guild_id":"999",
        "content":content,"type":0,"tts":false,"mention_everyone":false,"attachments":[],"embeds":[],"mentions":[],
        "author":{"id":if bot {"1"} else {"2"}, "username":if bot {"VIA"} else {"Guest"}, "bot":bot}
    });
    messages.push_front(message.clone());
    messages.truncate(100);
    Ok(Json(message))
}

async fn voice(mut ws: WebSocket, room: Room) {
    static PEER: AtomicU64 = AtomicU64::new(1);
    let peer = PEER.fetch_add(1, Ordering::Relaxed);
    let mut frames = room.audio.subscribe();
    loop {
        tokio::select! {
            incoming = ws.recv() => match incoming {
                Some(Ok(Message::Binary(bytes))) if bytes.len() == 1920 => {
                    let _ = room.audio.send((peer,bytes));
                }
                Some(Ok(Message::Ping(_) | Message::Pong(_))) => {}
                _ => break,
            },
            frame = frames.recv() => match frame {
                Ok((sender, bytes)) if sender != peer => {
                    if ws.send(Message::Binary(bytes)).await.is_err() { break; }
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
        .expect("MockCord requires local port 18081");
    let app = Router::new()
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
        .route("/api/v10/channels/{id}/messages", get(history).post(send))
        .route(
            "/voice",
            get(
                |State(room): State<Room>, ws: WebSocketUpgrade| async move {
                    ws.max_message_size(1920)
                        .max_frame_size(1920)
                        .on_upgrade(move |socket| voice(socket, room))
                },
            ),
        )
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
        .with_state(Room {
            messages: Default::default(),
            audio: broadcast::channel(32).0,
        });
    println!("MockCord http://127.0.0.1:18081");
    axum::serve(listener, app).await.unwrap();
}
