"""Verify cleanup without a Discord account or network traffic."""

from pathlib import Path
from unittest.mock import AsyncMock, call

import pytest

from vaidcord.api_client import APIClient


def test_invalid_attempt_limit():
    with pytest.raises(ValueError, match="max_attempts"):
        APIClient("local", max_attempts=0)


@pytest.fixture
def runner(monkeypatch):
    monkeypatch.syspath_prepend(str(Path(__file__).resolve().parents[2] / "tools/live"))
    import run

    return run


async def test_guild_mismatch_never_writes(monkeypatch, runner):
    api = AsyncMock()
    api.fetch_guild.return_value = {"id": "1", "name": "Different server"}
    monkeypatch.setenv("DISCORD_BOT_TOKEN", "local")
    monkeypatch.setattr(runner, "APIClient", lambda *args, **kwargs: api)
    with pytest.raises(RuntimeError, match="wrong guild"):
        await runner.main(1, "Sandbox", None)
    assert api.method_calls == [call.fetch_guild(1), call.close()]


async def test_cleanup_on_webhook_failure(runner):
    api = AsyncMock()
    api.get_current_user.return_value = {"id": "6"}
    api.create_guild_role.return_value = {"id": "2"}
    api.get_guild_role.return_value = {"color": 0x7861ED}
    api.create_guild_channel.return_value = {"id": "3"}
    api.fetch_channel.return_value = {
        "name": "vc-check-test",
        "guild_id": "1",
        "permission_overwrites": [{"id": "1", "deny": "1024"}],
    }
    api.send_message.return_value = {"id": "4"}
    api.fetch_message.return_value = {"content": "Python OK"}
    api.create_webhook.return_value = {"id": "5"}
    api.fetch_webhook.side_effect = TimeoutError()
    child = AsyncMock()

    with pytest.raises(TimeoutError):
        await runner.exercise(api, 1, "vc-check-test", child)
    child.assert_not_awaited()
    assert api.method_calls[-3:] == [
        call.delete_webhook_resource(5),
        call.delete_channel(3),
        call.delete_guild_role(1, 2),
    ]
