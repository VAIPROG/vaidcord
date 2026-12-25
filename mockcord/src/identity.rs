//! Fixed loopback fixtures. Never persist or echo inbound credentials.
use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};

pub async fn oauth(headers: HeaderMap, uri: axum::http::Uri) -> Result<Json<Value>, Failure> {
    let auth = headers.get("authorization").and_then(|v| v.to_str().ok());
    let app = json!({"id":"1","name":"MockCord","description":"Local fixture","icon":null});
    let result = match uri.path() {
        "/api/v10/oauth2/keys" => json!({"keys":[]}),
        "/api/v10/oauth2/@me" if auth == Some("Bearer mock-user") => {
            json!({"application":app,"scopes":["openid","identify"],"expires":"2099-01-01T00:00:00Z","user":{"id":"2","username":"Guest"}})
        }
        "/api/v10/oauth2/userinfo" if auth == Some("Bearer mock-user") => {
            json!({"sub":"2","preferred_username":"Guest"})
        }
        "/api/v10/oauth2/applications/@me" if auth == Some("Bot local") => app,
        _ => {
            return Err(error(
                StatusCode::UNAUTHORIZED,
                0,
                "Invalid fixture credential",
            ));
        }
    };
    Ok(Json(result))
}

pub async fn widget(
    State(room): State<Room>,
    Path(id): Path<String>,
    axum::extract::Query(query): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> Result<impl IntoResponse, Failure> {
    if !fixtures::exists(&room, &id) {
        return Err(error(StatusCode::NOT_FOUND, 10004, "Unknown Guild"));
    }
    if !matches!(
        query.get("style").map(String::as_str),
        None | Some("shield" | "banner1" | "banner2" | "banner3" | "banner4")
    ) {
        return Err(invalid());
    }
    let png=STANDARD.decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=").unwrap();
    Ok(([("content-type", "image/png")], png))
}
