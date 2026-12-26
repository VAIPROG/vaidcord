"""Logging helpers for VaidCord."""

from __future__ import annotations

import logging
import os
import sys
from collections.abc import Callable
from dataclasses import dataclass, field
from datetime import UTC, datetime
from logging.handlers import TimedRotatingFileHandler
from pathlib import Path
from typing import Any, Literal, TextIO

BANNER = """#   #   ###   #####  ####    ####   ###   ####   ####
#   #  #   #    #    #   #  #      #   #  #   #  #   #
#   #  #####    #    #   #  #      #   #  ####   #   #
 # #   #   #    #    #   #  #      #   #  #  #   #   #
  #    #   #  #####  ####    ####   ###   #   #  ####"""
SUCCESS_LEVEL = 25
_DEFAULT_BOT_ID: str | None = None


def register_success_level() -> None:
    """Register SUCCESS log level and helper method."""
    if logging.getLevelName(SUCCESS_LEVEL) != "SUCCESS":
        logging.addLevelName(SUCCESS_LEVEL, "SUCCESS")

        def success(
            self: logging.Logger,
            msg: object,
            *args: object,
            **kwargs: Any,
        ) -> None:
            if self.isEnabledFor(SUCCESS_LEVEL):
                self._log(SUCCESS_LEVEL, msg, args, **kwargs)

        logging.Logger.success = success  # type: ignore[attr-defined]


@dataclass
class LogFileConfig:
    directory: str = "logs"
    filename: str = "vaidcord.log"
    mode: Literal["single", "time", "bot_time"] = "single"
    rotate_minutes: int = 5
    backup_count: int = 0
    utc: bool = False


@dataclass(frozen=True)
class LogEvent:
    level: str
    module: str
    message: str
    trace: tuple[str, ...] = ()


@dataclass(frozen=True)
class LogStyle:
    fg: int
    bg: int

    def __post_init__(self) -> None:
        if not all(isinstance(n, int) and 0 <= n <= 255 for n in (self.fg, self.bg)):
            raise ValueError("ANSI palette index must be 0..255")


@dataclass
class LogConfig:
    level: str | int = "INFO"
    color: bool = True
    prefix: str = "VAIDCORD"
    stream: TextIO = sys.stderr
    file: LogFileConfig | None = None
    compact: bool = True
    banner: bool = False
    date_format: str = "DD/MM/YYYY"
    user_module: str = "-"
    request_id: str = "-"
    styles: dict[str, LogStyle] = field(default_factory=dict)
    sink: Callable[[LogEvent], None] | None = None


class VaidcordContextFilter(logging.Filter):
    def filter(self, record: logging.LogRecord) -> bool:  # noqa: A003 - name is required by logging
        if not hasattr(record, "category"):
            record.category = _derive_category(record.name)
        if not hasattr(record, "bot_id"):
            record.bot_id = _derive_bot_id(record)
        if not hasattr(record, "event_id"):
            record.event_id = _derive_event_id(record)
        if not hasattr(record, "request_id"):
            record.request_id = _derive_request_id(record)
        return True


def set_default_bot_id(bot_id: str | int | None) -> None:
    """Remember a process-wide bot id for logs that cannot carry bot context."""
    global _DEFAULT_BOT_ID
    _DEFAULT_BOT_ID = None if bot_id is None else str(bot_id)


def get_default_bot_id() -> str | None:
    """Return the current process-wide bot id, if known."""
    return _DEFAULT_BOT_ID


_LABELS = {"WARNING": "WARN", "ERROR": "ERR", "CRITICAL": "CRASH"}
_THRESHOLDS = {"RETRYING": 30, "ERR": 40, "FAILED": 40, "CRASH": 50}


def _label(record: logging.LogRecord) -> str:
    return getattr(record, "vc_level", _LABELS.get(record.levelname, record.levelname))


def _trace(record: logging.LogRecord) -> tuple[str, ...]:
    """Keep the closest application and library locations, without locals or source text."""
    if record.levelno < logging.ERROR:
        return ()
    locations: dict[str, str] = {}

    def add(path: str, line: int, function: str) -> None:
        if path.startswith("<"):
            return
        file = Path(path)
        sdk = file.is_relative_to(Path(__file__).parent)
        origin = "SDK" if sdk else "APP"
        name = str(file.relative_to(Path(__file__).parent)) if sdk else file.name
        locations[origin] = f"{origin} {name}:{line} {function}"

    add(record.pathname, record.lineno, record.funcName or "?")
    if record.exc_info:
        tb = record.exc_info[2]
        while tb:
            code = tb.tb_frame.f_code
            add(code.co_filename, tb.tb_lineno, code.co_name)
            tb = tb.tb_next
    return tuple(locations.values())


