#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
export MOCKCORD_MANAGED_BIN="$PWD/mockcord/target/debug/mockcord"
(cd vaidcord-go && go test -race -count=1 -run '^TestManagedMockCord$')
(cd vaidcord-rust && cargo test --locked --test managed)
bun mockcord/tests/managed.ts
