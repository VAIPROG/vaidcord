"""Smoke-test and package a native MockCord build for the current runner."""
import hashlib
import json
import os
import platform
import re
import subprocess
import sys
import zipfile
from pathlib import Path
from urllib.request import ProxyHandler, build_opener


def main():
    version = sys.argv[1]
    if not re.fullmatch(r"v[0-9]+\.[0-9]+\.[0-9]+(?:-[A-Za-z0-9.-]+)?", version):
        raise ValueError("Expected a release version such as v1.0.0-rc.1")
    system = platform.system().lower()
    arch = {"amd64": "x86_64", "arm64": "aarch64"}.get(platform.machine().lower(), platform.machine().lower())
    binary = Path("mockcord/target/release") / ("mockcord.exe" if os.name == "nt" else "mockcord")
    proc = subprocess.Popen([binary], stdout=subprocess.PIPE)
    try:
        if proc.stdout.readline().strip() != b"MockCord http://127.0.0.1:18081":
            raise RuntimeError("MockCord did not bind its test port")
        with build_opener(ProxyHandler({})).open("http://127.0.0.1:18081/health", timeout=5) as response:
            if json.load(response) != {"mockcord": 1}:
                raise RuntimeError("Unexpected MockCord health response")
    finally:
        proc.kill()
        proc.wait()
    archive = Path(f"mockcord-{version}-{system}-{arch}.zip")
    with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as bundle:
        bundle.write(binary, binary.name)
        bundle.write("mockcord/README.md", "README.md")
        bundle.write("LICENSE")
    checksum = hashlib.sha256(archive.read_bytes()).hexdigest()
    archive.with_suffix(".zip.sha256").write_text(f"{checksum}  {archive.name}\n", encoding="ascii")


if __name__ == "__main__":
    main()
