"""Run the same state and data transitions through each storage adapter."""

import pytest

from vaidcord.fsm.state import State, StatesGroup
from vaidcord.fsm.storage.base import FSMScope, StorageKey
from vaidcord.fsm.storage.mongo import MongoFSMStorage
from vaidcord.fsm.storage.postgres import PostgresFSMStorage
from vaidcord.fsm.storage.redis import RedisFSMStorage
from vaidcord.fsm.storage.sqlite import SQLiteFSMStorage


class Survey(StatesGroup):
    name = State()
    done = State("done")


def test_state_declarations():
    assert Survey.states() == Survey.all() == (Survey.name, Survey.done)
    assert Survey.state_names() == ("Survey:name", "done")
    assert Survey.name == "Survey:name" and Survey.name == State("Survey:name")
    assert Survey.done != 1
    assert len({Survey.done, State("done")}) == 1
    assert repr(Survey.name) == "<State 'Survey:name'>"
    with pytest.raises(RuntimeError):
        str(State())
    with pytest.raises(TypeError):
        Survey()


class HashStore(dict):
    async def hget(self, key, field):
        return self.get(key, {}).get(field)

    async def hset(self, key, *, mapping):
        self.setdefault(key, {}).update({k: v.encode() for k, v in mapping.items()})

    async def hdel(self, key, field):
        self.get(key, {}).pop(field, None)

    async def delete(self, key):
        self.pop(key, None)


class Documents(dict):
    async def find_one(self, query, projection):
        return self.get(query["_id"])

    async def update_one(self, query, update, *, upsert):
        assert upsert
        self.setdefault(query["_id"], {}).update(update["$set"])

    async def delete_one(self, query):
        self.pop(query["_id"], None)


class Rows(dict):
    async def fetchrow(self, query, key):
        assert "WHERE key = $1" in query
        return self.get(key)

    async def execute(self, query, key, *values):
        if "DELETE FROM" in query:
            self.pop(key, None)
        else:
            assert "ON CONFLICT(key)" in query
            self[key] = dict(zip(("state", "data"), values, strict=True))


@pytest.mark.asyncio
@pytest.mark.parametrize(
    "factory",
    [
        lambda: RedisFSMStorage(HashStore()),
        lambda: MongoFSMStorage(Documents()),
        lambda: PostgresFSMStorage(Rows()),
        SQLiteFSMStorage,
    ],
    ids=["redis", "mongo", "postgres", "sqlite"],
)
async def test_storage_lifecycle(factory):
    store = factory()
    first, second = StorageKey.user(1), StorageKey.user(2)
    assert await store.get_state(first) is None
    assert await store.get_data(first) == {}
    await store.set_state_for(FSMScope.USER, Survey.name, user_id=1)
    assert await store.get_state(first) == "Survey:name"
    await store.set_many_states({first: Survey.done, second: Survey.name})
    assert await store.get_many_states([first, second]) == {
        first: "done",
        second: "Survey:name",
    }
    await store.set_data(first, {"text": "Привет"})
    assert await store.update_data(first, score=10) == {"text": "Привет", "score": 10}
    await store.set_state(first, None)
    assert await store.get_state(first) is None
    await store.set_data(second, {"text": "old", "tag": 2})
    assert await store.transition_data(first, second) == {
        "tag": 2,
        "text": "Привет",
        "score": 10,
    }
    assert await store.get_state(second) == "Survey:name"
    await store.transition_data(first, second, merge=False, clear_source=True)
    assert await store.get_data(second) == {"text": "Привет", "score": 10}
    assert await store.get_data(first) == {}
    if isinstance(store, SQLiteFSMStorage):
        snapshot = await store.export_snapshot()
        await store.clear(second)
        await store.import_snapshot(snapshot)
        assert await store.get_state(second) == "Survey:name"
        assert (await store.get_data(second))["score"] == 10
        await store.close()
