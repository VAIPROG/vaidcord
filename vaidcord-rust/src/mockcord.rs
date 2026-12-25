//! Scenario helpers bound exclusively to the loopback MockCord service.
use crate::{Client, Config, Error, Message};
use reqwest::Method;
use serde_json::json;

pub struct MockCord(Client);

impl Default for MockCord {
    fn default() -> Self {
        Self::new()
    }
}

impl MockCord {
    pub fn new() -> Self {
        Self(Client::new(Config::for_mode("MOCK", "").unwrap()))
    }

    /// Set or remove a synthetic user's burst reaction. Safe to retry.
    pub async fn super_react(
        &self,
        channel: u64,
        message: u64,
        user: u64,
        emoji: &str,
        present: bool,
    ) -> Result<(), Error> {
        let body = json!({
            "channel_id": channel.to_string(), "message_id": message.to_string(),
            "user_id": user.to_string(), "emoji": emoji, "burst": true, "present": present
        });
        let _: serde_json::Value = self
            .0
            .request_json(Method::POST, "/mock/reaction", Some(&body))
            .await?;
        Ok(())
    }

    pub async fn create_guild(&self, name: &str) -> Result<u64, Error> {
        let row: serde_json::Value = self
            .0
            .request_json(Method::POST, "/mock/guilds", Some(&json!({"name":name})))
            .await?;
        row["id"]
            .as_str()
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| Error::Other("invalid guild ID".into()))
    }

    pub async fn set_boosts(&self, guild: u64, count: u32) -> Result<serde_json::Value, Error> {
        self.0
            .request_json(
                Method::PUT,
                &format!("/mock/guilds/{guild}/boosts"),
                Some(&json!({"count":count})),
            )
            .await
    }

    pub async fn create_voice_channel(&self, guild: u64, name: &str) -> Result<u64, Error> {
        let row = self
            .0
            .create_guild_channel(guild, &json!({"name":name,"type":2}))
            .await?;
        row["id"]
            .as_str()
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| Error::Other("invalid voice channel ID".into()))
    }

    pub async fn create_channel(&self, name: &str) -> Result<u64, Error> {
        let value = self
            .0
            .create_guild_channel(999, &json!({"name":name,"type":0}))
            .await?;
        value["id"]
            .as_str()
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| Error::Other("invalid channel ID".into()))
    }

    pub async fn create_bot(&self, name: &str) -> Result<Self, Error> {
        let user: crate::User = self
            .0
            .request_json(Method::POST, "/mock/bots", Some(&json!({"username":name})))
            .await?;
        let id = user
            .id
            .parse::<u64>()
            .map_err(|_| Error::Other("invalid bot ID".into()))?;
        let mut cfg = Config::for_mode("MOCK", "").unwrap();
        cfg.token = format!("local-{id}");
        Ok(Self(Client::new(cfg)))
    }

    pub fn api(&self) -> &Client {
        &self.0
    }

    /// Patch a local profile. Pass JSON null to clear an avatar or bio.
    pub async fn set_profile(
        &self,
        user: u64,
        fields: &serde_json::Value,
    ) -> Result<serde_json::Value, Error> {
        self.0
            .request_json(Method::PATCH, &format!("/mock/users/{user}"), Some(fields))
            .await
    }

    pub async fn inject_message(
        &self,
        channel: u64,
        user: u64,
        content: &str,
    ) -> Result<Message, Error> {
        let body =
            json!({"channel_id":channel.to_string(),"user_id":user.to_string(),"content":content});
        self.0
            .request_json(Method::POST, "/mock/messages", Some(&body))
            .await
    }

    /// Dispatch a stored button as a test user.
    pub async fn click_button(
        &self,
        channel: u64,
        message: u64,
        custom_id: &str,
        user: u64,
    ) -> Result<crate::Interaction, Error> {
        let body = json!({"channel_id":channel.to_string(),"message_id":message.to_string(),"custom_id":custom_id,"user_id":user.to_string()});
        self.0
            .request_json(Method::POST, "/mock/click", Some(&body))
            .await
    }

    pub async fn reset_channel(&self, channel: u64) -> Result<usize, Error> {
        #[derive(serde::Deserialize)]
        struct Reset {
            removed: usize,
        }
        let body = json!({"channel_id":channel.to_string()});
        let result: Reset = self
            .0
            .request_json(Method::POST, "/mock/reset", Some(&body))
            .await?;
        Ok(result.removed)
    }

    pub async fn states(&self) -> Result<Vec<StateReport>, Error> {
        self.0
            .request_json(Method::GET, "/mock/fsm", None::<&()>)
            .await
    }

    pub async fn report_state(
        &self,
        message: &Message,
        scope: &str,
        before: Option<&str>,
        after: Option<&str>,
    ) -> Result<StateReport, Error> {
        let body = json!({"channel_id":message.channel_id,"message_id":message.id,"scope":scope,"before":before,"after":after});
        self.0
            .request_json(Method::POST, "/mock/fsm", Some(&body))
            .await
    }

    pub async fn events(&self) -> Result<Vec<serde_json::Value>, Error> {
        self.0
            .request_json(Method::GET, "/mock/events", None::<&()>)
            .await
    }

    async fn fault(&self, body: serde_json::Value) -> Result<(), Error> {
        self.0
            .request_empty(Method::POST, "/mock/fault", Some(&body))
            .await
    }

    pub async fn drop_connection(&self, on_connect: bool) -> Result<(), Error> {
        self.fault(json!({"kind":"drop_connection","next":on_connect}))
            .await
    }

    pub async fn http_error(&self, status: u16) -> Result<(), Error> {
        self.fault(json!({"kind":"http_error","status":status}))
            .await
    }

    pub async fn index_pending(&self, count: u8, retry_after: u8) -> Result<(), Error> {
        self.fault(json!({"kind":"index_pending","count":count,"retry_after":retry_after}))
            .await
    }

    pub async fn clear_faults(&self) -> Result<(), Error> {
        self.fault(json!({"kind":"clear"})).await
    }
}