class _Sink(logging.Handler):
    def __init__(self, callback: Callable[[LogEvent], None]) -> None:
        super().__init__()
        self.callback = callback

    def emit(self, record: logging.LogRecord) -> None:
        self.callback(LogEvent(_label(record), record.name, _format_log_message(record), _trace(record)))


def _column(name: str) -> str:
    return name.ljust(24) if len(name) <= 24 else "…" + name[-23:]


class VaidcordFormatter(logging.Formatter):
    def __init__(self, *, use_color: bool, prefix: str,
                 compact: bool = False, date_format: str = "DD/MM/YYYY",
                 user_module: str = "-", request_id: str = "-", styles: dict[str, LogStyle] | None = None) -> None:
        super().__init__()
        self._use_color = use_color
        self._prefix = prefix
        self._compact = compact
        self._styles = styles or {}
        self._date = date_format
        self._user_module = user_module
        self._request_id = request_id

    def format(self, record: logging.LogRecord) -> str:
        level = _label(record) if self._compact else getattr(record, "vc_level", record.levelname)
        category = getattr(record, "category", "GENERAL")
        bot_id = getattr(record, "bot_id", "-")
        event_id = getattr(record, "event_id", "-")
        request_id = getattr(record, "request_id", "-")
        message = _format_log_message(record)
        trace = "".join(f"\n    at {location}" for location in _trace(record))
        level = level.ljust(8)
        category = str(category).ljust(12)

        bot_pad = " " * max(0, 20 - len(str(bot_id)))
        event_pad = " " * max(0, 20 - len(str(event_id)))
        request_pad = " " * max(0, 36 - len(str(request_id)))
        if self._use_color:
            style = self._styles.get(_label(record))
            ansi = _background_for_level(record.levelname)
            if style:
                ansi = f"\x1b[38;5;{style.fg};48;5;{style.bg}m"
            level = _badge(level, ansi)
            category = _badge(str(category), _BG_CONTEXT)
            bot_id = _paint(str(bot_id), _FG_BOT)
            event_id = _paint(str(event_id), _FG_EVENT)
            request_id = _paint(str(request_id), _FG_REQUEST)

        if self._compact:
            now = datetime.fromtimestamp(record.created, UTC)
            day = self._date.replace("YYYY", f"{now.year:04}").replace("MM", f"{now.month:02}").replace("DD", f"{now.day:02}")
            duration = getattr(record, "duration_ms", None)
            if isinstance(record.msg, dict):
                duration = record.msg.get("duration_ms", duration)
            processed = f"{duration:.3f} ms" if isinstance(duration, (int, float)) else "-"
            timestamp = f"{day} {now:%H:%M:%S}:{int(record.msecs):03}"
            user = getattr(record, "user_module", self._user_module)
            lib = record.name
            if lib != "vaidcord" and not lib.startswith("vaidcord."):
                user, lib = lib, "-"
            req = getattr(record, "request_id", "-")
            if req == "-":
                req = self._request_id
            return (
                f"{timestamp} :: [ {processed:>14} ] :: [ {level} ] :: [ {_column(user)} ] :: [ {_column(lib)} ]"
                f" :: [ {message} ] :: [ {req} ]{trace}"
            )
        return (
            f"{self._prefix} | [{level}] | [{category}] | "
            f"Bot id=\"{bot_id}\"{bot_pad} | Event id=\"{event_id}\"{event_pad} | "
            f"Request id=\"{request_id}\"{request_pad} | {message}{trace}"
        )


class BotTimedRotatingFileHandler(logging.Handler):
    """Timed rotating file handler that splits files by bot id."""

    def __init__(
        self,
        base_path: Path,
        *,
        interval_minutes: int,
        backup_count: int,
        utc: bool,
    ) -> None:
        super().__init__()
        self._base_path = base_path
        self._interval = interval_minutes
        self._backup_count = backup_count
        self._utc = utc
        self._handlers: dict[str, TimedRotatingFileHandler] = {}

    def setFormatter(self, fmt: logging.Formatter | None) -> None:  # noqa: N802 - logging API
        super().setFormatter(fmt)
        for handler in self._handlers.values():
            handler.setFormatter(fmt)

    def addFilter(  # noqa: N802 - logging API
        self,
        filt: Any,
    ) -> None:
        super().addFilter(filt)
        for handler in self._handlers.values():
            handler.addFilter(filt)

    def emit(self, record: logging.LogRecord) -> None:
        bot_id = str(getattr(record, "bot_id", "unknown"))
        handler = self._handlers.get(bot_id)
        if handler is None:
            filename = _bot_filename(self._base_path, bot_id)
            handler = TimedRotatingFileHandler(
                filename,
                when="M",
                interval=self._interval,
                backupCount=self._backup_count,
                utc=self._utc,
                encoding="utf-8",
            )
            if self.formatter:
                handler.setFormatter(self.formatter)
            for filt in self.filters:
                handler.addFilter(filt)
            self._handlers[bot_id] = handler
        handler.emit(record)

    def close(self) -> None:
        for handler in self._handlers.values():
            handler.close()
        self._handlers.clear()
        super().close()


