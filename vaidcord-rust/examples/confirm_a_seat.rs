//! Use a fresh MockCord workspace. Follow the lounge:yes button ID through the callback.
use futures_util::TryStreamExt;
use vaidcord::resources::SearchGuildMessagesQuery;
use vaidcord::{MessagePayload, MockCord};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mock = MockCord::new();
    let api = mock.api();
    mock.set_profile(
        42,
        &serde_json::json!({"username":"Luna","global_name":"Luna","bio":"Local voice check"}),
    )
    .await?;
    let prompt = MessagePayload::confirm("Join the lounge?", "lounge")?;
    let message = api.send_message(124, &prompt).await?;
    let click = mock
        .click_button(124, message.id.parse()?, "lounge:yes", 42)
        .await?;
    api.create_interaction_response(
        &click.id,
        &click.token,
        &vaidcord::InteractionResponse::message("Welcome!"),
    )
    .await?;
    let guest = mock.inject_message(124, 42, "!join").await?;
    assert_eq!(api.get_message(124, &guest.id).await?.author.id, "42");
    let report = mock
        .report_state(&guest, "member", None, Some("Signup:name"))
        .await?;
    assert!(
        mock.states()
            .await?
            .iter()
            .any(|row| row.message_id == report.message_id)
    );
    mock.index_pending(1, 0).await?;
    let hits: Vec<_> = api
        .iter_search_hits(
            999,
            SearchGuildMessagesQuery {
                author_id: Some(vec![42]),
                channel_id: Some(vec![124]),
                content: Some("!join".into()),
                ..Default::default()
            },
        )
        .try_collect()
        .await?;
    assert!(hits.iter().any(|hit| hit["id"] == guest.id));
    api.delete_message(124, &guest.id).await?;
    let sent = api
        .send_message(123, &MessagePayload::text("**Rust** online"))
        .await?;
    assert_eq!(sent.content, "**Rust** online");
    Ok(())
}
