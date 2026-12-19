from rapidfuzz import process


def respond(user, text):
    match = process.extractOne(text, ["join", "leave", "count"], score_cutoff=55)
    return "Try !" + match[0] if match else "Try !join, !leave or !count"
