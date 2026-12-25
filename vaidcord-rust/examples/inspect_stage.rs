use vaidcord::MockCord;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mock = MockCord::new();
    let stage = mock.api().get_stage_instance_typed(42).await?;
    assert_eq!(stage.channel_id, "42");
    println!(
        "{} • {} • privacy {}",
        stage.guild_id, stage.topic, stage.privacy_level
    );
    Ok(())
}
