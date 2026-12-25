//! REST operations with per-call credentials, optional responses or multipart bodies.
use crate::{Client, Error};
use reqwest::{
    Method,
    multipart::{Form, Part},
};
use serde_json::Value;

impl Client {
    async fn user_request(
        &self,
        method: Method,
        path: &str,
        token: &str,
        body: Option<&Value>,
    ) -> Result<Value, Error> {
        if token.is_empty() || token.contains(char::is_whitespace) {
            return Err(Error::Other("Expected an OAuth2 access token".into()));
        }
        let bytes = self.request_bytes(method, path, body, Some(token)).await?;
        if bytes.is_empty() {
            Ok(Value::Null)
        } else {
            Ok(serde_json::from_slice(&bytes)?)
        }
    }
    async fn upload_resource(
        &self,
        path: &str,
        filename: &str,
        data: &[u8],
        fields: &[(&str, &str)],
    ) -> Result<Value, Error> {
        let bytes = self
            .request_with(Method::POST, path, None, |req| {
                let mut form = Form::new();
                for (name, value) in fields {
                    form = form.text(name.to_string(), value.to_string());
                }
                req.multipart(form.part(
                    "file",
                    Part::bytes(data.to_vec()).file_name(filename.to_string()),
                ))
            })
            .await?;
        Ok(serde_json::from_slice(&bytes)?)
    }
    pub async fn upload_application_attachment(
        &self,
        application_id: u64,
        filename: &str,
        data: &[u8],
    ) -> Result<Value, Error> {
        if application_id == 0 {
            return Err(Error::Other("invalid Discord ID".into()));
        }
        self.upload_resource(
            &format!("/applications/{application_id}/attachment"),
            filename,
            data,
            &[],
        )
        .await
    }
    pub async fn edit_application_command_permissions(
        &self,
        application_id: u64,
        guild_id: u64,
        command_id: u64,
        token: &str,
        payload: &Value,
    ) -> Result<Value, Error> {
        if application_id == 0 || guild_id == 0 || command_id == 0 {
            return Err(Error::Other("invalid Discord ID".into()));
        }
        self.user_request(
            Method::PUT,
            &format!(
                "/applications/{application_id}/guilds/{guild_id}/commands/{command_id}/permissions"
            ),
            token,
            Some(payload),
        )
        .await
    }
    pub async fn update_application_role_connection_metadata(
        &self,
        application_id: u64,
        payload: &[Value],
    ) -> Result<Value, Error> {
        if application_id == 0 {
            return Err(Error::Other("invalid Discord ID".into()));
        }
        self.request_json(
            Method::PUT,
            &format!("/applications/{application_id}/role-connections/metadata"),
            Some(payload),
        )
        .await
    }
    pub async fn group_dm_add_recipient(
        &self,
        channel_id: u64,
        user_id: u64,
        payload: &Value,
    ) -> Result<Value, Error> {
        if channel_id == 0 || user_id == 0 {
            return Err(Error::Other("invalid Discord ID".into()));
        }
        let bytes = self
            .request_bytes(
                Method::PUT,
                &format!("/channels/{channel_id}/recipients/{user_id}"),
                Some(payload),
                None,
            )
            .await?;
        if bytes.is_empty() {
            Ok(Value::Null)
        } else {
            Ok(serde_json::from_slice(&bytes)?)
        }
    }
    pub async fn modify_guild_channel_positions(
        &self,
        guild_id: u64,
        payload: &[Value],
    ) -> Result<(), Error> {
        if guild_id == 0 {
            return Err(Error::Other("invalid Discord ID".into()));
        }
        self.request_empty(
            Method::PATCH,
            &format!("/guilds/{guild_id}/channels"),
            Some(payload),
        )
        .await
    }
    pub async fn add_guild_member(
        &self,
        guild_id: u64,
        user_id: u64,
        payload: &Value,
    ) -> Result<Value, Error> {
        if guild_id == 0 || user_id == 0 {
            return Err(Error::Other("invalid Discord ID".into()));
        }
        let bytes = self
            .request_bytes(
                Method::PUT,
                &format!("/guilds/{guild_id}/members/{user_id}"),
                Some(payload),
                None,
            )
            .await?;
        if bytes.is_empty() {
            Ok(Value::Null)
        } else {
            Ok(serde_json::from_slice(&bytes)?)
        }
    }
    pub async fn get_guild_new_member_welcome(&self, guild_id: u64) -> Result<Value, Error> {
        if guild_id == 0 {
            return Err(Error::Other("invalid Discord ID".into()));
        }
        let bytes = self
            .request_bytes(
                Method::GET,
                &format!("/guilds/{guild_id}/new-member-welcome"),
                None::<&Value>,
                None,
            )
            .await?;
        if bytes.is_empty() {
            Ok(Value::Null)
        } else {
            Ok(serde_json::from_slice(&bytes)?)
        }
    }
    pub async fn modify_guild_role_positions(
        &self,
        guild_id: u64,
        payload: &[Value],
    ) -> Result<Value, Error> {
        if guild_id == 0 {
            return Err(Error::Other("invalid Discord ID".into()));
        }
        self.request_json(
            Method::PATCH,
            &format!("/guilds/{guild_id}/roles"),
            Some(payload),
        )
        .await
    }
    pub async fn create_guild_sticker(
        &self,
        guild_id: u64,
        name: &str,
        description: &str,
        tags: &str,
        filename: &str,
        data: &[u8],
    ) -> Result<Value, Error> {
        if guild_id == 0 {
            return Err(Error::Other("invalid Discord ID".into()));
        }
        self.upload_resource(
            &format!("/guilds/{guild_id}/stickers"),
            filename,
            data,
            &[("name", name), ("description", description), ("tags", tags)],
        )
        .await
    }
    pub async fn bulk_update_lobby_members(
        &self,
        lobby_id: u64,
        payload: &[Value],
    ) -> Result<Value, Error> {
        if lobby_id == 0 {
            return Err(Error::Other("invalid Discord ID".into()));
        }
        self.request_json(
            Method::POST,
            &format!("/lobbies/{lobby_id}/members/bulk"),
            Some(payload),
        )
        .await
    }
    pub async fn update_user_message_external_moderation_metadata(
        &self,
        user_id_1: u64,
        user_id_2: u64,
        message_id: u64,
        payload: &Value,
    ) -> Result<(), Error> {
        if user_id_1 == 0 || user_id_2 == 0 || message_id == 0 {
            return Err(Error::Other("invalid Discord ID".into()));
        }
        self.request_empty(
            Method::PUT,
            &format!(
                "/partner-sdk/dms/{user_id_1}/{user_id_2}/messages/{message_id}/moderation-metadata"
            ),
            Some(payload),
        )
        .await
    }
    pub async fn partner_sdk_unmerge_provisional_account(
        &self,
        payload: &Value,
    ) -> Result<(), Error> {
        self.request_empty(
            Method::POST,
            "/partner-sdk/provisional-accounts/unmerge",
            Some(payload),
        )
        .await
    }
    pub async fn bot_partner_sdk_unmerge_provisional_account(
        &self,
        payload: &Value,
    ) -> Result<(), Error> {
        self.request_empty(
            Method::POST,
            "/partner-sdk/provisional-accounts/unmerge/bot",
            Some(payload),
        )
        .await
    }
    pub async fn partner_sdk_token(&self, payload: &Value) -> Result<Value, Error> {
        self.request_json(Method::POST, "/partner-sdk/token", Some(payload))
            .await
    }
    pub async fn bot_partner_sdk_token(&self, payload: &Value) -> Result<Value, Error> {
        self.request_json(Method::POST, "/partner-sdk/token/bot", Some(payload))
            .await
    }
    pub async fn delete_current_user_application_role_connection(
        &self,
        application_id: u64,
        token: &str,
    ) -> Result<(), Error> {
        if application_id == 0 {
            return Err(Error::Other("invalid Discord ID".into()));
        }
        self.user_request(
            Method::DELETE,
            &format!("/users/@me/applications/{application_id}/role-connection"),
            token,
            None::<&Value>,
        )
        .await
        .map(|_| ())
    }
    pub async fn get_current_user_application_role_connection(
        &self,
        application_id: u64,
        token: &str,
    ) -> Result<Value, Error> {
        if application_id == 0 {
            return Err(Error::Other("invalid Discord ID".into()));
        }
        self.user_request(
            Method::GET,
            &format!("/users/@me/applications/{application_id}/role-connection"),
            token,
            None::<&Value>,
        )
        .await
    }
    pub async fn update_current_user_application_role_connection(
        &self,
        application_id: u64,
        token: &str,
        payload: &Value,
    ) -> Result<Value, Error> {
        if application_id == 0 {
            return Err(Error::Other("invalid Discord ID".into()));
        }
        self.user_request(
            Method::PUT,
            &format!("/users/@me/applications/{application_id}/role-connection"),
            token,
            Some(payload),
        )
        .await
    }
    pub async fn get_current_user_connections(&self, token: &str) -> Result<Value, Error> {
        self.user_request(Method::GET, "/users/@me/connections", token, None::<&Value>)
            .await
    }
    pub async fn get_current_user_guild_member(
        &self,
        guild_id: u64,
        token: &str,
    ) -> Result<Value, Error> {
        if guild_id == 0 {
            return Err(Error::Other("invalid Discord ID".into()));
        }
        self.user_request(
            Method::GET,
            &format!("/users/@me/guilds/{guild_id}/member"),
            token,
            None::<&Value>,
        )
        .await
    }
}
