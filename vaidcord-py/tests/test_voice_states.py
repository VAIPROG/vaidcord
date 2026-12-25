import json
from pathlib import Path
from types import SimpleNamespace

import pytest

from vaidcord import Bot, EventType, VoiceState
from vaidcord.voice import VoiceServerUpdate
from vaidcord.voice.connection import VoiceManager

FIXTURE = Path(__file__).resolve().parents[2] / "vaidcord-rust/tests/fixtures/voice-states.json"


@pytest.mark.asyncio
@pytest.mark.parametrize("row", json.loads(FIXTURE.read_text()), ids=lambda row: row["name"])
async def test_shared_voice_states(row):
    manager = VoiceManager(SimpleNamespace(id=30))
    data = row["d"]
    event = await Bot(token="fixture", keep_raw_data=False)._parse_event(EventType.VOICE_STATE_UPDATE, data)
    manager.handle_gateway_event(row["t"], data)
    if row["expected"] is None:
        with pytest.raises(ValueError):
            VoiceState.from_gateway(data)
        assert 10 not in manager._states
        assert event.voice_state is None
        return
    state = manager._states[10]
    assert state.raw_data == data
    assert event.voice_state == state
    assert not event.voice_state.raw_data
    assert state.channel_id == (None if state.left else int(data["channel_id"]))
    assert {
        "left": state.left,
        "muted": state.is_muted,
        "deafened": state.is_deafened,
    } == row["expected"]


def test_voice_reprs_omit_secrets():
    assert "private" not in repr(VoiceServerUpdate(10, "private", "example.com"))
    assert "private" not in repr(VoiceState(10, 20, session_id="private"))


def test_voice_move_only_updates_current_session():
    manager = VoiceManager(SimpleNamespace(id=30))
    call = SimpleNamespace(state=VoiceState(10, 20, 30, "current"))
    manager._connections[10] = call
    data = {"user_id": "30", "guild_id": "10", "channel_id": "22", "self_deaf": True}
    manager.handle_gateway_event("VOICE_STATE_UPDATE", dict(data, session_id="old"))
    assert call.state.channel_id == 20
    manager.handle_gateway_event("VOICE_STATE_UPDATE", dict(data, session_id="current"))
    assert call.state.channel_id == 22 and call.state.is_deafened
