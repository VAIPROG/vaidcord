"""Run one deterministic Snowflake mutation per SDK in an isolated copy."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
CONFIG = {
    "go": ("formatter.go", "id>>22", "go test -run ^FuzzSnowflake$ .", "FAIL: FuzzSnowflake"),
    "py": ("src/vaidcord/formatting/__init__.py", "snowflake >> 22",
           "python -m pytest -q tests/test_quality.py::test_snowflake", "AssertionError"),
    "ts": ("index.ts", "value >> 22n", "bun test quality.test.ts -t snowflakes", "Property failed"),
}


def main(sdk):
    path, pattern, command, failure = CONFIG[sdk]
    original = ROOT / f"vaidcord-{sdk}"
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory) / original.name
        shutil.copytree(original, root, ignore=shutil.ignore_patterns(
            ".*", "__pycache__", "node_modules", "coverage", "*.tgz"))
        env = dict(os.environ)
        if sdk == "ts":
            (root / "node_modules").symlink_to(original / "node_modules")
        if sdk == "py":
            env["PYTHONPATH"] = str(root / "src")
            command = command.replace("python ", str(original / ".venv/bin/python") + " ")
        fixture = Path("vaidcord-rust/tests/fixtures/rest-redirects.json")
        (root.parent / fixture.parent).mkdir(parents=True)
        shutil.copyfile(ROOT / fixture, root.parent / fixture)
        args = command.split()
        subprocess.run(args, cwd=root, env=env, check=True, timeout=180)
        source = root / path
        text = source.read_text()
        if text.count(pattern) != 1:
            raise RuntimeError(f"Update mutation target in {path}")
        source.write_text(text.replace(pattern, pattern.replace("22", "21")))
        result = subprocess.run(args, cwd=root, env=env, stdout=subprocess.PIPE,
                                stderr=subprocess.STDOUT, text=True, timeout=180)
        if result.returncode != 1 or failure not in result.stdout:
            raise RuntimeError("Expected the timestamp assertion to fail\n" + result.stdout)
        print(f"{sdk}: caught the 21-bit timestamp shift")


if __name__ == "__main__":
    main(sys.argv[1])
