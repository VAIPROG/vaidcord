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

# Exercise stdout backpressure with a fast producer and compare every byte.
(
  tmp=$(mktemp -d)
  trap 'rm -rf -- "$tmp"' EXIT
  head -c 153600 /dev/urandom > "$tmp/source"
  printf '%s\n' '#!/bin/sh' 'cat "$PCM_SOURCE"' > "$tmp/vaidcord-radio"
  chmod +x "$tmp/vaidcord-radio"
  PATH="$tmp:$PATH" PCM_SOURCE="$tmp/source" bun vaidcord-ts/examples/radio.ts --listen | cmp "$tmp/source" -
)
