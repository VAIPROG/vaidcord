#!/usr/bin/env bash
# Run in vaidcord-rust. All fixtures use loopback and synthetic credentials.
set -euo pipefail
export VAIDCORD_COVER_SDK=rust
unset DISCORD_BOT_TOKEN VAIDCORD_VOICE_TARGETS
export MOCKCORD_MANAGED_BIN="$PWD/../mockcord/target/debug/mockcord"
python3 ../mockcord/tests/denied.py rust
cargo llvm-cov --locked --all-features --no-report
unset MOCKCORD_MANAGED_BIN
for suite in extended webhooks socks network; do
  ../vaidcord-py/.venv/bin/python "../mockcord/tests/$suite.py"
done
run=(cargo llvm-cov run --locked --all-features --no-report)
"${run[@]}" --example simulate_voice_call
"${run[@]}" --bin vaidcord-radio
"${run[@]}" --bin vaidcord-radio -- --listen | wc -c | grep -w 153600
../mockcord/target/debug/mockcord &
pid=$!
trap 'kill "$pid"' EXIT
curl -fsS --retry 5 --retry-connrefused http://127.0.0.1:18081/health
MOCKCORD_TEST=1 cargo llvm-cov --locked --all-features --no-report --test scenario --test identity --test mock_gateway
for demo in combine_command_filters trace_middleware preview_embed preview_rest_request build_message_card replay_gateway_events route_emoji_votes route_start_command status_board mod_desk bot_club edit_and_delete_message inspect_stage page_reaction_voters host_a_party; do
  "${run[@]}" --example "$demo"
done
cargo llvm-cov report --lcov --output-path lcov.info
cargo llvm-cov report --summary-only --fail-under-lines 85
