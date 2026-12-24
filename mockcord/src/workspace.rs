use super::*;
use std::{
    collections::BTreeMap,
    ops::{Deref, DerefMut},
    sync::MutexGuard,
};

pub struct TextChannel {
    pub info: Value,
    pub history: VecDeque<Value>,
    pub votes: Votes,
}
pub type Channels = BTreeMap<String, TextChannel>;
fn text(id: &str, name: &str) -> TextChannel {
    TextChannel {
        info: json!({"id":id,"name":name,"type":0,"guild_id":"999","topic":null}),
        history: VecDeque::new(),
        votes: Votes::new(),
    }
}
pub fn initial() -> Channels {
    [("123", "general"), ("124", "scenarios")]
        .into_iter()
        .map(|(id, name)| (id.into(), text(id, name)))
        .collect()
}
pub struct History<'a> {
    all: MutexGuard<'a, Channels>,
    id: String,
}
impl History<'_> {
    pub fn guild(&self) -> Value {
        self.all[&self.id].info["guild_id"].clone()
    }
    pub fn forget_votes(&mut self, mid: &str) {
        self.all
            .get_mut(&self.id)
            .unwrap()
            .votes
            .retain(|(m, _, _), _| m != mid);
    }
    pub fn reset(&mut self) {
        let c = self.all.get_mut(&self.id).unwrap();
        c.votes.clear();
        c.history.clear();
    }
}
impl Deref for History<'_> {
    type Target = VecDeque<Value>;
    fn deref(&self) -> &Self::Target {
        &self.all[&self.id].history
    }
}
impl DerefMut for History<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.all.get_mut(&self.id).unwrap().history
    }
}
fn missing() -> Failure {
    error(StatusCode::NOT_FOUND, 10003, "Unknown Channel")
}
pub fn channel<'a>(room: &'a Room, id: &str) -> Result<History<'a>, Failure> {
    let all = room.messages.lock().unwrap();
    if !all.get(id).is_some_and(|c| c.info["type"] == 0) {
        return Err(missing());
    }
    Ok(History { all, id: id.into() })
}
fn name(body: &Value, field: &str, max: usize) -> Result<String, Failure> {
    let s = body[field].as_str().ok_or_else(invalid)?.trim();
    if s.is_empty() || s.encode_utf16().count() > max || s.chars().any(char::is_control) {
        return Err(invalid());
    }
    Ok(s.into())
}
pub async fn list(
    State(room): State<Room>,
    Path(id): Path<String>,
) -> Result<Json<Vec<Value>>, Failure> {
    if !fixtures::exists(&room, &id) {
        return Err(error(StatusCode::NOT_FOUND, 10004, "Unknown Guild"));
    }
    Ok(Json(
        room.messages
            .lock()
            .unwrap()
            .values()
            .filter(|c| c.info["guild_id"] == id)
            .map(|c| c.info.clone())
            .collect(),
    ))
}
pub async fn create(
    State(room): State<Room>,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, Failure> {
    if !fixtures::exists(&room, &id) {
        return Err(error(StatusCode::NOT_FOUND, 10004, "Unknown Guild"));
    }
    if body.get("type").is_some_and(|v| v != 0 && v != 2 && v != 4) {
        return Err(invalid());
    }
    let label = name(&body, "name", 100)?;
    let mut channels = room.messages.lock().unwrap();
    if channels
        .values()
        .filter(|c| c.info["guild_id"] == id)
        .count()
        >= 100
    {
        return Err(error(
            StatusCode::BAD_REQUEST,
            30013,
            "Channel limit reached",
        ));
    }
    static NEXT: AtomicU64 = AtomicU64::new(125);
    let guild_id = id;
    let id = NEXT.fetch_add(1, Ordering::Relaxed).to_string();
    let mut c = text(&id, &label);
    c.info["guild_id"] = json!(guild_id);
    if !body["parent_id"].is_null() {
        let parent = body["parent_id"].as_str().ok_or_else(invalid)?;
        if body["type"] == 4
            || !channels
                .get(parent)
                .is_some_and(|p| p.info["guild_id"] == guild_id && p.info["type"] == 4)
        {
            return Err(invalid());
        }
        c.info["parent_id"] = json!(parent);
    }
    if body["type"] == 4 {
        c.info["type"] = json!(4);
    }
    if body["type"] == 2 {
        c.info["type"] = json!(2);
        c.info["bitrate"] = json!(64000);
        c.info["user_limit"] = json!(0);
    }
    let info = c.info.clone();
    channels.insert(id, c);
    room.emit("CHANNEL_CREATE", info.clone());
    Ok(Json(info))
}
pub async fn manage(
    State(room): State<Room>,
    Path(id): Path<String>,
    method: axum::http::Method,
    bytes: axum::body::Bytes,
) -> Result<Json<Value>, Failure> {
    use axum::http::Method;
    let mut channels = room.messages.lock().unwrap();
    let c = channels.get_mut(&id).ok_or_else(missing)?;
    match method {
        Method::DELETE => {
            if matches!(id.as_str(), "123" | "124") {
                return Err(error(StatusCode::FORBIDDEN, 50013, "Reserved channel"));
            }
            let info = channels.remove(&id).unwrap().info;
            for child in channels.values_mut().filter(|c| c.info["parent_id"] == id) {
                child.info["parent_id"] = Value::Null;
                room.emit("CHANNEL_UPDATE", child.info.clone());
            }
            fixtures::remove_channel(&room, &id);
            room.emit("CHANNEL_DELETE", info.clone());
            Ok(Json(info))
        }
        Method::PATCH => {
            let body = serde_json::from_slice(&bytes).map_err(|_| invalid())?;
            c.info["name"] = json!(name(&body, "name", 100)?);
            room.emit("CHANNEL_UPDATE", c.info.clone());
            Ok(Json(c.info.clone()))
        }
        _ => Ok(Json(c.info.clone())),
    }
}
pub async fn bot(
    State(room): State<Room>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, Failure> {
    let username = name(&body, "username", 32)?;
    static NEXT: AtomicU64 = AtomicU64::new(100000);
    let mut controls = room.controls.lock().unwrap();
    if controls
        .profiles
        .values()
        .filter(|p| p["bot"] == true)
        .count()
        >= 64
    {
        return Err(invalid());
    }
    let id = loop {
        let key = NEXT.fetch_add(1, Ordering::Relaxed).to_string();
        if !controls.profiles.contains_key(&key) {
            break key;
        }
    };
    let profile = json!({"id":id,"username":username,"bot":true,"avatar":null,"global_name":null,"discriminator":"0"});
    controls.profiles.insert(id, profile.clone());
    drop(controls);
    room.record("BOT_CREATE", profile.clone());
    Ok(Json(profile))
}
pub fn identity<'a>(room: &Room, token: &'a str) -> Result<&'a str, Failure> {
    if let Some(id) = token.strip_prefix("local-") {
        if room.profile(id)["bot"] != true {
            return Err(error(StatusCode::UNAUTHORIZED, 0, "Unknown local bot"));
        }
        return Ok(id);
    }
    Ok("1")
}
pub fn caller<'a>(room: &Room, headers: &'a HeaderMap) -> Result<&'a str, Failure> {
    let token = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    identity(room, token.strip_prefix("Bot ").unwrap_or(token))
}

