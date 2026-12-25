//! Bind a token once. Thread and delivery options are scoped to this handle.
use crate::{Client, Error, client::encode_path_segment};
use reqwest::{
    Method,
    multipart::{Form, Part},
};
use serde_json::{Value, json};

pub(crate) fn segment(value: &str) -> Result<String, Error> {
    if matches!(value, "" | "." | "..") {
        return Err(Error::Other("invalid path segment".into()));
    }
    Ok(encode_path_segment(value))
}

fn user_id(raw: &str) -> Result<u64, Error> {
    let value = raw
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .unwrap_or(raw);
    value
        .parse::<u64>()
        .ok()
        .filter(|v| *v != 0 && v.to_string() == value)
        .ok_or_else(|| Error::Other("invalid user ID".into()))
}

impl Client {
    pub fn webhook(&self, id: u64, token: &str) -> Result<WebhookClient, Error> {
        if id == 0 {
            return Err(Error::Other("invalid webhook ID".into()));
        }
        Ok(WebhookClient {
            api: self.clone(),
            path: format!("/webhooks/{id}/{}", segment(token)?),
            thread: None,
            wait: true,
            components: None,
            files: vec![],
        })
    }
    pub async fn get_invite_target_users(&self, code: &str) -> Result<Vec<u64>, Error> {
        let path = format!("/invites/{}/target-users", segment(code)?);
        let bytes = self
            .request_with(Method::GET, &path, None, |r| r.header("Accept", "text/csv"))
            .await?;
        let csv = std::str::from_utf8(&bytes).map_err(|_| Error::Other("invalid CSV".into()))?;
        let mut rows = csv.trim_start_matches('\u{feff}').lines();
        if !matches!(rows.next(), Some("user_id" | "\"user_id\"")) {
            return Err(Error::Other("expected user_id header".into()));
        }
        rows.map(user_id).collect()
    }
    pub async fn update_invite_target_users(&self, code: &str, users: &[u64]) -> Result<(), Error> {
        let path = format!("/invites/{}/target-users", segment(code)?);
        let mut csv = String::from("user_id\r\n");
        for id in users {
            if *id == 0 {
                return Err(Error::Other("invalid user ID".into()));
            }
            csv.push_str(&id.to_string());
            csv.push_str("\r\n");
        }
        self.request_with(Method::PUT, &path, None, |r| {
            let file = Part::text(csv.clone())
                .file_name("users.csv")
                .mime_str("text/csv")
                .unwrap();
            r.multipart(Form::new().part("target_users_file", file))
        })
        .await?;
        Ok(())
    }
}

#[derive(Clone)]
pub struct WebhookClient {
    api: Client,
    path: String,
    thread: Option<u64>,
    wait: bool,
    components: Option<bool>,
    files: Vec<(String, Vec<u8>)>,
}
impl WebhookClient {
    pub fn thread(mut self, id: u64) -> Self {
        self.thread = Some(id);
        self
    }
    pub fn wait(mut self, value: bool) -> Self {
        self.wait = value;
        self
    }
    pub fn with_components(mut self, value: bool) -> Self {
        self.components = Some(value);
        self
    }
    pub fn file(mut self, name: impl Into<String>, data: Vec<u8>) -> Self {
        self.files.push((name.into(), data));
        self
    }

    async fn call(
        &self,
        method: Method,
        suffix: &str,
        body: Option<Value>,
        event: Option<&str>,
    ) -> Result<Value, Error> {
        let mut params = Vec::new();
        if method == Method::POST {
            params.push(format!("wait={}", self.wait))
        }
        if method == Method::POST || suffix.starts_with("/messages/") {
            if let Some(id) = self.thread {
                params.push(format!("thread_id={id}"))
            }
            if (method == Method::POST && suffix.is_empty() || method == Method::PATCH)
                && let Some(flag) = self.components
            {
                params.push(format!("with_components={flag}"))
            }
        }
        let mut path = format!("{}{suffix}", self.path);
        if !params.is_empty() {
            path.push('?');
            path.push_str(&params.join("&"))
        }
        let upload = !self.files.is_empty()
            && body.is_some()
            && suffix != "/github"
            && (method == Method::POST || suffix.starts_with("/messages/"));
        let bytes = self
            .api
            .request_with(method, &path, None, |mut req| {
                if let Some(event) = event {
                    req = req.header("X-GitHub-Event", event)
                }
                if let Some(payload) = &body {
                    if upload {
                        let mut form = Form::new().text("payload_json", payload.to_string());
                        for (index, (name, data)) in self.files.iter().enumerate() {
                            form = form.part(
                                format!("files[{index}]"),
                                Part::bytes(data.clone()).file_name(name.clone()),
                            );
                        }
                        return req.multipart(form);
                    }
                    return req.json(payload);
                }
                req
            })
            .await?;
        if bytes.is_empty() {
            Ok(Value::Null)
        } else {
            Ok(serde_json::from_slice(&bytes)?)
        }
    }
    pub async fn fetch(&self) -> Result<Value, Error> {
        self.call(Method::GET, "", None, None).await
    }
    pub async fn modify(&self, payload: Value) -> Result<Value, Error> {
        self.call(Method::PATCH, "", Some(payload), None).await
    }
    pub async fn delete(&self) -> Result<(), Error> {
        self.call(Method::DELETE, "", None, None).await.map(drop)
    }
    pub async fn send(&self, payload: impl Into<Value>) -> Result<Value, Error> {
        self.call(Method::POST, "", Some(message(payload.into())), None)
            .await
    }
    pub async fn github(&self, event: &str, payload: Value) -> Result<Value, Error> {
        self.call(Method::POST, "/github", Some(payload), Some(event))
            .await
    }
    pub async fn slack(&self, payload: Value) -> Result<Value, Error> {
        self.call(Method::POST, "/slack", Some(payload), None).await
    }
    pub async fn get_message(&self, id: u64) -> Result<Value, Error> {
        self.call(Method::GET, &format!("/messages/{id}"), None, None)
            .await
    }
    pub async fn edit(&self, id: u64, payload: impl Into<Value>) -> Result<Value, Error> {
        self.call(
            Method::PATCH,
            &format!("/messages/{id}"),
            Some(message(payload.into())),
            None,
        )
        .await
    }
    pub async fn delete_message(&self, id: u64) -> Result<(), Error> {
        self.call(Method::DELETE, &format!("/messages/{id}"), None, None)
            .await
            .map(drop)
    }
    pub async fn original(&self) -> Result<Value, Error> {
        self.call(Method::GET, "/messages/@original", None, None)
            .await
    }
    pub async fn edit_original(&self, payload: impl Into<Value>) -> Result<Value, Error> {
        self.call(
            Method::PATCH,
            "/messages/@original",
            Some(message(payload.into())),
            None,
        )
        .await
    }
    pub async fn delete_original(&self) -> Result<(), Error> {
        self.call(Method::DELETE, "/messages/@original", None, None)
            .await
            .map(drop)
    }
}
fn message(payload: Value) -> Value {
    if let Value::String(text) = payload {
        json!({"content":text,"allowed_mentions":{"parse":[]}})
    } else {
        payload
    }
}
