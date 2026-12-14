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
        LogConfig(stream=stream, file=LogFileConfig(directory=str(tmp_path), mode=mode))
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
    configure_logging(LogConfig(stream=stream))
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
