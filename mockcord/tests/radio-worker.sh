#!/bin/sh
# Stand-in for the worker process. Fail if offline playback inherits credentials.
set -eu
test -z "$DISCORD_BOT_TOKEN$VAIDCORD_VOICE_TARGETS"
case "${1:-}" in
 --listen) test "$VAIDCORD_LISTEN_USER_ID" = 42; printf 'abcd';;
 --pcm) cat;;
 "") printf 'offline\n';;
 *) exit 2;;
esac
