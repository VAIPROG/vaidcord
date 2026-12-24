use super::*;

pub struct Pending {
    id: String,
    channel: String,
    acknowledged: bool,
    app: String,
}

fn short(value: &Value, limit: usize) -> bool {
    value
        .as_str()
        .is_some_and(|s| !s.trim().is_empty() && s.encode_utf16().count() <= limit)
}

pub fn validate(body: &Value) -> Result<(), Failure> {
    let empty = json!([]);
    let embeds = body
        .get("embeds")
        .unwrap_or(&empty)
        .as_array()
        .ok_or_else(invalid)?;
    let rows = body
        .get("components")
        .unwrap_or(&empty)
        .as_array()
        .ok_or_else(invalid)?;
    let content = body
        .get("content")
        .map_or(Some(""), Value::as_str)
        .ok_or_else(invalid)?;
    if content.encode_utf16().count() > 2000
        || (content.trim().is_empty()
            && embeds.is_empty()
            && rows.is_empty()
            && !["sticker_ids", "sticker_items"]
                .iter()
                .any(|k| body[*k].as_array().is_some_and(|v| !v.is_empty())))
        || embeds.len() > 10
        || rows.len() > 5
    {
        return Err(invalid());
    }
    for e in embeds {
        if !e.is_object()
            || e.get("title").is_some_and(|v| !short(v, 256))
            || e.get("description").is_some_and(|v| !short(v, 4096))
            || e.get("color")
                .is_some_and(|v| !matches!(v.as_u64(), Some(0..=0xffffff)))
            || e.get("fields").is_some_and(|v| {
                !v.as_array().is_some_and(|a| {
                    a.len() <= 25
                        && a.iter()
                            .all(|f| short(&f["name"], 256) && short(&f["value"], 1024))
                })
            })
        {
            return Err(invalid());
        }
    }
    let mut ids = std::collections::HashSet::new();
    for row in rows {
        let buttons = row["components"].as_array().ok_or_else(invalid)?;
        if row["type"] != 1 || !(1..=5).contains(&buttons.len()) {
            return Err(invalid());
        }
        for b in buttons {
            if b["type"] != 2
                || !matches!(b["style"].as_u64(), Some(1..=4))
                || !short(&b["label"], 80)
                || !short(&b["custom_id"], 100)
                || !ids.insert(b["custom_id"].as_str())
                || b.get("disabled").is_some_and(|v| !v.is_boolean())
            {
                return Err(invalid());
            }
        }
    }
    Ok(())
}

pub async fn click(
    State(room): State<Room>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, Failure> {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let ch = body["channel_id"].as_str().ok_or_else(invalid)?;
    let user = body["user_id"]
        .as_str()
        .filter(|s| {
            !s.starts_with('0')
                && s.bytes().all(|b| b.is_ascii_digit())
                && s.parse::<u64>().unwrap_or_default() > 1
        })
        .ok_or_else(invalid)?;
    if room.profile(user)["bot"] == true {
        return Err(invalid());
    }
    let message = channel(&room, ch)?
        .iter()
        .find(|m| m["id"] == body["message_id"] && m["author"]["bot"] == true)
        .cloned()
        .ok_or_else(invalid)?;
    if !message["components"].as_array().is_some_and(|rows| {
        rows.iter().any(|r| {
            r["components"].as_array().is_some_and(|bs| {
                bs.iter()
                    .any(|b| b["disabled"] != true && b["custom_id"] == body["custom_id"])
            })
        })
    }) {
        return Err(invalid());
    }
    let id = NEXT.fetch_add(1, Ordering::Relaxed).to_string();
    let app = message["author"]["id"]
        .as_str()
        .ok_or_else(invalid)?
        .to_owned();
    let event = json!({"id":id,"token":format!("mock-{id}"),"type":3,"version":1,"application_id":app,"guild_id":message["guild_id"],"channel_id":ch,
        "member":{"user":room.profile(user),"roles":[]},"message":message,"data":{"component_type":2,"custom_id":body["custom_id"]}});
    {
        let mut c = room.controls.lock().unwrap();
        c.pending.push_front(Pending {
            id,
            channel: ch.into(),
            acknowledged: false,
            app,
        });
        c.pending.truncate(100);
    }
    room.emit("INTERACTION_CREATE", event.clone());
    Ok(Json(event))
}

pub async fn callback(
    State(room): State<Room>,
    Path((id, token)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> Result<StatusCode, Failure> {
    if body["type"] != 4 || body["data"].get("flags").is_some_and(|v| v != 0) {
        return Err(invalid());
    }
    validate(&body["data"])?;
    let (ch, app) = {
        let mut c = room.controls.lock().unwrap();
        let p = c
            .pending
            .iter_mut()
            .find(|p| p.id == id && token == format!("mock-{id}"))
            .ok_or_else(|| error(StatusCode::NOT_FOUND, 10062, "Unknown interaction"))?;
        if p.acknowledged {
            return Err(error(
                StatusCode::BAD_REQUEST,
                40060,
                "Interaction already acknowledged",
            ));
        }
        p.acknowledged = true;
        (p.channel.clone(), p.app.clone())
    };
    let _ = insert(&room, &ch, &app, &body["data"])?;
    Ok(StatusCode::NO_CONTENT)
}
