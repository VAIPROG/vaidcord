scores = {}


def respond(user, text):
    scores[user] = 0 if text == "reset" else scores.get(user, 0) + 1
    return f"Score: {scores[user]}"
