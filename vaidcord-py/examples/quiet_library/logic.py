loans = {}


def respond(user, text):
    action, _, title = text.partition(" ")
    if action == "borrow" and title:
        if title in loans:
            return "Already checked out"
        loans[title] = user
        return "Enjoy " + title
    if action == "return" and loans.get(title) == user:
        del loans[title]
        return "Returned"
    return "Try !book borrow Dune"
