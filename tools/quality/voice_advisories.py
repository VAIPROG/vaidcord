"""Keep known DAVE findings visible on PRs. Release checks have no exceptions."""
import json
from pathlib import Path
import subprocess

# Exact transitive versions only. A changed version must be reviewed again.
PENDING = {
    ("RUSTSEC-2026-0207", "libcrux-sha3", "0.0.8"),
    ("RUSTSEC-2026-0208", "libcrux-sha3", "0.0.8"),
    ("RUSTSEC-2026-0212", "libcrux-secrets", "0.0.5"),
    ("RUSTSEC-2026-0387", "crypto-bigint", "0.5.5"),
    ("RUSTSEC-2026-0620", "curve25519-dalek", "4.1.3"),
}


def main():
    result = subprocess.run(
        ["cargo", "deny", "--all-features", "--format", "json", "check", "advisories"],
        cwd=Path(__file__).resolve().parents[2] / "vaidcord-rust",
        stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=300,
    )
    if not result.returncode:
        print("All-feature dependency audit passed")
        return
    print(result.stdout)
    failures = []
    total = None
    for line in result.stdout.splitlines():
        row = json.loads(line)
        fields = row["fields"]
        if row["type"] == "summary":
            total = fields["advisories"]["errors"]
        if fields.get("severity") == "error":
            package, version, *_ = fields["labels"][0]["span"].split()
            failures.append((fields["advisory"]["id"], package, version))
    if result.returncode != 1 or not failures or total != len(failures) or set(failures) - PENDING:
        raise SystemExit("New advisory or incomplete all-feature dependency audit")
    for advisory, package, version in failures:
        print(f"::warning::{package} {version} blocks Rust release. "
              f"https://rustsec.org/advisories/{advisory}.html")


if __name__ == "__main__":
    main()