def configure_logging(config: LogConfig | None = None) -> None:
    """Configure VaidCord logging handlers and formatters."""
    register_success_level()
    config = config or LogConfig()

    logger = logging.getLogger("vaidcord")
    for previous in list(logger.handlers):
        logger.removeHandler(previous)
        if getattr(previous, "_vaidcord_owned", False):
            previous.close()
    logger.setLevel(_THRESHOLDS.get(str(config.level), config.level))
    logger.propagate = False

    use_color = bool(
        config.color and not os.getenv("NO_COLOR") and os.getenv("TERM") != "dumb"
        and getattr(config.stream, "isatty", lambda: False)()
    )
    def make_formatter(color: bool) -> VaidcordFormatter:
        return VaidcordFormatter(
            use_color=color, prefix=config.prefix, compact=config.compact, styles=config.styles,
            date_format=config.date_format, user_module=config.user_module, request_id=config.request_id,
        )

    if config.banner and config.sink is None:
        print(BANNER, file=config.stream)
    formatter = make_formatter(use_color)
    context_filter = VaidcordContextFilter()

    stream_handler: logging.Handler = (
        _Sink(config.sink) if config.sink else logging.StreamHandler(config.stream)
    )
    stream_handler.setFormatter(formatter)
    stream_handler.addFilter(context_filter)
    stream_handler._vaidcord_owned = True  # type: ignore[attr-defined]
    logger.addHandler(stream_handler)

    if config.file:
        file_handler = _build_file_handler(
            config.file, make_formatter(False),
            context_filter,
        )
        file_handler._vaidcord_owned = True  # type: ignore[attr-defined]
        logger.addHandler(file_handler)


class Logger(logging.LoggerAdapter[logging.Logger]):
    def _tag(self, label: str, level: int, msg: object, *args: object, **kwargs: Any) -> None:
        extra = {**(self.extra or {}), **kwargs.pop("extra", {}), "vc_level": label}
        kwargs["stacklevel"] = kwargs.get("stacklevel", 1) + 2
        self.logger.log(level, msg, *args, extra=extra, **kwargs)

    def success(self, msg: object, *args: object, **kwargs: Any) -> None:
        self._tag("SUCCESS", 25, msg, *args, **kwargs)

    def retrying(self, msg: object, *args: object, **kwargs: Any) -> None:
        self._tag("RETRYING", 30, msg, *args, **kwargs)

    def warn(self, msg: object, *args: object, **kwargs: Any) -> None:
        self.warning(msg, *args, **kwargs)

    def err(self, msg: object, *args: object, **kwargs: Any) -> None:
        self._tag("ERR", 40, msg, *args, **kwargs)

    def failed(self, msg: object, *args: object, **kwargs: Any) -> None:
        self._tag("FAILED", 40, msg, *args, **kwargs)

    def crash(self, msg: object, *args: object, **kwargs: Any) -> None:
        self._tag("CRASH", 50, msg, *args, **kwargs)


def get_logger(
    name: str,
    *,
    category: str | None = None,
    bot_id: str | int | None = None,
    user_module: str | None = None,
    request_id: str | None = None,
) -> Logger:
    """Return a logger adapter with optional category/bot id fields."""
    extra: dict[str, str] = {}
    if user_module is not None:
        extra["user_module"] = user_module
    if request_id is not None:
        extra["request_id"] = request_id
    if category is not None:
        extra["category"] = category
    if bot_id is not None:
        extra["bot_id"] = str(bot_id)
    return Logger(logging.getLogger(name), extra)


