//! Change the read chunk size and check that the Opus frame duration stays constant.
//! Feed a 48 kHz stereo s16le stream in short chunks without loading a track.
use tokio::io::{AsyncWriteExt, duplex};
use vaidcord::voice::{AudioSource, PcmSource};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), vaidcord::Error> {
    let (mut input, output) = duplex(512);
    let producer = tokio::spawn(async move {
        // One second of silent stereo PCM, delivered in 10 ms chunks.
        for _ in 0..100 {
            input.write_all(&[0; 1920]).await.unwrap();
        }
    });
    let mut track = PcmSource::new(output)?;
    // In a call, use call.play(&mut track).await? instead of this loop.
    let mut count = 0;
    while track.next_frame().await?.is_some() {
        count += 1;
    }
    producer.await.unwrap();
    assert_eq!(count, 50);
    println!("{count} packets ready for playback");
    Ok(())
}
