from __future__ import annotations

import re
import shlex
from dataclasses import dataclass, field

from vaidcord.types import Event

from .base import BaseFilter, FilterCallable, run_filter
from .magic import _resolve_path


@dataclass(frozen=True)
class CustomFilter(BaseFilter):
    callback: FilterCallable
    async def __call__(self, event: Event) -> bool:
        return await run_filter(self.callback, event)


@dataclass(frozen=True, slots=True)
class CommandObject:
    """A matched text command. The original spelling and raw arguments are preserved."""

    prefix: str
    command: str
    args: str | None
    mention: str | None = None

    @property
    def argv(self) -> list[str]:
        """Split quoted arguments on demand. Unbalanced quotes raise ValueError."""
        return shlex.split(self.args or "")


@dataclass(frozen=True)
class CommandFilter(BaseFilter):
    commands: tuple[str, ...]
    prefixes: tuple[str, ...] = ('/', '!', '.')
    ignore_case: bool = True
    path: str = 'message.content'

    _names: frozenset[str] = field(init=False, repr=False)
    _prefixes: tuple[str, ...] = field(init=False, repr=False)

    def __post_init__(self) -> None:
        names = frozenset(c.casefold() if self.ignore_case else c for c in self.commands)
        object.__setattr__(self, "_names", names)
        object.__setattr__(self, "_prefixes", tuple(sorted(self.prefixes, key=len, reverse=True)))

    def parse(self, event: Event) -> CommandObject | None:
        text = _resolve_path(event, self.path, "")
        if not isinstance(text, str):
            return None
        parts = text.split(maxsplit=1)
        if not parts:
            return None
        token = parts[0]
        for prefix in self._prefixes:
            if token.startswith(prefix):
                name, _, mention = token[len(prefix):].partition("@")
                if (name.casefold() if self.ignore_case else name) in self._names:
                    args = parts[1] if len(parts) == 2 else None
                    return CommandObject(prefix, name, args, mention or None)
        return None

    async def __call__(self, event: Event) -> bool:
        return self.parse(event) is not None


class CommandStartFilter(CommandFilter):
    def __init__(self) -> None: super().__init__(("start",))
class CommandHelpFilter(CommandFilter):
    def __init__(self) -> None: super().__init__(("help",))
class CommandSettingsFilter(CommandFilter):
    def __init__(self) -> None: super().__init__(("settings",))


@dataclass(frozen=True)
class RegexFilter(BaseFilter):
    pattern: str
    flags: int = 0
    path: str = 'message.content'
    async def __call__(self, event: Event) -> bool:
        text = _resolve_path(event, self.path, '')
        return isinstance(text, str) and re.search(self.pattern, text, self.flags) is not None


@dataclass(frozen=True)
class UserFilter(BaseFilter):
    user_ids: set[int] | None = None
    usernames: set[str] | None = None
    allow_bots: bool | None = None
    async def __call__(self, event: Event) -> bool:
        user = event.user or (event.message.author if event.message else None)
        if user is None:
            return False
        if self.user_ids is not None and user.id not in self.user_ids:
            return False
        if self.usernames is not None and user.username not in self.usernames:
            return False
        if self.allow_bots is not None and user.bot != self.allow_bots:
            return False
        return True
