//! Text operations scoped to a single channel.
use crate::{Client, Error, Message, MessagePayload};
use serde_json::json;

pub struct Chat<'a> {
    client: &'a Client,
    channel: u64,
}

impl Client {
    pub fn chat(&self, channel: u64) -> Chat<'_> {
        Chat {
            client: self,
            channel,
        }
    }
}

fn text(content: impl Into<String>) -> MessagePayload {
    let mut payload = MessagePayload::text(content);
    payload.allowed_mentions = Some(json!({"parse":[]}));
    payload
}

impl Chat<'_> {
    pub async fn say(&self, content: impl Into<String>) -> Result<Message, Error> {
        self.client.send_message(self.channel, &text(content)).await
    }

    pub async fn reply(&self, id: u64, content: &str) -> Result<Message, Error> {
        let body = json!({
            "content": content,
            "allowed_mentions": {"parse": [], "replied_user": false},
            "message_reference": {"message_id": id.to_string()}
        });
        let path = format!("/channels/{}/messages", self.channel);
        self.client
            .request_json(reqwest::Method::POST, &path, Some(&body))
            .await
    }

    pub async fn edit(&self, id: u64, content: impl Into<String>) -> Result<Message, Error> {
        self.client
            .edit_message(self.channel, id, &text(content))
            .await
    }

    pub async fn get(&self, id: u64) -> Result<Message, Error> {
        self.client.get_message(self.channel, id).await
    }
    pub async fn delete(&self, id: u64) -> Result<(), Error> {
        self.client.delete_message(self.channel, id).await
    }
    pub async fn typing(&self) -> Result<(), Error> {
        self.client.trigger_typing(self.channel).await
    }
    pub async fn react(&self, id: u64, emoji: &str) -> Result<(), Error> {
        self.client.create_reaction(self.channel, id, emoji).await
    }
    pub async fn super_react(&self, id: u64, emoji: &str) -> Result<(), Error> {
        self.client.create_super_reaction(self.channel, id, emoji).await
    }
    /// Remove both types of the caller's vote on this emoji.
    pub async fn unreact(&self, id: u64, emoji: &str) -> Result<(), Error> {
        self.client
            .delete_own_reaction(self.channel, id, emoji)
            .await
    }
    pub async fn pin(&self, id: u64) -> Result<(), Error> {
        self.client.pin_channel_message(self.channel, id).await
    }
    pub async fn unpin(&self, id: u64) -> Result<(), Error> {
        self.client.unpin_channel_message(self.channel, id).await
    }
}
