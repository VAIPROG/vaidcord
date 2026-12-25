// Compile the SDK source directly so Miri and Loom need no TLS or Opus runtime.
#[path = "../../../vaidcord-rust/src/formatter.rs"]
pub mod formatter;
pub mod error {
    #[derive(Debug)]
    pub enum Error {
        Voice(String),
    }
}
#[path = "../../../vaidcord-rust/src/voice/rtp.rs"]
pub mod rtp;

#[cfg(feature = "model")]
use loom::sync::atomic::{AtomicBool, Ordering};
#[cfg(feature = "model")]
#[path = "../../../vaidcord-rust/src/gateway/heartbeat.rs"]
pub mod heartbeat;

#[cfg(all(test, feature = "model"))]
#[test]
fn a_racing_ack_is_consumed_exactly_once() {
    use loom::{sync::Arc, thread};
    loom::model(|| {
        let ack = Arc::new(heartbeat::HeartbeatAck::ready());
        assert!(ack.take());
        let sender = ack.clone();
        let worker = thread::spawn(move || sender.acknowledge());
        let now = ack.take();
        worker.join().unwrap();
        assert_ne!(now, ack.take());
        assert!(!ack.take());
    })
}

#[cfg(all(test, feature = "properties"))]
mod properties {
    use super::{formatter, rtp};
    use proptest::prelude::*;
    proptest! {
        #[test]
        fn timestamp_ignores_worker_and_sequence(id in any::<u64>()){
            prop_assert_eq!(formatter::snowflake_time_ms(id),1420070400000+(id/4194304) as i64);
        }
        #[test]
        fn rtp_roundtrip(seq in any::<u16>(),time in any::<u32>(),source in any::<u32>(),payload in proptest::collection::vec(any::<u8>(),0..512)){
            let mut bytes=rtp::build_rtp_header(120,seq,time,source).to_vec();
            bytes.extend_from_slice(&payload);
            let decoded=rtp::parse_rtp_packet(&bytes).unwrap();
            prop_assert_eq!((decoded.sequence,decoded.timestamp,decoded.ssrc,decoded.payload),(seq,time,source,payload));
        }
    }
}