pub async fn stage(Path(id): Path<String>) -> Json<Value> {
    Json(
        json!({"id":"123456789012345678","channel_id":id,"guild_id":"999","privacy_level":2,"topic":"Sound check","discoverable_disabled":false,"guild_scheduled_event_id":null}),
    )
}
type Vote = (String, String, bool);
pub type Votes = BTreeMap<Vote, std::collections::BTreeSet<u64>>;
pub async fn reactions(
    route: axum::extract::MatchedPath,
    State(room): State<Room>,
    Path((ch, mid, emoji)): Path<(String, String, String)>,
    query: axum::extract::Query<BTreeMap<String, String>>,
    method: axum::http::Method,
    headers: HeaderMap,
) -> Result<axum::response::Response, Failure> {
    use axum::http::Method;
    let actor = caller(&room, &headers)?;
    let uid = actor.parse().map_err(|_| invalid())?;
    let burst = match query.get("type").map(String::as_str) {
        None => method == Method::PUT && query.get("burst").is_some_and(|v| v == "true"),
        Some("0") => false,
        Some("1") => true,
        _ => return Err(invalid()),
    };
    let mut all = room.messages.lock().unwrap();
    let channel = all.get_mut(&ch).ok_or_else(missing)?;
    if !channel.history.iter().any(|m| m["id"] == mid) {
        return Err(error(StatusCode::NOT_FOUND, 10008, "Unknown Message"));
    }
    let votes = &mut channel.votes;
    let key = (mid.clone(), emoji.clone(), burst);
    match method {
        Method::GET => {
            let after = query
                .get("after")
                .map_or(Ok(0), |s| s.parse::<u64>())
                .map_err(|_| invalid())?;
            let limit = query
                .get("limit")
                .map_or(Ok(25), |s| s.parse::<usize>())
                .map_err(|_| invalid())?;
            if !(1..=100).contains(&limit) {
                return Err(invalid());
            }
            let users: Vec<_> = votes
                .get(&key)
                .into_iter()
                .flatten()
                .filter(|n| **n > after)
                .take(limit)
                .map(|n| room.profile(&n.to_string()))
                .collect();
            return Ok(Json(users).into_response());
        }
        Method::PUT => {
            if votes.entry(key).or_default().insert(uid) {
                let em = match emoji.rsplit_once(':') {
                    Some((name, id)) => json!({"name":name,"id":id}),
                    None => json!({"name":emoji,"id":null}),
                };
                room.emit("MESSAGE_REACTION_ADD",json!({"user_id":actor,"guild_id":channel.info["guild_id"],"channel_id":ch,"message_id":mid,"emoji":em,"burst":burst,"type":if burst{1}else{0}}));
            }
        }
        Method::DELETE if route.as_str().ends_with("/@me") => {
            // Discord removes both kinds of vote for the calling user.
            for burst in [false, true] {
                let key = (mid.clone(), emoji.clone(), burst);
                if let Some(users) = votes.get_mut(&key)
                    && users.remove(&uid)
                {
                    if users.is_empty() {
                        votes.remove(&key);
                    }
                    let em = match emoji.rsplit_once(':') {
                        Some((name, id)) => json!({"name":name,"id":id}),
                        None => json!({"name":emoji,"id":null}),
                    };
                    room.emit("MESSAGE_REACTION_REMOVE",json!({"user_id":actor,"guild_id":channel.info["guild_id"],"channel_id":ch,"message_id":mid,"emoji":em,"burst":burst,"type":if burst{1}else{0}}));
                }
            }
        }
        _ => {
            votes.retain(|(m, e, _), _| m != &mid || e != &emoji);
        }
    }
    counts(channel, &mid);
    Ok(StatusCode::NO_CONTENT.into_response())
}

