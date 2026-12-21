use super::*;
use axum::{body::Bytes, http::Method};
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Fixtures {
    guild: Option<Value>,
    invites: BTreeMap<String, Value>,
    templates: BTreeMap<String, Value>,
}
fn guild_id(id: &str) -> Result<(), Failure> {
    if id != "999" {
        return Err(error(StatusCode::NOT_FOUND, 10004, "Unknown Guild"));
    }
    Ok(())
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
    fn info(&self) -> Value {
        self.guild
            .clone()
            .unwrap_or_else(|| json!({"id":"999","name":"MockCord","description":null}))
    }
    fn snapshot(&self, channels: &workspace::Channels) -> Value {
        let mut data = self.info();
        data["channels"] = json!(channels.values().map(|c| &c.info).collect::<Vec<_>>());
        data
    }
}
pub async fn guild(
    State(room): State<Room>,
    Path(id): Path<String>,
    method: Method,
    bytes: Bytes,
) -> Result<Json<Value>, Failure> {
    guild_id(&id)?;
    let mut f = room.fixtures.lock().unwrap();
    if method == Method::PATCH {
        let data = settings(&parse(&bytes)?, f.info())?;
        f.guild = Some(data.clone());
        room.emit("GUILD_UPDATE", data);
    }
    Ok(Json(f.info()))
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
        guild_id(&id)?
    } else if !channels.contains_key(&id) {
        return Err(error(StatusCode::NOT_FOUND, 10003, "Unknown Channel"));
    }
    let mut f = room.fixtures.lock().unwrap();
    if method == Method::GET {
        return Ok(Json(json!(
            f.invites
                .values()
                .filter(|v| guild || v["channel"]["id"] == id)
                .collect::<Vec<_>>()
        )));
    }
    let body = parse(&bytes)?;
    let key = code("local");
    let mut invite = json!({"code":key,"type":0,"guild":f.info(),"channel":channels[&id].info,"uses":0,"temporary":false,"max_age":86400,"max_uses":0});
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
        json!({"code":invite["code"],"channel_id":id,"guild_id":"999"}),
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
            json!({"code":key,"channel_id":data["channel"]["id"],"guild_id":"999"}),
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
    if let Some(id) = params.get("id") {
        guild_id(id)?
    }
    let channels = room.messages.lock().unwrap();
    let mut f = room.fixtures.lock().unwrap();
    let snapshot = f.snapshot(&channels);
    let items = &mut f.templates;
    for item in items.values_mut() {
        item["is_dirty"] = json!(item["serialized_source_guild"] != snapshot)
    }
    if let Some(key) = params.get("code") {
        let item = items
            .get_mut(key)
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
        return Ok(Json(json!(items.values().collect::<Vec<_>>())));
    }
    let key = code("template");
    let body = parse(&bytes)?;
    if body.get("name").is_none() {
        return Err(invalid());
    }
    let data = settings(
        &body,
        json!({"code":key,"description":null,"usage_count":0,"source_guild_id":"999","serialized_source_guild":snapshot,"is_dirty":false}),
    )?;
    items.insert(key, data.clone());
    Ok(Json(data))
}
