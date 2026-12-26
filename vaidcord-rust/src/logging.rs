//! Opt-in SDK logging. Custom sinks receive plain events, never terminal styling.
pub const BANNER: &str = "#   #   ###   #####  ####    ####   ###   ####   ####
#   #  #   #    #    #   #  #      #   #  #   #  #   #
#   #  #####    #    #   #  #      #   #  ####   #   #
 # #   #   #    #    #   #  #      #   #  #  #   #   #
  #    #   #  #####  ####    ####   ###   #   #  ####";
use std::{
    collections::HashMap,
    io::{self, IsTerminal, Write},
    sync::Arc,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LogLevel {
    Debug,
    Info,
    Success,
    Retrying,
    Warn,
    Err,
    Failed,
    Crash,
}
impl LogLevel {
    fn details(self) -> (&'static str, u8, u8) {
        match self {
            Self::Debug => ("DEBUG", 10, 238),
            Self::Info => ("INFO", 20, 24),
            Self::Success => ("SUCCESS", 25, 22),
            Self::Retrying => ("RETRYING", 30, 60),
            Self::Warn => ("WARN", 30, 94),
            Self::Err => ("ERR", 40, 124),
            Self::Failed => ("FAILED", 40, 88),
            Self::Crash => ("CRASH", 50, 52),
        }
    }
    pub fn label(self) -> &'static str {
        self.details().0
    }
}
#[derive(Debug, Clone, Copy)]
pub struct LogEvent<'a> {
    pub level: LogLevel,
    pub module: &'a str,
    pub message: &'a str,
    pub trace: &'a str,
}
type Sink = Arc<dyn Fn(LogEvent<'_>) + Send + Sync>;

#[derive(Clone)]
pub struct Logger {
    module: String,
    library: String,
    request: String,
    date: String,
    duration: Option<std::time::Duration>,
    created: &'static std::panic::Location<'static>,
    level: LogLevel,
    color: bool,
    styles: HashMap<LogLevel, (u8, u8)>,
    sink: Option<Sink>,
}
impl std::fmt::Debug for Logger {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Logger")
            .field("module", &self.module)
            .field("level", &self.level)
            .field("color", &self.color)
            .field("styles", &self.styles)
            .field("custom_sink", &self.sink.is_some())
            .finish()
    }
}

