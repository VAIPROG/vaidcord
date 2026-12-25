"""Inspect wire requests that are outside MockCord's local Discord subset."""

from unittest.mock import AsyncMock

import pytest
import pytest_asyncio
from aiohttp import web
from aiohttp.test_utils import TestServer

from vaidcord import Bot, HTTPClient, HTTPConfig


@pytest_asyncio.fixture
async def recorder():
    seen = []

    async def reply(request):
        path = request.path.removeprefix("/api/v10")
        body = (
            await request.post() if request.content_type.startswith("multipart") else {}
        )
        files = {k: v.file.read() for k, v in body.items() if hasattr(v, "file")}
        seen.append((request.method, path, request.headers, files))
        if (
            path.endswith(("/attachment", "/stickers"))
            and sum(row[1] == path for row in seen) == 1
        ):
            return web.Response(status=503)
        if path.endswith("/target-users"):
            if request.method == "GET":
                return web.Response(
                    text="wrong" if "bad" in path else "user_id\r\n9007199254740993\r\n"
                )
            if len([r for r in seen if r[0] == "PUT"]) == 1:
                return web.Response(status=503)
            return web.Response(status=204)
        if path == "/failure":
            return web.Response(text="unavailable", status=400)
        if path.endswith("/metadata") or path.endswith("/commands"):
            return web.json_response([])
        if path == "/empty":
            return web.Response()
        return web.json_response(
            {"id": "42", "type": 3, "path": path, "method": request.method}
        )

    app = web.Application()
    app.router.add_route("*", "/api/v10/{path:.*}", reply)
    async with TestServer(app) as server:
        bot = Bot(token="test", base_url=str(server.make_url("/api")))
        try:
            yield bot, seen
        finally:
            await bot.stop()


@pytest.mark.asyncio
async def test_multipart_retries_replay_the_same_csv(recorder):
    bot, seen = recorder
    api = bot.api_client
    assert await api.get_invite_target_users("team") == [9007199254740993]
    with pytest.raises(ValueError, match="header"):
        await api.get_invite_target_users("bad")
    with pytest.raises(TypeError):
        await api.update_invite_target_users("team", "42")
    await api.update_invite_target_users("team", [42])
    assert [row[3]["target_users_file"].splitlines() for row in seen[-2:]] == [
        [b"user_id", b"42"]
    ] * 2


@pytest.mark.asyncio
async def test_followup_and_command_routes(recorder):
    bot, seen = recorder
    api = bot.api_client
    hook = bot.webhook(7, "test-hook")
    await hook.github("push", {"ref": "main"})
    assert seen[-1][2]["X-GitHub-Event"] == "push"
    await hook.slack({"text": "status"})
    await hook.modify(name="Orbit")
    await hook.original()
    await hook.edit_original("hello")
    await hook.delete_original()
    await bot.create_followup_message(7, "test-hook", content="more")
    await api.fetch_webhook_message(7, "test-hook", 42)
    await api.edit_webhook_message(7, "test-hook", 42, {"content": "edited"})
    await api.delete_webhook_message(7, "test-hook", 42)
    await api.get_original_interaction_response(7, "test-hook")
    await api.edit_original_interaction_response(7, "test-hook", {"content": "done"})
    await api.delete_original_interaction_response(7, "test-hook")
    await api.edit_followup_message(7, "test-hook", 42, {"content": "edit"})
    await api.delete_followup_message(7, "test-hook", 42)
    await hook.delete()
    assert [r[0] for r in seen if r[1].endswith("@original")] == [
        "GET",
        "PATCH",
        "DELETE",
    ] * 2
    assert all(
        row[1].startswith("/webhooks/7/test-hook") and "Authorization" not in row[2]
        for row in seen
    )
    assert await api.list_global_commands(7) == []
    assert await api.bulk_overwrite_global_commands(7, []) == []
    assert await api.list_guild_commands(7, 9) == []
    assert await api.bulk_overwrite_guild_commands(7, 9, []) == []
    assert all(row[2]["Authorization"] == "Bot test" for row in seen[-4:])


