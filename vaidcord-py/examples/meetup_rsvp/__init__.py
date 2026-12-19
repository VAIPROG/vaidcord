"""One independent RSVP list per channel, scoped to a dispatcher."""

from vaidcord import Dispatcher

from . import attendance, summary
from .state import GuestList


def build_app() -> Dispatcher:
    app = Dispatcher()
    app.add_filter(lambda event: not (event.message and event.message.author.bot))
    app.provide("guests", GuestList())
    app.include_modules(attendance.router, summary.router)
    return app
