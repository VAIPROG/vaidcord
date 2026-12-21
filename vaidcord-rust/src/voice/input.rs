//! Independent receive handle for full-duplex calls.
use super::{ReceivedFrame, opus::Decoder};
use crate::Error;
use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};
use tokio::sync::mpsc;

/// Packets discarded by the receive worker, excluding RTCP and padding-only packets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReceiveStats {
    pub invalid_transport: u64,
    pub unknown_speaker: u64,
    pub invalid_dave: u64,
    pub queue_full: u64,
}

#[derive(Default)]
pub(super) struct Counters {
    pub invalid_transport: AtomicU64,
    pub unknown_speaker: AtomicU64,
    pub invalid_dave: AtomicU64,
    pub queue_full: AtomicU64,
}

impl Counters {
    pub fn snapshot(&self) -> ReceiveStats {
        ReceiveStats {
            invalid_transport: self.invalid_transport.load(Ordering::Relaxed),
            unknown_speaker: self.unknown_speaker.load(Ordering::Relaxed),
            invalid_dave: self.invalid_dave.load(Ordering::Relaxed),
            queue_full: self.queue_full.load(Ordering::Relaxed),
        }
    }
}

/// One frame of interleaved stereo samples at 48 kHz.
pub struct PcmFrame {
    pub user_id: Option<u64>,
    pub ssrc: u32,
    pub sequence: u16,
    pub timestamp: u32,
    pub samples: Vec<i16>,
}

struct StreamDecoder {
    user: Option<u64>,
    codec: Decoder,
    last_used: u64,
}

/// Take this handle once with VoiceCall::take_input. Dropping it stops
/// receiving without closing the call or interrupting playback.
pub struct VoiceInput {
    rx: mpsc::Receiver<ReceivedFrame>,
    counters: Arc<Counters>,
    decoders: HashMap<u32, StreamDecoder>,
    tick: u64,
}

impl VoiceInput {
    pub(super) fn new(rx: mpsc::Receiver<ReceivedFrame>, counters: Arc<Counters>) -> Self {
        Self {
            rx,
            counters,
            decoders: HashMap::new(),
            tick: 0,
        }
    }
    pub fn stats(&self) -> ReceiveStats {
        self.counters.snapshot()
    }
    pub async fn recv(&mut self) -> Option<ReceivedFrame> {
        self.rx.recv().await
    }
    /// Consume the stream, discarding other speakers before decoding.
    pub async fn recv_from(&mut self, user: u64) -> Result<Option<PcmFrame>, Error> {
        while let Some(frame) = self.recv().await {
            if frame.user_id == Some(user) {
                return self.decode(frame);
            }
        }
        Ok(None)
    }
    /// Decode in arrival order. Keep one decoder per stream, resetting on reassignment.
    pub async fn recv_pcm(&mut self) -> Result<Option<PcmFrame>, Error> {
        let Some(frame) = self.recv().await else {
            return Ok(None);
        };
        self.decode(frame)
    }
    fn decode(&mut self, frame: ReceivedFrame) -> Result<Option<PcmFrame>, Error> {
        self.tick = self.tick.wrapping_add(1);
        if self.decoders.len() >= 128
            && !self.decoders.contains_key(&frame.ssrc)
            && let Some((&oldest, _)) = self.decoders.iter().min_by_key(|(_, d)| d.last_used)
        {
            self.decoders.remove(&oldest);
        }
        use std::collections::hash_map::Entry;
        let stream = match self.decoders.entry(frame.ssrc) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => entry.insert(StreamDecoder {
                user: frame.user_id,
                codec: Decoder::new()?,
                last_used: self.tick,
            }),
        };
        if stream.user != frame.user_id {
            stream.codec = Decoder::new()?;
            stream.user = frame.user_id;
        }
        stream.last_used = self.tick;
        let samples = stream.codec.decode(Some(&frame.opus), false)?;
        Ok(Some(PcmFrame {
            user_id: frame.user_id,
            ssrc: frame.ssrc,
            sequence: frame.sequence,
            timestamp: frame.timestamp,
            samples,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::voice::SILENCE_FRAME;

    #[tokio::test]
    async fn pcm_tracks_speakers_and_drains_before_eof() {
        let (tx, rx) = mpsc::channel(3);
        let mut input = VoiceInput::new(rx, Arc::default());
        for (ssrc, user_id) in [(1, 42), (2, 43), (1, 44)] {
            tx.send(ReceivedFrame {
                ssrc,
                user_id: Some(user_id),
                sequence: 1,
                timestamp: 960,
                opus: SILENCE_FRAME.to_vec(),
            })
            .await
            .unwrap();
        }
        drop(tx);
        let worker = tokio::spawn(async move {
            for expected in [42, 43, 44] {
                let frame = input.recv_pcm().await.unwrap().unwrap();
                assert_eq!(frame.user_id, Some(expected));
                assert_eq!(frame.samples.len(), 1920);
            }
            assert_eq!(input.decoders.len(), 2);
            assert_eq!(input.decoders[&1].user, Some(44));
            assert!(input.recv_pcm().await.unwrap().is_none());
        });
        worker.await.unwrap();
    }
}
