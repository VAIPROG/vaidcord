"""Run against a disposable MockCord on loopback."""
import json
from urllib.error import HTTPError
from urllib.request import ProxyHandler, Request, build_opener

local = build_opener(ProxyHandler({}))


def call(method, path, body=None, status=200):
    req = Request("http://127.0.0.1:18081/api/v10/" + path, method=method,
                  data=json.dumps(body).encode() if body is not None else None,
                  headers={"Content-Type": "application/json"})
    try:
        response = local.open(req, timeout=4)
    except HTTPError as exc:
        response = exc
    with response:
        data = json.load(response)
        assert response.status == status, (path, response.status, data)
        return data


def check():
    guild = "guilds/999"
    templates = guild + "/templates"
    t = call("POST", templates, {"name": "Example"})
    single = templates + "/" + t["code"]
    public = "guilds/templates/" + t["code"]
    assert t in call("GET", templates)
    assert call("GET", public)["is_dirty"] is False
    channel = call("POST", guild + "/channels", {"name": "fixtures", "type": 0})
    path = "channels/" + channel["id"]
    assert call("GET", public)["is_dirty"]
    assert call("PATCH", single, {"description": "Sample"})["is_dirty"]
    synced = call("PUT", single)
    assert not synced["is_dirty"]
    assert channel in synced["serialized_source_guild"]["channels"]
    call("DELETE", single)
    call("GET", public, status=404)
    invites = path + "/invites"
    call("POST", invites, {"max_uses": 101}, 400)
    for delete in (True, False):
        link = call("POST", invites, {"max_uses": 1})
        url = "invites/" + link["code"]
        assert link == call("GET", url)
        assert link in call("GET", guild + "/invites")
        assert link in call("GET", invites)
        if delete:
            call("DELETE", url)
        else:
            call("DELETE", path)
        call("GET", url, status=404)
    m = call("POST", "mock/messages", {"channel_id": "123", "user_id": "2", "content": "Hi"})
    ref = {"message_id": m["id"]}
    body = {"channel_id": "124", "user_id": "2", "content": "Reply", "message_reference": ref}
    call("POST", "mock/messages", body, 404)
    body["channel_id"] = "123"
    assert call("POST", "mock/messages", body)["referenced_message"] == m
    for added in (True, False):
        assert call("POST", "mock/reaction", {
            **ref, "user_id": "2", "channel_id": "123", "emoji": "👍"
        })["added"] == added


if __name__ == "__main__":
    check()
