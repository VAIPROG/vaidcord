import pytest

from vaidcord.fsm import (
    FSMManager,
    MemoryFSMStorage,
    SQLiteFSMStorage,
    State,
    StatesGroup,
)


@pytest.mark.parametrize("steps", [(), ("x", "x"), ("states",), ("class",), ("_private",), ("a:b",)])
def test_reject_bad_steps(steps):
    with pytest.raises(ValueError):
        StatesGroup.create("Form", *steps)


@pytest.mark.asyncio
@pytest.mark.parametrize("backend", [MemoryFSMStorage, SQLiteFSMStorage])
async def test_navigation(backend):
    form = StatesGroup.create("Signup", "name", "city", "confirm")
    assert form.state_names() == ("Signup:name", "Signup:city", "Signup:confirm")
    storage = backend()
    try:
        users = FSMManager(storage)
        current, other = users.member(999, 42), users.member(999, 43)
        assert await current.rewind(form) is None
        assert await current.advance(form) == form.name
        assert await current.rewind(form) is None
        await current.update_data(name="Luna")
        assert await current.advance(form) == form.city
        assert await current.advance(form) == form.confirm
        assert await current.advance(form) is None
        assert await current.get_state() == "Signup:confirm"
        assert await current.rewind(form) == form.city
        assert await current.get_data() == {"name": "Luna"}
        assert await other.get_state() is None
        assert await other.get_data() == {}
        assert await users.member(888, 42).get_state() is None
        with pytest.raises(ValueError, match="does not belong"):
            await current.advance(StatesGroup.create("Other", "name"))
        assert await current.get_state() == "Signup:city"
        await current.clear()
        assert await current.get_data() == {}
    finally:
        if isinstance(storage, SQLiteFSMStorage):
            await storage.close()


def test_explicit_state_names():
    class Form(StatesGroup):
        city = State("legacy.city")
        confirm = State()

    assert Form.adjacent("legacy.city") == Form.confirm
