from collections import Counter

votes = {}


def respond(user, text):
    if text in ("mushroom", "olive"):
        votes[user] = text
    totals = Counter(votes.values())
    return f"Mushroom {totals['mushroom']} • Olive {totals['olive']}"