// Keep the message returned by history in sync with the per-user vote index.
fn counts(channel: &mut TextChannel, mid: &str) {
    let mut totals = BTreeMap::new();
    for ((id, emoji, burst), users) in &channel.votes {
        if id != mid || users.is_empty() {
            continue;
        }
        let counts = totals.entry(emoji).or_insert([0usize; 2]);
        counts[usize::from(*burst)] += users.len();
    }
    if let Some(m) = channel.history.iter_mut().find(|m| m["id"] == mid) {
        m["reactions"]=json!(totals.into_iter().map(|(emoji,[normal,burst])|{
 let (name,id)=emoji.rsplit_once(':').map_or((emoji.as_str(),None),|(n,i)|(n,Some(i)));
 json!({"emoji":{"name":name,"id":id},"count":normal+burst,"count_details":{"normal":normal,"burst":burst}})
 }).collect::<Vec<_>>());
    }
}

pub async fn toggle(
    State(room): State<Room>,
    Json(data): Json<Value>,
) -> Result<Json<Value>, Failure> {
    let actor = data["user_id"].as_str().ok_or_else(invalid)?;
    let uid = actor.parse::<u64>().map_err(|_| invalid())?;
    if uid < 2 || uid.to_string() != actor || room.profile(actor)["bot"] == true {
        return Err(invalid());
    }
    let ch = name(&data, "channel_id", 20)?;
    let mid = name(&data, "message_id", 20)?;
    let emoji = name(&data, "emoji", 64)?;
    let mut all = room.messages.lock().unwrap();
    let channel = all.get_mut(&ch).ok_or_else(missing)?;
    if !channel.history.iter().any(|m| m["id"] == mid) {
        return Err(error(StatusCode::NOT_FOUND, 10008, "Unknown Message"));
    }
    let flag = |key: &str| {
        data.get(key)
            .map(|v| v.as_bool().ok_or_else(invalid))
            .transpose()
    };
    let burst = flag("burst")?.unwrap_or(false);
    let present = flag("present")?;
    let key = (mid.clone(), emoji.clone(), burst);
    let exists = channel
        .votes
        .get(&key)
        .is_some_and(|users| users.contains(&uid));
    if present == Some(exists) {
        return Ok(Json(json!({"added":exists})));
    }
    let users = channel.votes.entry(key.clone()).or_default();
    let added = users.insert(uid);
    if !added {
        users.remove(&uid);
        if users.is_empty() {
            channel.votes.remove(&key);
        }
    }
    counts(channel, &mid);
    let em = match emoji.rsplit_once(':') {
        Some((name, id)) => json!({"name":name,"id":id}),
        None => json!({"name":emoji,"id":null}),
    };
    room.emit(
        if added {
            "MESSAGE_REACTION_ADD"
        } else {
            "MESSAGE_REACTION_REMOVE"
        },
        json!({"user_id":actor,"guild_id":channel.info["guild_id"],"channel_id":ch,"message_id":mid,
            "emoji":em,"burst":burst,"type":u8::from(burst)}),
    );
    Ok(Json(json!({"added":added})))
}
