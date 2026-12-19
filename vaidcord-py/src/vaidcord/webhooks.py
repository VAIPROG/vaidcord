"""Webhook handles retain credentials privately and bind an optional thread."""

from __future__ import annotations

from dataclasses import dataclass, field, replace
from typing import TYPE_CHECKING, Any
from urllib.parse import quote

if TYPE_CHECKING:
    from .api_client import APIClient


def segment(value: str) -> str:
    if not value or value in (".", ".."):
        raise ValueError("Expected a non-empty webhook token")
    return quote(value, safe="")


def snowflake(value: int | str) -> str:
    text = str(value)
    if not text.isascii() or not text.isdecimal() or text.startswith("0") or int(text) >= 2**64:
        raise ValueError("Expected a positive Discord ID")
    return text


def message(payload: str | dict[str, Any]) -> dict[str, Any]:
    if isinstance(payload, str):
        return {"content": payload, "allowed_mentions": {"parse": []}}
    return payload


@dataclass(frozen=True, slots=True)
class WebhookClient:
    api: APIClient = field(repr=False)
    webhook_id: int
    token: str = field(repr=False)
    thread_id: int | None = None

    def __post_init__(self) -> None:
        snowflake(self.webhook_id)
        segment(self.token)
        if self.thread_id is not None:
            snowflake(self.thread_id)

    def thread(self, thread_id: int) -> WebhookClient:
        return replace(self, thread_id=thread_id)

    def _query(self, **params: Any) -> dict[str, Any]:
        if self.thread_id is not None:
            params["thread_id"] = self.thread_id
        return {k: v for k, v in params.items() if v is not None}

    async def fetch(self):
        return await self.api.fetch_webhook(self.webhook_id, self.token)

    async def modify(self, **fields: Any):
        return await self.api.modify_webhook(self.webhook_id, fields, self.token)

    async def delete(self):
        return await self.api.delete_webhook_resource(self.webhook_id, self.token)

    async def send(self, payload: str | dict[str, Any], *, wait: bool = True, files=None, with_components=None):
        return await self.api.execute_webhook(
            self.webhook_id, self.token, message(payload), files=files,
            **self._query(wait=wait, with_components=with_components),
        )

    async def github(self, event: str, payload: dict[str, Any], *, wait: bool = True):
        return await self.api.execute_github_webhook(
            self.webhook_id, self.token, event, payload, **self._query(wait=wait),
        )

    async def slack(self, payload: dict[str, Any], *, wait: bool = True):
        return await self.api.execute_slack_webhook(self.webhook_id, self.token, payload, **self._query(wait=wait))

    def _path(self, message_id: int | str) -> str:
        mid = "@original" if message_id == "@original" else snowflake(message_id)
        return f"/webhooks/{self.webhook_id}/{segment(self.token)}/messages/{mid}"

    async def get_message(self, message_id: int | str):
        return await self.api.get(self._path(message_id), params=self._query() or None)

    async def edit(self, message_id: int | str, payload: str | dict[str, Any], *, files=None, with_components=None):
        body = message(payload)
        kwargs = {"data": self.api._build_attachment_form(body, files)} if files else {"json": body}
        return await self.api.patch(
            self._path(message_id), params=self._query(with_components=with_components) or None, **kwargs,
        )

    async def delete_message(self, message_id: int | str):
        return await self.api.delete(self._path(message_id), params=self._query() or None)

    async def original(self):
        return await self.get_message("@original")

    async def edit_original(self, payload: str | dict[str, Any], **options: Any):
        return await self.edit("@original", payload, **options)

    async def delete_original(self):
        return await self.delete_message("@original")
