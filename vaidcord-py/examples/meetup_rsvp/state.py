from collections import defaultdict


class GuestList:
    def __init__(self) -> None:
        self.channels: dict[int, set[int]] = defaultdict(set)

    def join(self, channel: int, user: int) -> bool:
        members = self.channels[channel]
        if user in members:
            return False
        members.add(user)
        return True

    def leave(self, channel: int, user: int) -> bool:
        members = self.channels.get(channel)
        if not members or user not in members:
            return False
        members.remove(user)
        if not members:
            del self.channels[channel]
        return True

    def count(self, channel: int) -> int:
        return len(self.channels.get(channel, ()))