@pytest.mark.asyncio
async def test_client_methods_and_account_routes(recorder):
    bot, seen = recorder
    assert "ready=" in repr(bot)
    await bot.delete_webhook(drop_pending_updates=True)
    assert seen[-1][:2] == ("POST", "/webhooks")
    assert await bot.update_application_role_connection_metadata(7, []) == []
    with pytest.raises(ValueError):
        await bot.update_application_role_connection_metadata(7, [None] * 6)
    await bot.list_guild_roles(999)
    await bot.get_current_user_guild_member(999)
    assert (await bot.create_group_dm([], {})).id == 42
    await bot.get_current_user_connections()
    await bot.get_current_user_application_role_connection(7)
    await bot.update_current_user_application_role_connection(7, platform_name="Orbit")
    assert seen[-1][0] == "PUT" and seen[-1][1].endswith("/role-connection")
    http = HTTPClient(HTTPConfig(token="test", base_url=bot.config.base_url))
    try:
        assert bot.config.base_url in repr(http)
        assert await http._create_session() is await http._create_session()
        assert http._get_route_lock("/me") is http._get_route_lock("/me")
        await http._wait_for_global_rate_limit()
        for method in ("get", "post", "put", "patch", "delete"):
            assert (await getattr(http, method)("/test"))["method"] == method.upper()
        await http.upload_file(
            "/upload", b"abc", "a.txt", extra="x", payload_json={"content": "test"}
        )
        assert seen[-1][3]["file"] == b"abc"
        assert await http.get("/empty") == {}
        with pytest.raises(Exception, match="unavailable"):
            await http.get("/failure")
        assert "secret" not in str(http._sanitize_headers({"Authorization": "secret"}))
        assert http._sanitize_payload({"ok": 1}) == {"ok": 1}
        assert isinstance(http._extract_rate_limit_fields({}), dict)
    finally:
        await http.close()


@pytest.mark.asyncio
async def test_install_and_failed_start(monkeypatch, tmp_path):
    from vaidcord import MockCord
    from vaidcord.mock import mockcord

    monkeypatch.setattr(mockcord.shutil, "which", lambda _: None)
    with pytest.raises(RuntimeError, match="Cargo"):
        await MockCord.install(tmp_path)
    monkeypatch.setattr(mockcord.shutil, "which", lambda _: "cargo")
    proc = AsyncMock()
    proc.wait.side_effect = [1, 0, 0]
    spawn = AsyncMock(return_value=proc)
    monkeypatch.setattr(mockcord.asyncio, "create_subprocess_exec", spawn)
    with pytest.raises(RuntimeError, match="installation"):
        await MockCord.install(tmp_path)
    await MockCord.install(tmp_path)
    spawn.assert_awaited_with("cargo", "install", "--locked", "--path", str(tmp_path))
    proc.stdout.readline.return_value = b"address in use"
    proc.returncode = 1
    mock = MockCord()
    with pytest.raises(RuntimeError, match="port"):
        async with mock:
            pytest.fail("unexpected startup")
    assert mock._process is None


@pytest.mark.asyncio
async def test_oauth_is_per_request(recorder):
    bot, seen = recorder
    await bot.get_current_user_guild_member(5, access_token="user")
    await bot.get_current_user_connections(access_token="user")
    await bot.get_current_user_application_role_connection(7, access_token="user")
    await bot.update_current_user_application_role_connection(
        7, access_token="user", metadata={"wins": "2"}
    )
    await bot.delete_current_user_application_role_connection(7, access_token="user")
    assert all(row[2]["Authorization"] == "Bearer user" for row in seen)
    await bot.api_client.get_current_user()
    assert seen[-1][2]["Authorization"] == "Bot test"
    with pytest.raises(ValueError):
        await bot.get_current_user_connections(access_token="bad token")


@pytest.mark.asyncio
async def test_file_upload_retries(recorder):
    from io import BytesIO

    from vaidcord.types import AttachmentFile

    bot, seen = recorder
    api = bot.api_client
    await api.upload_application_attachment(1, AttachmentFile("a.bin", BytesIO(b"ABC")))
    await api.create_guild_sticker(
        1,
        name="Star",
        description="Blue",
        tags="star",
        file=AttachmentFile("s.png", BytesIO(b"XYZ")),
    )
    assert [row[3]["file"] for row in seen] == [b"ABC", b"ABC", b"XYZ", b"XYZ"]


def test_oauth_secrets_stay_out_of_logs():
    from vaidcord.http import sanitize_payload

    keys = ["external_auth_token", "client_secret", "access_token", "refresh_token"]
    assert sanitize_payload([dict.fromkeys(keys, "private")]) == [
        dict.fromkeys(keys, "<redacted>")
    ]
