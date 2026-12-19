use vaidcord::{Client, Config};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut config = Config::new("local");
    config.base_url = "http://127.0.0.1:18081/api".into();
    let stage = Client::new(config).get_stage_instance_typed(42).await?;
    println!("{} {}", stage.channel_id, stage.topic);
    Ok(())
}
