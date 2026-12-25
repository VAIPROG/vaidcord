//! Inspect an embed's JSON before posting it.
use vaidcord::Embed;
fn main() -> Result<(), serde_json::Error> {
    let status = Embed::new()
        .title("Sound check")
        .color(0x9b81ff)
        .field("Channel", "Studio", true)
        .field("Codec", "Opus / 48 kHz", true)
        .footer("Local preview");
    let payload = serde_json::to_value(status)?;
    assert_eq!(payload["fields"][1]["value"], "Opus / 48 kHz");
    println!("{}", serde_json::to_string_pretty(&payload)?);
    Ok(())
}
