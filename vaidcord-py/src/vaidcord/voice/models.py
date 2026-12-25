from __future__ import annotations

from dataclasses import dataclass, field
from enum import IntFlag, StrEnum
from typing import Any


class VoiceEncryptionMode(StrEnum):
    AEAD_AES256_GCM_RTPSIZE = "aead_aes256_gcm_rtpsize"
    AEAD_XCHACHA20_POLY1305_RTPSIZE = "aead_xchacha20_poly1305_rtpsize"
    XSALSA20_POLY1305_LITE_RTPSIZE = "xsalsa20_poly1305_lite_rtpsize"


class VoiceSpeakingFlag(IntFlag):
    MICROPHONE = 1 << 0
    SOUNDSHARE = 1 << 1
    PRIORITY = 1 << 2


@dataclass(frozen=True, slots=True)
class VoiceGatewayConfig:
    version: int = 8
    max_dave_protocol_version: int = 0
    dave_backend: Any | None = field(default=None, repr=False, compare=False)
    dave_fail_fast: bool = True
    preferred_modes: tuple[VoiceEncryptionMode, ...] = (
        VoiceEncryptionMode.AEAD_AES256_GCM_RTPSIZE,
        VoiceEncryptionMode.AEAD_XCHACHA20_POLY1305_RTPSIZE,
    )


@dataclass(frozen=True, slots=True)
class VoiceState:
    guild_id: int
    channel_id: int | None
    user_id: int | None = None
    session_id: str | None = field(default=None, repr=False)
    raw_data: dict[str, Any] = field(default_factory=dict, repr=False, compare=False)

    mute: bool = False
    deaf: bool = False
    self_mute: bool = False
    self_deaf: bool = False
    self_stream: bool = False
    self_video: bool = False
    suppress: bool = False

    @classmethod
    def from_gateway(
        cls, data: dict[str, Any], *, raw_data: dict[str, Any] | None = None,
    ) -> VoiceState:
        """Decode a guild voice state. Only explicit null denotes a disconnect."""
        if "channel_id" not in data:
            raise ValueError("Missing channel_id")
        channel = data["channel_id"]
        if channel is not None and (
            not isinstance(channel, str) or not channel.isascii() or not channel.isdecimal()
            or channel.startswith("0") or len(channel) > 20 or int(channel) >= 1 << 64
        ):
            raise ValueError("Expected a channel ID string or null")
        flags = {}
        for key in ("mute", "deaf", "self_mute", "self_deaf", "self_stream", "self_video", "suppress"):
            if key in data and not isinstance(data[key], bool):
                raise ValueError(f"Invalid {key}")
            flags[key] = data.get(key, False)
        return cls(
            guild_id=int(data["guild_id"]),
            channel_id=None if channel is None else int(channel),
            user_id=int(data["user_id"]) if data.get("user_id") else None,
            session_id=data.get("session_id"),
            raw_data=dict(data) if raw_data is None else raw_data,
            **flags,
        )

    @property
    def left(self) -> bool:
        return self.channel_id is None

    @property
    def is_muted(self) -> bool:
        return self.mute or self.self_mute

    @property
    def is_deafened(self) -> bool:
        return self.deaf or self.self_deaf


@dataclass(frozen=True, slots=True)
class VoiceServerUpdate:
    guild_id: int
    token: str = field(repr=False)
    endpoint: str
    raw_data: dict[str, Any] = field(default_factory=dict, repr=False, compare=False)

    @property
    def websocket_url(self) -> str:
        endpoint = self.endpoint.removeprefix("wss://").removeprefix("https://")
        return f"wss://{endpoint}"


@dataclass(frozen=True, slots=True)
class VoiceReady:
    ssrc: int
    ip: str
    port: int
    modes: tuple[str, ...]
    raw_data: dict[str, Any] = field(default_factory=dict, repr=False, compare=False)

    def select_mode(self, config: VoiceGatewayConfig) -> str:
        available = set(self.modes)
        for mode in config.preferred_modes:
            if mode.value in available:
                return mode.value
        if self.modes:
            return self.modes[0]
        raise RuntimeError("Voice gateway did not provide encryption modes")


@dataclass(frozen=True, slots=True)
class VoiceSessionDescription:
    mode: str
    secret_key: bytes
    dave_protocol_version: int | None = None
    raw_data: dict[str, Any] = field(default_factory=dict, repr=False, compare=False)
