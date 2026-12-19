//! Streaming signed 16-bit little-endian stereo PCM at 48 kHz.
use super::{AudioSource, opus::Encoder};
use crate::Error;
use tokio::io::{AsyncRead, AsyncReadExt};

/// Adapts a pipe, in-memory buffer or async file to a 20 ms Opus source.
pub struct PcmSource<R> {
    reader: R,
    encoder: Encoder,
    buffer: [u8; 3840],
    filled: usize,
}

impl<R: AsyncRead + Unpin + Send> PcmSource<R> {
    pub fn new(reader: R) -> Result<Self, Error> {
        Ok(Self {
            reader,
            encoder: Encoder::new()?,
            buffer: [0; 3840],
            filled: 0,
        })
    }
}

impl<R: AsyncRead + Unpin + Send> AudioSource for PcmSource<R> {
    async fn next_frame(&mut self) -> Result<Option<Vec<u8>>, Error> {
        while self.filled < self.buffer.len() {
            let n = self
                .reader
                .read(&mut self.buffer[self.filled..])
                .await
                .map_err(|e| Error::Voice(format!("PCM read: {e}")))?;
            if n == 0 {
                if self.filled == 0 {
                    return Ok(None);
                }
                if !self.filled.is_multiple_of(4) {
                    return Err(Error::Voice("truncated stereo sample".into()));
                }
                break;
            }
            self.filled += n;
        }
        let mut pcm = [0; 1920];
        for (sample, bytes) in pcm
            .iter_mut()
            .zip(self.buffer[..self.filled].as_chunks::<2>().0)
        {
            *sample = i16::from_le_bytes(*bytes);
        }
        self.filled = 0;
        self.encoder.encode(&pcm).map(Some)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn short_frame_is_padded_once_and_torn_samples_are_rejected() {
        let mut track = PcmSource::new(&[0u8; 3844][..]).unwrap();
        assert!(track.next_frame().await.unwrap().is_some());
        assert!(track.next_frame().await.unwrap().is_some());
        assert!(track.next_frame().await.unwrap().is_none());
        let mut broken = PcmSource::new(&[0u8; 3][..]).unwrap();
        assert!(broken.next_frame().await.is_err());
    }
}
