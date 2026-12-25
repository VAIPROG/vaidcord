from types import SimpleNamespace
from unittest.mock import AsyncMock, Mock

import pytest

from vaidcord import Intents, Router
from vaidcord import errors as err
from vaidcord.filters import F
from vaidcord.types import Event, EventType, WebhookEventType
from vaidcord.voice import sources
from vaidcord.voice.dave.controller import (
    DaveBackendError,
    DaveOpcode,
    DavePayloadError,
    DaveProtocolController,
    DaveUnsupportedError,
)


def test_old_imports_explain_migration():
    import importlib

    for module in (
        "server",
        "gateway",
        "config",
        "bot",
        "ui",
        "ws_gateway",
        "types",
        "http",
        "builders",
        "snowflake",
    ):
        with pytest.raises(ImportError, match="MockCord"):
            importlib.import_module(f"vaidcord.mock.{module}")
    with pytest.raises(ImportError, match="MockCord"):
        from vaidcord.mock import MockDiscordServer  # noqa: F401


def test_voice_gateway_control_dispatch():
    backend = Mock(max_protocol_version=1)
    backend.handle_proposals.return_value = SimpleNamespace(
        payload={"ok": True}, binary=None
    )
    sent = []
    controller = DaveProtocolController(backend=backend, send_payload=sent.append)
    frame = {"ssrc": 42, "frame": b"frame"}
    assert controller.decrypt_frame(**frame) == b"frame"
    assert controller.handle_gateway_payload(DaveOpcode.PREPARE_TRANSITION, None)
    for op in (DaveOpcode.PREPARE_TRANSITION, DaveOpcode.EXECUTE_TRANSITION):
        assert controller.handle_gateway_payload(
            op, {"transition_id": 9, "protocol_version": 1}
        )
    assert controller.state.enabled
    assert sent[-1].data == {"transition_id": 9}
    assert controller.encrypt_frame(**frame) is backend.encrypt_frame.return_value
    assert controller.decrypt_frame(**frame) is backend.decrypt_frame.return_value
    for op in (
        DaveOpcode.TRANSITION_READY,
        DaveOpcode.MLS_EXTERNAL_SENDER,
        DaveOpcode.MLS_KEY_PACKAGE,
        DaveOpcode.MLS_PROPOSALS,
        DaveOpcode.MLS_COMMIT_WELCOME,
        DaveOpcode.MLS_ANNOUNCE_COMMIT_TRANSITION,
        DaveOpcode.MLS_WELCOME,
        DaveOpcode.MLS_INVALID_COMMIT_WELCOME,
    ):
        assert controller.handle_gateway_payload(op, {"id": 1})
    assert sent[-1].op == DaveOpcode.MLS_COMMIT_WELCOME
    backend.handle_welcome.assert_called_once_with({"id": 1})
    backend.handle_invalid_commit_welcome.assert_called_once_with({"id": 1})
    assert controller.handle_gateway_payload(
        DaveOpcode.EXECUTE_TRANSITION, {"protocol_version": 0}
    )
    assert not controller.state.enabled
    backend.handle_welcome.side_effect = RuntimeError("unavailable")
    with pytest.raises(DaveBackendError):
        controller.handle_gateway_payload(DaveOpcode.MLS_WELCOME, {})
    with pytest.raises(DavePayloadError):
        controller.handle_session_description({"dave_protocol_version": "invalid"})
    with pytest.raises(DaveUnsupportedError):
        DaveProtocolController().handle_session_description(
            {"dave_protocol_version": 1}
        )
    with pytest.raises(DaveUnsupportedError):
        DaveProtocolController().handle_gateway_payload(DaveOpcode.MLS_WELCOME, {})


