//! Run the four clients through mockcord/tests/webhooks.py with port 18081 free.
//! Run with mockcord/tests/webhooks.py.
use serde_json::json;
use vaidcord::MockCord;
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mock = MockCord::new();
    let api = mock.api();
    api.fetch_webhook(7).await?;
    api.modify_webhook(7, &json!({"name": "News"})).await?;
    let hook = api.webhook(7, "mock-hook")?.thread(8);
    hook.fetch().await?;
    hook.modify(json!({"name": "News"})).await?;
    hook.send("hello").await?;
    hook.get_message(42).await?;
    hook.edit(42, "updated").await?;
    hook.delete_message(42).await?;
    hook.github("push", json!({"ref": "main"})).await?;
    hook.slack(json!({"text": "hello"})).await?;
    hook.original().await?;
    hook.edit_original("updated").await?;
    hook.delete_original().await?;
    hook.delete().await?;
    api.delete_webhook_resource(7).await?;
    let ids = api.get_invite_target_users("team").await?;
    api.update_invite_target_users("team", &ids).await?;
    Ok(())
}
