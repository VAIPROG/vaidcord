from collections import deque

queues = {}


def respond(user, text):
    queue = queues.setdefault(user, deque())
    if text.startswith("add ") and text[4:].strip():
        queue.append(text[4:])
    elif text == "done" and queue:
        queue.popleft()
    return "Next: " + queue[0] if queue else "All done!"
