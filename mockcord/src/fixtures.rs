use super::*;
use axum::{body::Bytes, http::Method};
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Fixtures {
    guilds: BTreeMap<String, Value>,
    invites: BTreeMap<String, Value>,
    templates: BTreeMap<String, Value>,
}
fn initial(id: &str) -> Value {
    json!({"id":id,"name":"MockCord","description":null,"icon":null,"banner":null,"splash":null,
        "features":[],"premium_tier":0,"premium_subscription_count":0,"premium_progress_bar_enabled":false})
}
pub fn exists(room: &Room, id: &str) -> bool {
    id == "999" || room.fixtures.lock().unwrap().guilds.contains_key(id)
}
fn unknown() -> Failure {
    error(StatusCode::NOT_FOUND, 10004, "Unknown Guild")
}

fn customize(body: &Value, current: Value) -> Result<Value, Failure> {
    let mut data = settings(body, current)?;
    for key in ["icon", "banner", "splash", "discovery_splash"] {
        if let Some(value) = body.get(key) {
            if !value.is_null() {
                use base64::{Engine, engine::general_purpose::STANDARD};
                let (kind, raw) = value
                    .as_str()
                    .and_then(|s| s.split_once(";base64,"))
                    .ok_or_else(invalid)?;
                if !matches!(
                    kind,
                    "data:image/png" | "data:image/jpeg" | "data:image/webp" | "data:image/gif"
                ) || raw.is_empty()
                    || STANDARD.decode(raw).is_err()
                {
                    return Err(invalid());
                }
            }
            data[key] = value.clone();
        }
    }
    if let Some(v) = body.get("premium_progress_bar_enabled") {
        data["premium_progress_bar_enabled"] = json!(v.as_bool().ok_or_else(invalid)?);
    }
    Ok(data)
}
pub async fn create(
    State(room): State<Room>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, Failure> {
    static NEXT: AtomicU64 = AtomicU64::new(10000);
    let id = NEXT.fetch_add(1, Ordering::Relaxed).to_string();
    if body.get("name").is_none() {
        return Err(invalid());
    }
    let data = customize(&body, initial(&id))?;
    let mut f = room.fixtures.lock().unwrap();
    if f.guilds.len() >= 100 {
        return Err(invalid());
    }
    f.guilds.insert(id, data.clone());
    room.emit("GUILD_CREATE", data.clone());
    Ok(Json(data))
}
pub fn all(room: &Room) -> Vec<Value> {
    let mut guilds = room.fixtures.lock().unwrap().guilds.clone();
    guilds.entry("999".into()).or_insert_with(|| initial("999"));
    guilds.into_values().collect()
}
pub async fn list(State(room): State<Room>) -> Json<Vec<Value>> {
    Json(all(&room))
}
pub async fn boost(
    State(room): State<Room>,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, Failure> {
    let n = body["count"].as_u64().ok_or_else(invalid)?;
    let tier = match n {
        0..=1 => 0,
        2..=6 => 1,
        7..=13 => 2,
        _ => 3,
    };
    let mut f = room.fixtures.lock().unwrap();
    let mut data = f.info(&id)?;
    data["premium_tier"] = json!(tier);
    data["premium_subscription_count"] = json!(n);
    f.guilds.insert(id, data.clone());
    room.emit("GUILD_UPDATE", data.clone());
    Ok(Json(data))
}
fn code(prefix: &str) -> String {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    format!("{prefix}{}", NEXT.fetch_add(1, Ordering::Relaxed))
}
fn parse(bytes: &Bytes) -> Result<Value, Failure> {
    let data: Value = serde_json::from_slice(bytes).map_err(|_| invalid())?;
    if !data.is_object() {
        return Err(invalid());
    }
    Ok(data)
}
fn settings(body: &Value, mut current: Value) -> Result<Value, Failure> {
    if let Some(n) = body.get("name") {
        let n = n.as_str().ok_or_else(invalid)?.trim();
        if !(2..=100).contains(&n.encode_utf16().count()) {
            return Err(invalid());
        }
        current["name"] = json!(n);
    }
    if let Some(d) = body.get("description") {
        if !d.is_null() && !d.as_str().is_some_and(|s| s.encode_utf16().count() <= 120) {
            return Err(invalid());
        }
        current["description"] = d.clone();
    }
    Ok(current)
}
impl Fixtures {
    fn info(&self, id: &str) -> Result<Value, Failure> {
        self.guilds
            .get(id)
            .cloned()
            .or_else(|| (id == "999").then(|| initial(id)))
            .ok_or_else(unknown)
    }
    fn snapshot(&self, channels: &workspace::Channels, id: &str) -> Result<Value, Failure> {
        let mut data = self.info(id)?;
        data["channels"] = json!(
            channels
                .values()
                .filter(|c| c.info["guild_id"] == id)
                .map(|c| &c.info)
                .collect::<Vec<_>>()
        );
        Ok(data)
    }
}
pub async fn guild(
    State(room): State<Room>,
    Path(id): Path<String>,
    method: Method,
    bytes: Bytes,
) -> Result<Json<Value>, Failure> {
    let mut f = room.fixtures.lock().unwrap();
    if method == Method::PATCH {
        let data = customize(&parse(&bytes)?, f.info(&id)?)?;
        f.guilds.insert(id.clone(), data.clone());
        room.emit("GUILD_UPDATE", data);
    }
    Ok(Json(f.info(&id)?))
}
pub async fn invites(
    State(room): State<Room>,
    Path(id): Path<String>,
    uri: axum::http::Uri,
    method: Method,
    bytes: Bytes,
) -> Result<Json<Value>, Failure> {
    let guild = uri.path().contains("/guilds/");
    let channels = room.messages.lock().unwrap();
    if guild {
        if !exists(&room, &id) {
            return Err(unknown());
        }
    } else if !channels.contains_key(&id) {
        return Err(error(StatusCode::NOT_FOUND, 10003, "Unknown Channel"));
    }
    let mut f = room.fixtures.lock().unwrap();
    if method == Method::GET {
        return Ok(Json(json!(
            f.invites
                .values()
                .filter(|v| if guild {
                    v["guild"]["id"] == id
                } else {
                    v["channel"]["id"] == id
                })
                .collect::<Vec<_>>()
        )));
    }
    let body = parse(&bytes)?;
    let key = code("local");
    let gid = channels[&id].info["guild_id"].as_str().unwrap();
    let mut invite = json!({"code":key,"type":0,"guild":f.info(gid)?,"channel":channels[&id].info,"uses":0,"temporary":false,"max_age":86400,"max_uses":0});
    for (k, max) in [("max_age", 604800), ("max_uses", 100)] {
        if let Some(v) = body.get(k) {
            if !v.as_u64().is_some_and(|x| x <= max) {
                return Err(invalid());
            }
            invite[k] = v.clone();
        }
    }
    if let Some(v) = body.get("temporary") {
        invite["temporary"] = json!(v.as_bool().ok_or_else(invalid)?)
    }
    f.invites.insert(key, invite.clone());
    room.emit(
        "INVITE_CREATE",
        json!({"code":invite["code"],"channel_id":id,"guild_id":gid}),
    );
    Ok(Json(invite))
}
pub async fn invite(
    State(room): State<Room>,
    Path(key): Path<String>,
    method: Method,
) -> Result<Json<Value>, Failure> {
    let mut f = room.fixtures.lock().unwrap();
    let data = f
        .invites
        .get(&key)
        .cloned()
        .ok_or_else(|| error(StatusCode::NOT_FOUND, 10006, "Unknown Invite"))?;
    if method == Method::DELETE {
        f.invites.remove(&key);
        room.emit(
            "INVITE_DELETE",
            json!({"code":key,"channel_id":data["channel"]["id"],"guild_id":data["guild"]["id"]}),
        );
    }
    Ok(Json(data))
}
pub fn remove_channel(room: &Room, id: &str) {
    room.fixtures
        .lock()
        .unwrap()
        .invites
        .retain(|_, v| v["channel"]["id"] != id);
}
pub async fn templates(
    State(room): State<Room>,
    Path(params): Path<BTreeMap<String, String>>,
    method: Method,
    bytes: Bytes,
) -> Result<Json<Value>, Failure> {
    let channels = room.messages.lock().unwrap();
    let mut f = room.fixtures.lock().unwrap();
    let id = params
        .get("id")
        .map(String::as_str)
        .or_else(|| {
            params
                .get("code")
                .and_then(|k| f.templates.get(k))
                .and_then(|v| v["source_guild_id"].as_str())
        })
        .unwrap_or("999")
        .to_owned();
    let snapshot = f.snapshot(&channels, &id)?;
    let items = &mut f.templates;
    for item in items.values_mut().filter(|v| v["source_guild_id"] == id) {
        item["is_dirty"] = json!(item["serialized_source_guild"] != snapshot)
    }
    if let Some(key) = params.get("code") {
        let item = items
            .get_mut(key)
            .filter(|v| v["source_guild_id"] == id)
            .ok_or_else(|| error(StatusCode::NOT_FOUND, 10057, "Unknown Guild Template"))?;
        match method {
            Method::PUT => {
                item["serialized_source_guild"] = snapshot;
                item["is_dirty"] = json!(false);
            }
            Method::PATCH => *item = settings(&parse(&bytes)?, item.clone())?,
            Method::DELETE => return Ok(Json(items.remove(key).unwrap())),
            _ => {}
        }
        return Ok(Json(item.clone()));
    }
    if method == Method::GET {
        return Ok(Json(json!(
            items
                .values()
                .filter(|v| v["source_guild_id"] == id)
                .collect::<Vec<_>>()
        )));
    }
    let key = code("template");
    let body = parse(&bytes)?;
    if body.get("name").is_none() {
        return Err(invalid());
    }
    let data = settings(
        &body,
        json!({"code":key,"description":null,"usage_count":0,"source_guild_id":id,"serialized_source_guild":snapshot,"is_dirty":false}),
    )?;
    items.insert(key, data.clone());
    Ok(Json(data))
}
