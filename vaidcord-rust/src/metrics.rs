use std::{
    collections::BTreeMap,
    fmt::Write,
    sync::Mutex,
    time::{Duration, Instant},
};

const LIMITS: [f64; 15] = [
    0.001, 0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1., 2.5, 5., 10., 30., 60., 120.,
];

#[derive(Debug, Default)]
struct Snapshot {
    statuses: BTreeMap<u16, u64>,
    bins: [u64; LIMITS.len() + 1],
    retries: u64,
    elapsed: Duration,
}

/// Bounded REST request statistics shared across client clones.
#[derive(Debug, Default)]
pub struct RestMetrics(Mutex<Snapshot>);

pub(crate) struct Timer<'a>(&'a RestMetrics, Instant);
impl Drop for Timer<'_> {
    fn drop(&mut self) {
        let elapsed = self.1.elapsed();
        let mut data = self.0.0.lock().unwrap_or_else(|e| e.into_inner());
        data.elapsed += elapsed;
        data.bins[LIMITS.partition_point(|&s| s < elapsed.as_secs_f64())] += 1;
    }
}
impl RestMetrics {
    pub(crate) fn start(&self) -> Timer<'_> {
        Timer(self, Instant::now())
    }
    pub(crate) fn attempt(&self, status: u16, retry: bool) {
        let mut data = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let status = if (100..=599).contains(&status) {
            status
        } else {
            0
        };
        *data.statuses.entry(status).or_default() += 1;
        data.retries += u64::from(retry);
    }
    pub fn prometheus(&self) -> String {
        let data = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let name = "vaidcord_rest_duration_seconds";
        let mut out = format!("# TYPE {name} histogram\n");
        let mut total = 0;
        for (i, count) in data.bins.iter().enumerate() {
            total += count;
            let le = LIMITS
                .get(i)
                .map_or_else(|| "+Inf".to_owned(), ToString::to_string);
            writeln!(out, "{name}_bucket{{sdk=\"rust\",le=\"{le}\"}} {total}").unwrap();
        }
        writeln!(
            out,
            "{name}_sum{{sdk=\"rust\"}} {}\n{name}_count{{sdk=\"rust\"}} {total}",
            data.elapsed.as_secs_f64()
        )
        .unwrap();
        writeln!(out,"# TYPE vaidcord_rest_retries_total counter\nvaidcord_rest_retries_total{{sdk=\"rust\"}} {}",data.retries).unwrap();
        out.push_str("# TYPE vaidcord_rest_attempts_total counter\n");
        for (status, count) in &data.statuses {
            let label = if *status == 0 {
                "network".to_owned()
            } else {
                status.to_string()
            };
            writeln!(
                out,
                "vaidcord_rest_attempts_total{{sdk=\"rust\",status=\"{label}\"}} {count}"
            )
            .unwrap();
        }
        out
    }
}
#[test]
fn attempts_and_requests() {
    let m = RestMetrics::default();
    let timer = m.start();
    m.attempt(429, false);
    m.attempt(200, true);
    drop(timer);
    let s = m.prometheus();
    for field in ["429", "200"] {
        assert!(s.contains(&format!("status=\"{field}\"}} 1")));
    }
    assert!(s.contains("_count{sdk=\"rust\"} 1"));
    assert!(s.contains("retries_total{sdk=\"rust\"} 1"));
}
