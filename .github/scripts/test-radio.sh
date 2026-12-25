#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
export PATH="$PWD/vaidcord-rust/target/debug:$PATH"
unset DISCORD_BOT_TOKEN VAIDCORD_VOICE_TARGETS
check() {
  test "$("$@" --listen | wc -c)" -eq 153600
  "$@" | grep -F '40 Opus frames verified'
  head -c 7680 /dev/zero | "$@" --pcm | grep -F '2 Opus frames verified'
  if printf 'x' | "$@" --pcm >/dev/null 2>&1; then
    echo 'Truncated stereo sample accepted' >&2
    exit 1
  fi
}
check vaidcord-radio
(cd vaidcord-go && check go run ./examples/radio)
(cd vaidcord-ts && check bun examples/radio.ts)
