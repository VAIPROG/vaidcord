"""The example must stay offline unless the caller opts in."""

import importlib.util
import shutil
from pathlib import Path
from unittest.mock import AsyncMock, MagicMock, Mock

import pytest

from vaidcord.voice import opus

spec = importlib.util.spec_from_file_location(
    "voice_check", Path(__file__).parents[1] / "examples" / "voice_check.py"
)
assert spec and spec.loader
check = importlib.util.module_from_spec(spec)
spec.loader.exec_module(check)

pytestmark = pytest.mark.asyncio


async def test_offline_even_with_token(monkeypatch, capsys):
    pytest.importorskip("davey")
    pytest.importorskip("nacl")
    pytest.importorskip("cryptography")
    if not shutil.which("ffmpeg") or not opus.is_loaded():
        pytest.skip("requires ffmpeg and libopus")
    monkeypatch.setenv("DISCORD_BOT_TOKEN", "unused")
    monkeypatch.setattr(
        check, "Bot", Mock(side_effect=AssertionError("unexpected bot"))
    )
    await check.main()
    output = capsys.readouterr().out
    assert output.count("both notes verified") == 2
    assert "unused" not in output


@pytest.mark.parametrize("scenario", ["wrong_guild", "stage", "short", "ok"])
async def test_live_check_with_fake_bot(monkeypatch, tmp_path, scenario):
    monkeypatch.setenv("DISCORD_BOT_TOKEN", "placeholder")
    monkeypatch.setenv("VAIDCORD_VOICE_GUILD_ID", "42")
    monkeypatch.setenv("VAIDCORD_VOICE_CHANNEL_ID", "73")
    bot = MagicMock()
    bot.start = AsyncMock()
    bot.stop = AsyncMock()
    bot.wait_until_ready = AsyncMock(return_value=True)
    bot.api_client.fetch_channel = AsyncMock(
        return_value={
            "id": "73",
            "guild_id": "43" if scenario == "wrong_guild" else "42",
            "type": 13 if scenario == "stage" else 2,
        }
    )
    context = bot.voice_channel.return_value
    call = context.__aenter__.return_value
    call.play_file = AsyncMock(return_value=39 if scenario == "short" else 40)
    factory = Mock(return_value=bot)
    monkeypatch.setattr(check, "Bot", factory)
    if scenario == "ok":
        await check.live_check(tmp_path)
    else:
        with pytest.raises(ExceptionGroup) as error:
            await check.live_check(tmp_path)
        assert isinstance(
            error.value.exceptions[0],
            RuntimeError if scenario == "short" else ValueError,
        )
    assert factory.call_args.kwargs["auto_sync_commands"] is False
    if scenario in {"wrong_guild", "stage"}:
        bot.voice_channel.assert_not_called()
    else:
        bot.voice_channel.assert_called_once_with(42, 73, self_deaf=True)
        context.__aexit__.assert_awaited_once()
    bot.stop.assert_awaited_once()


@pytest.mark.parametrize("enabled", [False, True])
async def test_gateway_proxy_is_opt_in(enabled):
    bot = check.Bot(token="unused", trust_env=enabled)
    try:
        session = await bot._create_session()
        assert session.trust_env is enabled
    finally:
        await bot._close_session()


@pytest.mark.parametrize("received", [False, True])
async def test_receive_probe_only_reports_counts(received, capsys):
    call = MagicMock()
    call.stop_listening = AsyncMock()

    def listen(sink):
        if received:
            sink.write(check.VoiceFrame(1, 23456, 1, 1, b"packet", b"private"))
        return Mock(
            dropped_packets=3,
            drop_reasons={"dave_unencrypted": 3},
            padded_packets=2,
            padding_only_packets=1,
        )

    call.listen.side_effect = listen
    if received:
        await check.check_inbound(call, seconds=0)
    else:
        with pytest.raises(RuntimeError, match="No audio decoded"):
            await check.check_inbound(call, seconds=0)
    call.stop_listening.assert_awaited_once()
    output = capsys.readouterr().out
    assert f"Decoded {int(received)} incoming frames" in output
    assert "2 packets, 1 padding-only" in output
    assert "dave_unencrypted" in output and "Dropped 3 packets" in output
    assert "private" not in output and "23456" not in output