def _build_file_handler(
    config: LogFileConfig,
    formatter: logging.Formatter,
    context_filter: logging.Filter,
) -> logging.Handler:
    directory = Path(config.directory)
    directory.mkdir(parents=True, exist_ok=True)
    base_path = directory / config.filename

    if config.mode == "single":
        handler: logging.Handler = logging.FileHandler(base_path, encoding="utf-8")
    elif config.mode == "time":
        handler = TimedRotatingFileHandler(
            base_path,
            when="M",
            interval=config.rotate_minutes,
            backupCount=config.backup_count,
            utc=config.utc,
            encoding="utf-8",
        )
    elif config.mode == "bot_time":
        handler = BotTimedRotatingFileHandler(
            base_path,
            interval_minutes=config.rotate_minutes,
            backup_count=config.backup_count,
            utc=config.utc,
        )
    else:
        raise ValueError(f"Unsupported log file mode: {config.mode}")

    handler.setFormatter(formatter)
    handler.addFilter(context_filter)
    return handler


def _derive_category(logger_name: str) -> str:
    name = logger_name.lower()
    if "router" in name:
        return "ROUTING"
    if "fsm" in name:
        return "FSM"
    if "filter" in name:
        return "FILTERS"
    if "middleware" in name:
        return "MIDDLEWARES"
    if "gateway" in name:
        return "GATEWAY"
    if "http" in name or "api_client" in name or "oauth" in name:
        return "API"
    if "mock" in name:
        return "MOCK"
    if "bot" in name:
        return "BOT"
    return "GENERAL"


def _derive_bot_id(record: logging.LogRecord) -> str:
    payload = _record_mapping(record)
    if payload is not None and payload.get("bot_id") is not None:
        return str(payload["bot_id"])
    event = getattr(record, "event", None)
    if event is not None:
        bot = getattr(event, "bot", None)
        if bot is not None:
            user = getattr(bot, "user", None)
            if user is not None and getattr(user, "id", None) is not None:
                return str(user.id)
            if getattr(bot, "id", None) is not None:
                return str(bot.id)
    if _DEFAULT_BOT_ID is not None:
        return _DEFAULT_BOT_ID
    return "-"


def _derive_event_id(record: logging.LogRecord) -> str:
    payload = _record_mapping(record)
    if payload is not None:
        for key in ("event_id", "message_id"):
            if payload.get(key) is not None:
                return str(payload[key])
    event = getattr(record, "event", None)
    if event is not None:
        event_id = getattr(event, "event_id", None)
        if event_id is not None:
            return str(event_id)
        message = getattr(event, "message", None)
        if message is not None and getattr(message, "id", None) is not None:
            return str(message.id)
        event_type = getattr(event, "type", None)
        if event_type is not None:
            return str(getattr(event_type, "value", event_type))
    return "-"


def _derive_request_id(record: logging.LogRecord) -> str:
    payload = _record_mapping(record)
    if payload is not None and payload.get("request_id") is not None:
        return str(payload["request_id"])
    return "-"


def _record_mapping(record: logging.LogRecord) -> dict[str, Any] | None:
    if isinstance(record.msg, dict):
        return record.msg
    return None


def _format_log_message(record: logging.LogRecord) -> str:
    payload = _record_mapping(record)
    if payload is None:
        return record.getMessage()
    event = payload.get("event", "event")
    fields = [
        f"{key}={value!r}"
        for key, value in payload.items()
        if key not in {"event", "bot_id", "event_id", "message_id", "request_id"}
    ]
    if not fields:
        return str(event)
    return f"{event} " + " ".join(fields)


def _bot_filename(base_path: Path, bot_id: str) -> Path:
    stem = base_path.stem
    suffix = "".join(base_path.suffixes) or ".log"
    return base_path.with_name(f"{stem}.bot-{bot_id}{suffix}")


_BG_BY_LEVEL = {
    "DEBUG": "\x1b[48;5;238m\x1b[38;5;250m",
    "INFO": "\x1b[48;5;24m\x1b[38;5;195m",
    "SUCCESS": "\x1b[48;5;22m\x1b[38;5;194m",
    "WARNING": "\x1b[48;5;94m\x1b[38;5;230m",
    "ERROR": "\x1b[48;5;88m\x1b[38;5;224m",
    "CRITICAL": "\x1b[48;5;52m\x1b[38;5;225m",
}
_BG_CONTEXT = "\x1b[48;5;236m\x1b[38;5;159m"
_FG_BOT = "\x1b[38;5;120m"
_FG_EVENT = "\x1b[38;5;213m"
_FG_REQUEST = "\x1b[38;5;111m"
_BOLD = "\x1b[1m"
_RESET = "\x1b[0m"


def _background_for_level(level: str) -> str:
    return _BG_BY_LEVEL.get(level, "\x1b[48;5;238m\x1b[38;5;250m")


def _badge(value: str, style: str) -> str:
    return f"{style}{_BOLD}{value}{_RESET}"


def _paint(value: str, color: str) -> str:
    return f"{color}{value}{_RESET}"


register_success_level()