#[derive(Debug, serde::Deserialize)]
pub struct StateReport {
    pub channel_id: String,
    pub message_id: String,
    pub guild_id: String,
    pub user_id: String,
    pub scope: String,
    pub before: Option<String>,
    pub after: Option<String>,
}

impl MockCord {
    /// Inject a guest command and wait for a connected local bot.
    pub async fn ask(&self, channel: u64, user: u64, content: &str) -> Result<Message, Error> {
        let prompt = self.inject_message(channel, user, content).await?;
        self.wait_for_reply(&prompt).await
    }

    /// Local incoming webhook for channel 123.
    pub fn webhook(&self) -> crate::webhooks::WebhookClient {
        self.0.webhook(7, "mock-hook").expect("valid local fixture")
    }

    /// Return the first bot message after the prompt in its channel within five seconds.
    pub async fn wait_for_reply(&self, prompt: &Message) -> Result<Message, Error> {
        let body = json!({"channel_id":prompt.channel_id,"after":prompt.id,"author_id":self.0.config().token.strip_prefix("local-").unwrap_or("1"),"timeout_ms":5000});
        self.0
            .request_json(Method::POST, "/mock/wait", Some(&body))
            .await
    }
}

/// Owns one local MockCord process. Dropping the guard stops and reaps it.
pub struct MockCordProcess {
    child: std::process::Child,
    client: MockCord,
}

impl MockCord {
    /// Wait up to ten seconds for this child to bind its loopback port.
    pub fn launch(binary: impl AsRef<std::ffi::OsStr>) -> std::io::Result<MockCordProcess> {
        use std::io::{self, BufRead, BufReader};
        use std::process::{Command, Stdio};
        let client = Self::new();
        let child = Command::new(binary).stdout(Stdio::piped()).spawn()?;
        let mut guard = MockCordProcess { child, client };
        let output = guard.child.stdout.take().unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::Builder::new().spawn(move || {
            let mut reader = BufReader::new(output);
            let mut line = String::new();
            let ready = reader.read_line(&mut line).is_ok()
                && line.trim_end() == "MockCord http://127.0.0.1:18081";
            let _ = tx.send(ready);
            let _ = io::copy(&mut reader, &mut io::sink());
        })?;
        match rx.recv_timeout(std::time::Duration::from_secs(10)) {
            Ok(true) => Ok(guard),
            _ => Err(io::Error::other(
                "MockCord failed to start. Check port 18081",
            )),
        }
    }
}

impl std::ops::Deref for MockCordProcess {
    type Target = MockCord;
    fn deref(&self) -> &Self::Target {
        &self.client
    }
}

impl Drop for MockCordProcess {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
