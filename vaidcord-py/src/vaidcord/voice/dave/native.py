"""Voice v8 framing for the optional davey MLS implementation."""

from __future__ import annotations

import asyncio
from collections.abc import Callable, Mapping
from typing import Any

import davey

from .controller import DaveProtocolController
from .errors import DaveCryptoError, DavePayloadError, DaveUnencryptedFrameError
from .models import DaveOutboundPayload
from .opcodes import DaveOpcode


class NativeDaveController(DaveProtocolController):
    def __init__(
        self,
        user_id: int,
        channel_id: int,
        lookup: Callable[[int], int | None],
        send: Callable[[DaveOutboundPayload], None],
    ) -> None:
        super().__init__(send_payload=send)
        self.user_id = user_id
        self.channel_id = channel_id
        self.lookup = lookup
        self.session: davey.DaveSession | None = None
        self.keys = asyncio.Event()
        self.pending: dict[int, int] = {}

    @property
    def max_protocol_version(self) -> int:
        return davey.DAVE_PROTOCOL_VERSION

    def _binary(self, op: int, body: bytes) -> None:
        # Only inbound binary frames have a two-byte sequence prefix.
        self._send(DaveOutboundPayload(op, bytes([op]) + body, binary=True))

    def _begin(self, version: int) -> None:
        self.keys.clear()
        self.pending.clear()
        self.state.enabled = True
        self.state.protocol_version = version
        if self.session is None:
            self.session = davey.DaveSession(version, self.user_id, self.channel_id)
        else:
            self.session.reinit(version, self.user_id, self.channel_id)
        self._binary(26, self.session.get_serialized_key_package())

    def handle_session_description(self, data: Mapping[str, Any]) -> None:
        super().handle_session_description(data)
        self.session = None
        self.pending.clear()
        self.keys.clear()
        if self.state.protocol_version:
            self._begin(self.state.protocol_version)

    def _activate(self, version: int) -> None:
        self.state.enabled = version > 0
        self.state.protocol_version = version
        if not version or (self.session and self.session.can_encrypt):
            self.keys.set()
        else:
            self.keys.clear()

    def _prepare(self, transition: int, version: int) -> None:
        if self.session is None:
            raise DavePayloadError("Missing DAVE session")
        self.session.prepare_transition(transition, version)
        if transition:
            self.pending[transition] = version
            self._send(DaveOutboundPayload(23, {"transition_id": transition}))
        else:
            self._activate(version)

    def handle_gateway_payload(self, op: int, data: Mapping[str, Any] | None) -> bool:
        payload = data or {}
        if op == 24 and int(payload["epoch"]) == 1:
            self._begin(int(payload["protocol_version"]))
            return True
        session = self.session
        if session is None:
            return super().handle_gateway_payload(op, data)
        self.state.seen = True
        self.state.last_opcode = DaveOpcode(op)
        body = payload.get("binary", b"")
        if op == 21:
            self._prepare(
                int(payload["transition_id"]), int(payload["protocol_version"])
            )
        elif op == 22:
            tid = int(payload["transition_id"])
            if session.execute_transition(tid):
                self._activate(self.pending.pop(tid))
        elif op == 25:
            session.set_external_sender(body)
        elif op == 27:
            if not body or body[0] not in (0, 1):
                raise DavePayloadError("Invalid MLS proposals operation")
            operation = (
                davey.ProposalsOperationType.append
                if body[0] == 0
                else davey.ProposalsOperationType.revoke
            )
            result = session.process_proposals(operation, body[1:])
            if result is not None:
                self._binary(28, result.commit + (result.welcome or b""))
        elif op in (29, 30):
            if len(body) < 3:
                raise DavePayloadError("Missing MLS transition ID or body")
            tid = int.from_bytes(body[:2], "big")
            version = session.protocol_version
            try:
                if op == 29:
                    session.process_commit(body[2:])
                else:
                    session.process_welcome(body[2:])
            except Exception:
                self._send(DaveOutboundPayload(31, {"transition_id": tid}))
                self._begin(version)
            else:
                self._prepare(tid, version)
        return True

    async def wait_for_keys(self) -> None:
        if self.state.enabled and not self.keys.is_set():
            await asyncio.wait_for(self.keys.wait(), timeout=10)

    def encrypt_frame(self, *, ssrc: int, frame: bytes) -> bytes:
        if not self.state.enabled:
            return frame
        if self.session is None or not self.session.can_encrypt:
            raise DavePayloadError("DAVE keys are not ready")
        return self.session.encrypt_opus(frame)

    def decrypt_frame(self, *, ssrc: int, frame: bytes) -> bytes:
        if not self.state.enabled or frame == b"\xf8\xff\xfe":
            return frame
        user_id = self.lookup(ssrc)
        if user_id is None or self.session is None:
            raise DavePayloadError("Unknown DAVE speaker")
        try:
            return self.session.decrypt(user_id, davey.MediaType.audio, frame)
        except ValueError as exc:
            # davey 0.2 exposes these distinct failures as the same Python exception.
            if "UnencryptedWhenPassthroughDisabled" in str(exc):
                raise DaveUnencryptedFrameError("Unprotected DAVE audio frame") from exc
            raise DaveCryptoError("DAVE audio decryption failed") from exc