def test_error_context_for_bot_operators():
    detail = {"content": {"_errors": [{"message": "too long", "code": "LENGTH"}]}}
    failure = err.DiscordAPIError("invalid", code=9999999, errors=detail)
    assert failure.error_code_enum is None and "too long" in str(failure)
    assert str(err.DiscordAPIError("bad")) == "bad"
    assert err.GatewayError("lost").should_reconnect
    assert err.VoiceGatewayError("lost").should_reconnect
    voice = err.VoiceGatewayError(
        "lost", close_code=next(iter(err.VoiceGatewayCloseCode))
    )
    assert "Should Reconnect" in str(voice)
    limit = err.RateLimitError(
        "wait", retry_after=0.1, global_limit=True, route="/gateway"
    )
    assert "Global Rate Limit" in str(limit) and "/gateway" in str(limit)
    assert err.MissingPermissions(
        "deny", missing_permissions=["send"]
    ).missing_permissions == ["send"]
    assert err.HierarchyError("deny", target_id=42).target_id == 42
    assert err.OAuth2Error("bad", error_type="expired").error_type == "expired"
    assert {"Unauthorized/Validation", "Other"} <= {
        code.category for code in err.DiscordErrorCode
    }


@pytest.mark.asyncio
async def test_filter_selectors():
    event = Event(
        EventType.MESSAGE_CREATE,
        {"count": 4, "items_list": ["!a", "!b"], "text": "hello"},
    )
    assert F.data["count"](event)
    assert await (F.data.count >= 4)(event) and await (F.data.count <= 4)(event)
    assert await (F.data.count < 5)(event) and await F.data.count.not_in([1, 2])(event)
    assert await F.data.text.endswith("lo")(event)
    assert not await F.data.text.cast(int).exists()(event)
    assert not await F.data.count.regex("a")(event)
    for selector in (F.data.items_list[...], F.data.items_list[:]):
        assert await selector.startswith("!")(event)
        assert not await selector.startswith("?")(event)
    event.data["items_list"] = []
    assert not await F.data.items_list[:].startswith("!")(event)


def test_router_shortcuts_and_registration_errors():
    router = Router(name="checks")

    async def handle(event):
        return event

    for kind in WebhookEventType:
        shortcut = getattr(router, "on_webhook_" + kind.name.lower(), None)
        if shortcut:
            shortcut()(handle)
            assert router.get_handlers(kind)
            router.clear_handlers(kind)
            assert not router.get_handlers(kind)
    router.on_reconnect_event()(handle)
    router.on_command_help()(handle)
    router.on_command_settings()(handle)
    assert "checks" in repr(router)
    router.clear_handlers()
    assert not router.get_handlers(EventType.RECONNECT)
    assert router._resolve_event_types("application_authorized") == [
        WebhookEventType.APPLICATION_AUTHORIZED
    ]
    for func in (router.command, router.on_command):
        with pytest.raises(ValueError):
            func()
    with pytest.raises(ValueError):
        router.register_middleware(handle, layer="missing")
    with pytest.raises(TypeError):
        router.include_router(42)
    with pytest.raises(ValueError):
        router.include_router(router)
    with pytest.raises(TypeError):
        router._resolve_event_types(123)
    with pytest.raises(ValueError):
        router._resolve_event_types("never")
    assert router.middleware_layer()(handle) is handle
    assert router.router_filter()(handle) is handle
    assert not Intents.unprivileged() & Intents.MESSAGE_CONTENT


@pytest.mark.asyncio
async def test_media_process_cleanup(monkeypatch):
    with pytest.raises(sources.MissingVoiceDependency):
        sources.FFmpegPCMAudio("track", executable="missing-ffmpeg-test")
    monkeypatch.setattr(sources.shutil, "which", lambda _: "ffmpeg")
    source = sources.FFmpegPCMAudio("track")
    await source._raise_if_failed()
    proc = Mock(returncode=None, wait=AsyncMock(side_effect=TimeoutError))
    source._process = proc
    await source._raise_if_failed()
    proc.returncode = 0
    await source._raise_if_failed()
    proc.returncode = 1
    proc.stderr.read = AsyncMock(return_value=b"bad audio")
    with pytest.raises(sources.AudioBackendError, match="bad audio"):
        await source._raise_if_failed()
    proc.returncode = None
    proc.wait.side_effect = [TimeoutError, 0]
    source._feeder = Mock()
    source._pipe_stream = Mock()
    source._pipe_stream.close.side_effect = OSError()
    await source.cleanup()
    proc.kill.assert_called_once()
    proc.terminate.side_effect = ProcessLookupError()
    source._process = proc
    await source.cleanup()
    writer = Mock()
    writer.close.side_effect = OSError()
    sources.with_suppress_close(writer)
