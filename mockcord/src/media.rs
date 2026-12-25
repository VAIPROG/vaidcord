//! Guild-local image storage. Only serve fixed raster MIME types on loopback.
use super::*;
use axum::{body::Bytes, http::Method};
use base64::{Engine, engine::general_purpose::STANDARD};
use std::collections::BTreeMap;

struct Asset {
    guild: String,
    sticker: bool,
    info: Value,
    mime: &'static str,
    bytes: Bytes,
}
#[derive(Default)]
pub struct Store(BTreeMap<String, Asset>);
impl Store {
    fn list(&self, guild: &str, sticker: bool) -> Vec<Value> {
        self.0
            .values()
            .filter(|a| a.guild == guild && a.sticker == sticker)
            .map(|a| a.info.clone())
            .collect()
    }
    pub fn stickers(&self, guild: &str, ids: &Value) -> Result<Vec<Value>, Failure> {
        if ids.is_null() {
            return Ok(vec![]);
        }
        let ids = ids
            .as_array()
            .filter(|v| v.len() <= 3)
            .ok_or_else(invalid)?;
        ids.iter().map(|id|{
 let asset=self.0.get(id.as_str().ok_or_else(invalid)?).filter(|a|a.sticker&&a.guild==guild).ok_or_else(invalid)?;
 Ok(json!({"id":id,"name":asset.info["name"],"format_type":asset.info["format_type"]}))
 }).collect()
    }
}
pub async fn image(
    State(room): State<Room>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, Failure> {
    let store = room.media.lock().unwrap();
    let asset = store
        .0
        .get(&id)
        .ok_or_else(|| error(StatusCode::NOT_FOUND, 10014, "Unknown media"))?;
    Ok((
        [
            ("content-type", asset.mime),
            ("x-content-type-options", "nosniff"),
        ],
        asset.bytes.clone(),
    ))
}
pub async fn collection(
    State(room): State<Room>,
    Path(guild): Path<String>,
    method: Method,
    uri: axum::http::Uri,
    bytes: Bytes,
) -> Result<Json<Value>, Failure> {
    if !fixtures::exists(&room, &guild) {
        return Err(error(StatusCode::NOT_FOUND, 10004, "Unknown Guild"));
    }
    let sticker = uri.path().ends_with("/stickers");
    if method == Method::GET {
        return Ok(Json(json!(
            room.media.lock().unwrap().list(&guild, sticker)
        )));
    }
    let body: Value = serde_json::from_slice(&bytes).map_err(|_| invalid())?;
    let name = body["name"].as_str().ok_or_else(invalid)?.trim();
    if !(2..=32).contains(&name.chars().count())
        || (!sticker && !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
    {
        return Err(invalid());
    }
    let (prefix, encoded) = body["image"]
        .as_str()
        .and_then(|v| v.split_once(";base64,"))
        .ok_or_else(invalid)?;
    let limit = if sticker { 512 * 1024 } else { 256 * 1024 };
    if encoded.len() > limit * 2 {
        return Err(invalid());
    }
    let data = STANDARD.decode(encoded).map_err(|_| invalid())?;
    if data.len() > limit {
        return Err(invalid());
    }
    let mime = match prefix {
        "data:image/png" if data.starts_with(b"\x89PNG\r\n\x1a\n") => "image/png",
        "data:image/gif" if data.starts_with(b"GIF89a") || data.starts_with(b"GIF87a") => {
            "image/gif"
        }
        "data:image/jpeg" if !sticker && data.starts_with(&[255, 216, 255]) => "image/jpeg",
        "data:image/webp"
            if !sticker && data.starts_with(b"RIFF") && data.get(8..12) == Some(b"WEBP") =>
        {
            "image/webp"
        }
        _ => return Err(invalid()),
    };
    let mut store = room.media.lock().unwrap();
    if store.0.len() >= 512
        || store
            .list(&guild, sticker)
            .iter()
            .any(|v| v["name"] == name)
    {
        return Err(invalid());
    }
    static NEXT: AtomicU64 = AtomicU64::new(700000);
    let id = NEXT.fetch_add(1, Ordering::Relaxed).to_string();
    let info = if sticker {
        json!({"id":id,"name":name,"guild_id":guild,"type":2,"format_type":if mime=="image/gif"{4}else{1},"tags":"🙂","description":null,"available":true})
    } else {
        json!({"id":id,"name":name,"roles":[],"require_colons":true,"managed":false,"animated":mime=="image/gif","available":true})
    };
    store.0.insert(
        id,
        Asset {
            guild: guild.clone(),
            sticker,
            info: info.clone(),
            mime,
            bytes: data.into(),
        },
    );
    let (event, key) = if sticker {
        ("GUILD_STICKERS_UPDATE", "stickers")
    } else {
        ("GUILD_EMOJIS_UPDATE", "emojis")
    };
    room.emit(
        event,
        json!({"guild_id":guild,(key):store.list(&guild,sticker)}),
    );
    Ok(Json(info))
}
