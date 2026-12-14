//! Start vaidcord-py/examples/local_stage.py --serve first.
use vaidcord::{Client, Config, MessagePayload, ReactionQuery};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut config = Config::new("local");
    config.base_url = "http://127.0.0.1:18080/api".into();
    let client = Client::new(config);
    let me = client.get_current_user().await?;
    let msg = client
        .send_message(123, &MessagePayload::text("Pick a reaction"))
        .await?;
    for emoji in ["💜", "wave:42"] {
        client.create_reaction(123, &msg.id, emoji).await?;
        let page = |query| client.list_reactions(123, &msg.id, emoji, query);
        let users = page(ReactionQuery {
            limit: Some(1),
            ..Default::default()
        })
        .await?;
        assert_eq!(users[0].id, me.id);
        assert!(
            page(ReactionQuery {
                after: Some(me.id.parse()?),
                ..Default::default()
            })
            .await?
            .is_empty()
        );
        assert!(
            page(ReactionQuery {
                super_only: true,
                ..Default::default()
            })
            .await?
            .is_empty()
        );
        client.clear_emoji(123, &msg.id, emoji).await?;
        assert!(page(ReactionQuery::default()).await?.is_empty());
        println!("{emoji} added, paged and cleared");
    }
    Ok(())
}
