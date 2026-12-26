"""Check the coordinated release without contacting registries."""

import json
import re
import tomllib
from pathlib import Path

root = Path(__file__).resolve().parents[2]


def read(path):
    return tomllib.loads((root / path).read_text())


version = json.loads((root / "vaidcord-ts/package.json").read_text())["version"]
python_version = re.sub(r"-rc\.([0-9]+)$", r"rc\1", version)
for directory, manifest, table, lock in [
    ("vaidcord-py", "pyproject.toml", "project", "uv.lock"),
    ("vaidcord-rust", "Cargo.toml", "package", "Cargo.lock"),
    ("tools/transport", "Cargo.toml", "package", "Cargo.lock"),
]:
    package = read(f"{directory}/{manifest}")[table]
    locked = [item["version"] for item in read(f"{directory}/{lock}")["package"]
              if item["name"] == package["name"]]
    target = python_version if directory == "vaidcord-py" else version
    if package["version"] != target or locked != [target]:
        raise SystemExit(f"{directory} manifest and lock must match {version}")

for path, pattern, target in [
    ("vaidcord-go/vaidcord.go", r'^\s*Version\s*=\s*"([^"]+)"', version),
    ("vaidcord-py/src/vaidcord/metadata.py", r'^\s*return "([^"]+)"', python_version),
]:
    match = re.search(pattern, (root / path).read_text(), re.MULTILINE)
    if not match or match[1] != target:
        raise SystemExit(f"{path} runtime version must match {target}")

expected = {
    "publish-pypi.yml": f"py-v{python_version}",
    "release-rust.yml": f"rust-v{version}",
    "release-go.yml": f"vaidcord-go/v{version}",
    "publish-npm.yml": f"ts-v{version}",
}
for line in (root / ".release-cut").read_text().splitlines():
    if not line.strip() or line.startswith("#"):
        continue
    workflow, tag = line.split()
    if expected.pop(workflow, None) != tag:
        raise SystemExit(f"Unexpected release entry for {version}: {line}")
if expected:
    raise SystemExit(f"Missing workflows: {sorted(expected)}")
print(f"Release manifest matches VaidCord {version}")
