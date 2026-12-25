#![no_main]
use libfuzzer_sys::fuzz_target;
use vaidcord_quality::{formatter, rtp};

fuzz_target!(|data: &[u8]| {
    if let Ok(packet) = rtp::parse_rtp_packet(data) {
        assert_eq!(packet.header.len() + packet.payload.len(), data.len());
        assert!(data.starts_with(&packet.header) && data.ends_with(&packet.payload));
    }
    if let Ok(text) = std::str::from_utf8(data) {
        let escaped = formatter::escape_markdown(text);
        assert!((text.len()..=2 * text.len()).contains(&escaped.len()));
    }
});