impl Logger {
    #[track_caller]
    pub fn new(module: impl Into<String>) -> Self {
        Self {
            module: module.into(),
            library: "-".into(),
            request: "-".into(),
            date: "DD/MM/YYYY".into(),
            duration: None,
            created: std::panic::Location::caller(),
            level: LogLevel::Info,
            color: io::stderr().is_terminal()
                && std::env::var_os("NO_COLOR").is_none_or(|x| x.is_empty())
                && std::env::var("TERM").as_deref() != Ok("dumb"),
            styles: HashMap::new(),
            sink: None,
        }
    }
    pub fn with_level(mut self, level: LogLevel) -> Self {
        self.level = level;
        self
    }
    pub fn without_color(mut self) -> Self {
        self.color = false;
        self
    }
    pub fn with_style(mut self, level: LogLevel, fg: u8, bg: u8) -> Self {
        self.styles.insert(level, (fg, bg));
        self
    }
    pub fn with_sink(mut self, sink: impl Fn(LogEvent<'_>) + Send + Sync + 'static) -> Self {
        self.sink = Some(Arc::new(sink));
        self
    }
    pub fn with_banner(self, show: bool) -> Self {
        if show {
            let _ = writeln!(io::stderr().lock(), "{BANNER}");
        }
        self
    }
    pub fn with_date_format(mut self, date: impl Into<String>) -> Self {
        self.date = date.into();
        self
    }
    pub fn with_library(mut self, name: impl Into<String>) -> Self {
        self.library = name.into();
        self
    }
    pub fn with_request_id(mut self, id: impl Into<String>) -> Self {
        self.request = id.into();
        self
    }
    pub fn with_duration(mut self, elapsed: std::time::Duration) -> Self {
        self.duration = Some(elapsed);
        self
    }
    pub fn format(&self, level: LogLevel, message: &str, color: bool) -> String {
        let (label, _, default_bg) = level.details();
        let badge = if color {
            let (fg, bg) = self.styles.get(&level).copied().unwrap_or((15, default_bg));
            format!("\x1b[1;38;5;{fg};48;5;{bg}m{label:<8}\x1b[0m")
        } else {
            format!("{label:<8}")
        };
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default();
        let stamp = timestamp(&self.date, now);
        let processed = self.duration.map_or_else(
            || "-".to_owned(),
            |d| format!("{:.3} ms", d.as_secs_f64() * 1000.0),
        );
        format!(
            "{stamp} :: [ {processed:>14} ] :: [ {badge} ] :: [ {:<24} ] :: [ {:<24} ] :: [ {message} ] :: [ {} ]",
            column(&self.module),
            column(&self.library),
            self.request
        )
    }
    #[track_caller]
    pub fn log(&self, level: LogLevel, message: &str) {
        self.emit(level, message, false);
    }

    #[track_caller]
    pub(crate) fn sdk_failed(&self, message: &str) {
        self.emit(LogLevel::Failed, message, true);
    }

    #[track_caller]
    fn emit(&self, level: LogLevel, message: &str, sdk: bool) {
        if level.details().1 < self.level.details().1 {
            return;
        }
        let trace = if level.details().1 >= 40 {
            let location = std::panic::Location::caller();
            let short = |path: &'static str| path.rsplit(['/', '\\']).next().unwrap_or(path);
            let file = short(location.file());
            let line = location.line();
            if sdk {
                format!(
                    "\n    at SDK {file}:{line}\n    logger created at {}:{}",
                    short(self.created.file()),
                    self.created.line()
                )
            } else {
                format!("\n    at APP {file}:{line}")
            }
        } else {
            String::new()
        };
        if let Some(sink) = &self.sink {
            sink(LogEvent {
                level,
                module: &self.module,
                message,
                trace: &trace,
            });
            return;
        }
        let _ = writeln!(
            io::stderr().lock(),
            "{}{trace}",
            self.format(level, message, self.color)
        );
    }
    pub fn debug(&self, message: &str) {
        self.log(LogLevel::Debug, message)
    }
    pub fn info(&self, message: &str) {
        self.log(LogLevel::Info, message)
    }
    pub fn success(&self, message: &str) {
        self.log(LogLevel::Success, message)
    }
    pub fn retrying(&self, message: &str) {
        self.log(LogLevel::Retrying, message)
    }
    pub fn warn(&self, message: &str) {
        self.log(LogLevel::Warn, message)
    }
    #[track_caller]
    pub fn err(&self, message: &str) {
        self.log(LogLevel::Err, message)
    }
    #[track_caller]
    pub fn failed(&self, message: &str) {
        self.log(LogLevel::Failed, message)
    }
    #[track_caller]
    pub fn crash(&self, message: &str) {
        self.log(LogLevel::Crash, message)
    }
}
fn column(value: &str) -> String {
    let count = value.chars().count();
    if count <= 24 {
        value.to_owned()
    } else {
        format!("…{}", value.chars().skip(count - 23).collect::<String>())
    }
}

// Gregorian dates repeat every 400 years. Start with the March-based civil year.
fn timestamp(pattern: &str, now: std::time::Duration) -> String {
    let secs = now.as_secs();
    let days = secs / 86400 + 719468;
    let cycle = days / 146097;
    let d = days % 146097;
    let y = (d - d / 1460 + d / 36524 - d / 146096) / 365;
    let ordinal = d - (365 * y + y / 4 - y / 100);
    let m = (5 * ordinal + 2) / 153;
    let day = ordinal - (153 * m + 2) / 5 + 1;
    let month = if m < 10 { m + 3 } else { m - 9 };
    let year = cycle * 400 + y + u64::from(month <= 2);
    let date = pattern
        .replace("YYYY", &format!("{year:04}"))
        .replace("MM", &format!("{month:02}"))
        .replace("DD", &format!("{day:02}"));
    format!(
        "{date} {:02}:{:02}:{:02}:{:03}",
        secs / 3600 % 24,
        secs / 60 % 60,
        secs % 60,
        now.subsec_millis()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn levels_and_palette() {
        let count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let copy = count.clone();
        let log = Logger::new("voice")
            .with_level(LogLevel::Info)
            .with_style(LogLevel::Err, 15, 196)
            .with_sink(move |e| {
                assert_eq!(e.module, "voice");
                assert_eq!(e.message, "test");
                if e.level == LogLevel::Err {
                    assert!(e.trace.contains("APP logging.rs:"));
                }
                assert_ne!(e.level.label(), "DEBUG");
                copy.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            });
        assert!(format!("{log:?}").contains("custom_sink: true"));
        log.debug("test");
        log.info("test");
        log.success("test");
        log.retrying("test");
        log.warn("test");
        log.err("test");
        log.failed("test");
        log.crash("test");
        assert_eq!(count.load(std::sync::atomic::Ordering::Relaxed), 7);
        assert!(
            log.format(LogLevel::Err, "test", false)
                .contains("[ ERR      ] :: [ voice ")
        );
        assert_eq!(
            timestamp(
                "MM.DD.YYYY",
                std::time::Duration::from_millis(1709164800007)
            ),
            "02.29.2024 00:00:00:007"
        );
        assert!(
            log.clone()
                .with_banner(false)
                .with_date_format("DD.MM.YYYY")
                .with_library("rest")
                .with_request_id("abc")
                .with_duration(std::time::Duration::from_micros(1250))
                .format(LogLevel::Info, "ok", false)
                .contains("1.250 ms")
        );
        assert!(
            log.format(LogLevel::Err, "test", true)
                .contains("38;5;15;48;5;196mERR     \x1b[0m")
        );
        Logger::new("test").without_color().info("plain");
        Logger::new("test")
            .with_sink(|e| {
                assert!(e.trace.contains("SDK logging.rs:"));
                assert!(e.trace.contains("logger created at"));
            })
            .sdk_failed("test");
    }
}
