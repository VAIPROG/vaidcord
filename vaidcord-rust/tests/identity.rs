//! Run with MOCKCORD_TEST=1 against the local Rust server.
use vaidcord::MockCord;

#[tokio::test]
async fn identity_and_widget() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::var_os("MOCKCORD_TEST").is_none() {
        return Ok(());
    }
    let mock = MockCord::new();
    let api = mock.api();
    assert_eq!(
        api.get_current_authorization("mock-user").await?["scopes"][0],
        "openid"
    );
    assert_eq!(api.get_user_info("mock-user").await?["sub"], "2");
    assert!(api.get_user_info("invalid").await.is_err());
    assert_eq!(api.get_bot_application_info().await?["id"], "1");
    assert!(api.get_public_keys().await?["keys"].is_array());
    let image = api.get_guild_widget_png(999, "banner1").await?;
    assert_eq!(&image[..8], b"\x89PNG\r\n\x1a\n");
    assert!(api.get_guild_widget_png(999, "invalid").await.is_err());
    assert!(api.get_guild_widget_png(1, "shield").await.is_err());
    Ok(())
}
