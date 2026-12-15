use serde_json::json;
use vaidcord::{Client, Config, resources::FetchInviteQuery};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut config = Config::new("local");
    config.base_url = "http://127.0.0.1:18080/api".into();
    let api = Client::new(config);
    let invite = api
        .create_channel_invite(123, &json!({"max_age": 0}))
        .await?;
    let code = invite["code"].as_str().ok_or("missing invite code")?;
    let query = FetchInviteQuery {
        with_counts: Some(true),
        ..Default::default()
    };
    let details = api.fetch_invite(code, &query).await?;
    println!("Members: {}", details["approximate_member_count"]);
    api.delete_invite(code).await?;

    let template = api
        .create_guild_template(999, &json!({"name": "Community"}))
        .await?;
    let key = template["code"].as_str().ok_or("missing template code")?;
    api.update_guild_template(999, key, &json!({"description": "Public"}))
        .await?;
    let synced = api.sync_guild_template(999, key).await?;
    println!("Template: {} ({})", synced["name"], synced["description"]);
    api.delete_guild_template(999, key).await?;
    Ok(())
}
