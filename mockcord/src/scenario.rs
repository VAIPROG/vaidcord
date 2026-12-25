use super::*;
use axum::{extract::Query, response::Response};
use std::{collections::HashMap, time::Duration};

type Params = Query<HashMap<String, String>>;

fn verify(id: &str, token: &str) -> Result<(), Failure> {
    if id != "7" {
        return Err(error(StatusCode::NOT_FOUND, 10015, "Unknown Webhook"));
    }
    if token != "mock-hook" {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            50027,
            "Invalid Webhook Token",
        ));
    }
    Ok(())
}

pub async fn fetch(Path((id, token)): Path<(String, String)>) -> Result<Json<Value>, Failure> {
    verify(&id, &token)?;
    Ok(Json(
        json!({"id":id,"type":1,"guild_id":"999","channel_id":"123","name":"MockCord","avatar":null}),
    ))
}

fn destination(query: &Params) -> &str {
    query.get("thread_id").map_or("123", String::as_str)
}

pub async fn execute(
    State(room): State<Room>,
    Path((id, token)): Path<(String, String)>,
    query: Params,
    Json(body): Json<Value>,
) -> Result<Response, Failure> {
    verify(&id, &token)?;
    let username = match body.get("username") {
        None => "MockCord",
        Some(v) => v
            .as_str()
            .filter(|s| !s.trim().is_empty() && s.encode_utf16().count() <= 80)
            .ok_or_else(invalid)?,
    };
    let wait = match query.get("wait").map(String::as_str) {
        Some("true") => true,
        Some("false") | None => false,
        _ => return Err(invalid()),
    };
    let author =
        json!({"id":id,"username":username,"bot":true,"discriminator":"0000","avatar":null});
    let msg = publish(&room, destination(&query), author, &body, Some(&id))?;
    Ok(if wait {
        msg.into_response()
    } else {
        StatusCode::NO_CONTENT.into_response()
    })
}

pub async fn message(
    State(room): State<Room>,
    Path((id, token, mid)): Path<(String, String, String)>,
    query: Params,
    method: axum::http::Method,
    body: axum::body::Bytes,
) -> Result<Response, Failure> {
    verify(&id, &token)?;
    access(&room, destination(&query), &mid, method, &id, &body, true)
}

// Subscribe before reading history to close the gap between lookup and waiting.
pub async fn wait(
    State(room): State<Room>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, Failure> {
    let channel_id = body["channel_id"].as_str().ok_or_else(invalid)?;
    let after = body["after"]
        .as_str()
        .and_then(|s| s.parse::<u64>().ok())
        .ok_or_else(invalid)?;
    let author = body["author_id"].as_str().ok_or_else(invalid)?;
    let ms = body["timeout_ms"]
        .as_u64()
        .filter(|ms| *ms <= 5000)
        .ok_or_else(invalid)?;
    let matches = |m: &Value| {
        m["channel_id"] == channel_id
            && m["author"]["id"] == author
            && m["id"]
                .as_str()
                .and_then(|s| s.parse::<u64>().ok())
                .is_some_and(|id| id > after)
            && (body["content"].is_null() || m["content"] == body["content"])
    };
    let mut events = room.bus.subscribe();
    let history = || -> Result<Option<Value>, Failure> {
        Ok(channel(&room, channel_id)?
            .iter()
            .rev()
            .find(|m| matches(m))
            .cloned())
    };
    if let Some(m) = history()? {
        return Ok(Json(m));
    }
    let next = async {
        loop {
            match events.recv().await {
                Ok(Some(e)) if e["t"] == "MESSAGE_CREATE" && matches(&e["d"]) => {
                    return Ok(Json(e["d"].clone()));
                }
                Err(broadcast::error::RecvError::Lagged(_)) => {
                    if let Some(m) = history()? {
                        return Ok(Json(m));
                    }
                }
                Err(broadcast::error::RecvError::Closed) => return Err(invalid()),
                _ => {}
            }
        }
    };
    tokio::time::timeout(Duration::from_millis(ms), next)
        .await
        .unwrap_or_else(|_| {
            Err(error(
                StatusCode::NOT_FOUND,
                10008,
                "Timed out waiting for a matching message",
            ))
        })
}
