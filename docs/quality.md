# Check an SDK change

Run checks from a checkout of the monorepo. These tests use synthetic
packets, private loopback servers and placeholder credentials. Leave
Discord tokens unset.

| SDK | Fast checks | Longer checks |
| --- | --- | --- |
| Rust | proptest on timestamps and RTP, Loom on heartbeat ACKs | Miri, cargo-fuzz, cargo-mutants, cargo-llvm-cov, Criterion |
| Python | pytest, Hypothesis on timestamps and RTP | asyncio debug mode, debug allocator, pytest-cov, timeit |
| Go | unit tests and fuzz seeds | race detector, native fuzzing, coverage and Go benchmarks |
| Bun | fast-check, concurrent IDENTIFY starts | larger generated runs, Bun coverage and timing samples |

[SDK quality](../.github/workflows/quality.yml) runs on pull requests,
manual dispatch and twice a week on the default branch. The main
[CI workflow](../.github/workflows/ci.yml) runs the integration suite
with MockCord. Python
enforces a coverage floor of 92.5%. Go combines unit and integration profiles
for the SDK package with the voice tag enabled. Bun counts covered lines across
the LCOV report. Both require 85%. Rust combines all-feature tests with
loopback fixtures and examples using cargo-llvm-cov and requires 85% line coverage.

## Try the same behavior in all four SDKs

Discord stores Unix time relative to 2015 in the upper 42 bits.
The ID 4194304 must return 1420070400001 milliseconds. Avoid passing
large IDs through JavaScript numbers.

| Language | Expression |
| --- | --- |
| Python | `Formatter.snowflake_time_ms(4194304)` |
| Rust | `vaidcord::snowflake_time_ms(4194304)` |
| Go | `vaidcord.SnowflakeTimeMS(4194304)` |
| TypeScript | `snowflakeTimeMs("4194304")` |

```bash
(cd tools/quality && cargo test --locked --features properties,model)
(cd vaidcord-rust && cargo test --locked --test rest_safety)
(cd vaidcord-py && uv run --locked --extra dev --extra voice pytest -q tests/test_quality.py)
(cd vaidcord-go && go test -race -run 'TestRESTSafety|Fuzz' .)
(cd vaidcord-ts && bun install --frozen-lockfile && bun test quality.test.ts)
for sdk in go py ts; do python3 tools/quality/mutations.py "$sdk"; done
```

The mutation script first checks the original test, then changes a 22-bit
shift to 21 in a temporary copy. An unrelated build failure fails the job.
Rust uses cargo-mutants on the same function in a disposable CI checkout.
These tests measure one operation. They do not give a project-wide mutation
score. The benchmark job saves samples for this operation on manual and
scheduled runs. Compare the same runtime across revisions. Runner noise
and different input conversions make cross-language rankings misleading.

## What the checks guarantee

Default REST clients reject 301, 302, 303, 307 and 308. A custom Rust
reqwest client needs its own `redirect(reqwest::redirect::Policy::none())`.
The tests check debug rendering of the REST configuration or client.
Keep raw headers, request bodies and serialized configs out of logs.

The isolated Rust harness compiles the SDK formatter, RTP parser and
heartbeat flag directly. It substitutes a small error enum for RTP and
Loom atomics for the model. Miri runs the formatter and RTP unit tests.
Go race tests and runtime debug checks in Python and Bun exercise selected
schedules. They cannot prove that all interleavings are safe.

## Dependency review

Run `cargo deny --all-features check` in `vaidcord-rust` before publishing.
The Rust release workflow requires that check to pass. The PR workflow
checks the core independently and flags five pending DAVE advisories
in [the review list](../tools/quality/voice_advisories.py). Those are
unresolved upstream dependency findings. New IDs and different package
versions fail the PR check. Remove reviewed entries as fixes land.
A passing PR alone does not clear the voice package for release.

The other jobs run govulncheck with the voice tag, pip-audit against the
locked Python all extra and bun audit at high severity. Pinning the lockfiles
keeps results reproducible for a given advisory database. CI needs network
access to refresh those databases.
