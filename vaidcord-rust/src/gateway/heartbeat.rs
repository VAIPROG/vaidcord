// The parent supplies std atomics in production and Loom atomics in model tests.
use super::{AtomicBool, Ordering};

pub struct HeartbeatAck(AtomicBool);

impl HeartbeatAck {
    pub fn ready() -> Self {
        Self(AtomicBool::new(true))
    }

    pub fn acknowledge(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    pub fn take(&self) -> bool {
        self.0
            .compare_exchange(true, false, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
    }
}
