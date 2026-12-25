class Desk:
    def __init__(self):
        self.next_id = 0
        self.open: dict[str, int] = {}

    def reply(self, user: int, text: str) -> str:
        command, _, arg = text.partition(" ")
        if command in ("!close", "!queue") and user != 77:
            return "Staff only"
        if command == "!queue":
            return f"Open: {len(self.open)}"
        if command == "!close":
            if self.open.pop(arg, None) is None:
                return "No such open case"
            return f"Closed #{arg}"
        if command != "!report" or arg not in ("spam", "abuse"):
            return "Use !report spam or !report abuse"
        for case, owner in self.open.items():
            if owner == user:
                return f"Already open #{case}"
        self.next_id += 1
        self.open[str(self.next_id)] = user
        return f"Opened #{self.next_id} ({arg})"
