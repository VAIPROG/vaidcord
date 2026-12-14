//! Inspect an embed's JSON before posting it.
use vaidcord::Embed;
fn main() -> Result<(), serde_json::Error> {
    let status = Embed::new()
        .title("Sound check")
        .color(0x9b81ff)
        .field("Channel", "Studio", true)
        .field("Codec", "Opus / 48 kHz", true)
        .footer("Local preview");
    println!("{}", serde_json::to_string_pretty(&status)?);
    Ok(())
}
