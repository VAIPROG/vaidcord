import io
import logging
from types import SimpleNamespace

import pytest

from vaidcord.logging import LogConfig, LogFileConfig, configure_logging, get_logger


@pytest.fixture
def log():
    root = logging.getLogger("vaidcord")
    handlers, level, propagate = root.handlers[:], root.level, root.propagate
    root.handlers.clear()
    try:
        yield root
    finally:
        for handler in root.handlers:
            handler.close()
        root.handlers[:] = handlers
        root.setLevel(level)
        root.propagate = propagate


@pytest.mark.parametrize("mode", ["single", "time", "bot_time"])
def test_file_isolation_and_metadata(log, tmp_path, mode):
    stream = io.StringIO()
    configure_logging(
        LogConfig(stream=stream, compact=False, file=LogFileConfig(directory=str(tmp_path), mode=mode))
    )
    for bot_id in (12, 34):
        get_logger("vaidcord.router", bot_id=bot_id).info(
            {"event": "created", "message_id": bot_id + 1}
        )
    file_handler = log.handlers[-1]
    file_handler.setFormatter(file_handler.formatter)
    file_handler.addFilter(logging.Filter("vaidcord"))
    logging.getLogger("vaidcord.bot").success("delivered", extra={"bot_id": "12"})
    text = stream.getvalue()
    assert 'Event id="13"' in text and 'Bot id="34"' in text
    assert "delivered" in text
    if mode == "bot_time":
        assert "delivered" in (tmp_path / "vaidcord.bot-12.log").read_text()
        assert "delivered" not in (tmp_path / "vaidcord.bot-34.log").read_text()
    else:
        assert (tmp_path / "vaidcord.log").read_text() == text


def test_context_sources(log):
    stream = io.StringIO()
    configure_logging(LogConfig(stream=stream, compact=False))
    for name in ["fsm", "filters", "middleware", "mock", "bot", "unknown"]:
        logger = logging.getLogger("vaidcord." + name)
        logger.info(
            "received",
            extra={
                "event": SimpleNamespace(
                    bot=SimpleNamespace(user=SimpleNamespace(id=12)), event_id=42
                )
            },
        )
        logger.info(
            "sent",
            extra={
                "event": SimpleNamespace(
                    bot=SimpleNamespace(id=14), message=SimpleNamespace(id=33)
                )
            },
        )
        logger.info("hello", extra={"event": SimpleNamespace(type="HELLO")})
    assert all(
        label in stream.getvalue()
        for label in (
            "FSM",
            "FILTERS",
            "MIDDLEWARES",
            "MOCK",
            "BOT",
            "GENERAL",
            "HELLO",
            'Bot id="14"',
            'Event id="33"',
        )
    )


def test_custom_levels_and_sink(log):
    from vaidcord import LogEvent

    events = []
    configure_logging(LogConfig(sink=events.append, level="RETRYING"))
    voice = get_logger("vaidcord.voice")
    voice.success("quiet")
    voice.retrying("retry %s", 1)
    voice.warning("slow")
    voice.err("lost")
    voice.failed("join")
    voice.crash("closed")
    assert events[0] == LogEvent("RETRYING", "vaidcord.voice", "retry 1")
    assert [e.level for e in events] == ["RETRYING", "WARN", "ERR", "FAILED", "CRASH"]


def test_terminal_palette(log, monkeypatch, tmp_path):
    from vaidcord import LogStyle

    stream = io.StringIO()
    monkeypatch.setattr(stream, "isatty", lambda: True)
    monkeypatch.delenv("NO_COLOR", raising=False)
    monkeypatch.setenv("TERM", "xterm")
    config = LogConfig(stream=stream, compact=True, styles={"ERR": LogStyle(15, 196)},
                       file=LogFileConfig(directory=str(tmp_path)))
    configure_logging(config)
    get_logger("vaidcord.voice").err("lost")
    assert "38;5;15;48;5;196m" in stream.getvalue()
    plain = "[ ERR      ] :: [ -                        ] :: [ vaidcord.voice           ] :: [ lost ] :: [ - ]\n    at APP test_logging_files.py:"
    assert plain in (tmp_path / "vaidcord.log").read_text()
    monkeypatch.setenv("NO_COLOR", "1")
    configure_logging(LogConfig(stream=stream, compact=True))
    get_logger("vaidcord.voice").error("lost")
    assert plain in stream.getvalue()
    with pytest.raises(ValueError):
        LogStyle(-1, 0)


def test_error_trace_and_alignment(log):
    from vaidcord import LogStyle

    events = []
    configure_logging(LogConfig(sink=events.append))
    try:
        LogStyle(0, 999)
    except ValueError:
        get_logger("vaidcord.test").exception("bad style")
    assert any("APP test_logging_files.py:" in loc for loc in events[0].trace)
    assert any("SDK logging.py:" in loc for loc in events[0].trace)
    stream = io.StringIO()
    configure_logging(LogConfig(stream=stream, compact=True))
    get_logger("vaidcord.x").retrying("marker")
    get_logger("vaidcord.gateway").info("marker")
    assert len({row.index("marker") for row in stream.getvalue().splitlines()}) == 1

def test_banner_and_timestamp(log):
    import re

    from vaidcord.logging import BANNER

    stream = io.StringIO()
    configure_logging(LogConfig(stream=stream, banner=True, user_module="radio", date_format="MM.DD.YYYY"))
    get_logger("vaidcord.voice", request_id="req-8").info("joined")
    text = stream.getvalue()
    assert text.startswith(BANNER + "\n")
    assert re.search(r"\d{2}\.\d{2}\.\d{4} \d{2}:\d{2}:\d{2}:\d{3} :: ", text)
    assert "[ radio " in text and "[ vaidcord.voice " in text
    assert text.endswith("[ joined ] :: [ req-8 ]\n")
