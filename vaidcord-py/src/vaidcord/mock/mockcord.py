"""Opt-in control of the standalone Rust MockCord process."""

import asyncio
import shutil
from collections.abc import Awaitable, Callable
from pathlib import Path
from typing import Any

from vaidcord.api_client import APIClient


def client_for_mode(mode: str, token: str = "") -> APIClient:
    if mode == "MOCK":
        return APIClient("local", base_url="http://127.0.0.1:18081/api")
    if mode == "PROD" and token.strip():
        return APIClient(token)
    raise ValueError("Expected MOCK or PROD with a token")


class MockCord:
    def __init__(self, binary: str = "mockcord") -> None:
        self.binary = binary
        self._process: asyncio.subprocess.Process | None = None

    @staticmethod
    async def install(source: Path) -> None:
        """Install from an explicitly selected local checkout with Cargo."""
        cargo = shutil.which("cargo")
        if not cargo:
            raise RuntimeError("Cargo is required to install MockCord from source")
        proc = await asyncio.create_subprocess_exec(
            cargo, "install", "--locked", "--path", str(source)
        )
        if await proc.wait():
            raise RuntimeError("MockCord installation failed")

    async def __aenter__(self) -> APIClient:
        if self._process is not None:
            raise RuntimeError("MockCord is already running")
        proc = await asyncio.create_subprocess_exec(
            self.binary, stdout=asyncio.subprocess.PIPE
        )
        self._process = proc
        try:
            assert proc.stdout is not None
            line = await asyncio.wait_for(proc.stdout.readline(), timeout=10)
            if line.strip() != b"MockCord http://127.0.0.1:18081":
                raise RuntimeError("MockCord failed to start. Check port 18081")
            self.client = client_for_mode("MOCK")
            return self.client
        except BaseException:
            await self._stop()
            raise

    async def _stop(self) -> None:
        proc = self._process
        if proc is not None:
            if proc.returncode is None:
                try:
                    proc.terminate()
                except ProcessLookupError:
                    pass
            await proc.wait()
            self._process = None

    async def __aexit__(self, *exc: object) -> None:
        try:
            await self.client.close()
        finally:
            await self._stop()

    def dispatch(self, test: Callable[..., Awaitable[Any]]) -> Callable[..., Awaitable[Any]]:
        """Run an async scenario with a fresh local server as its first argument."""
        async def run(*args: Any, **kwargs: Any) -> Any:
            async with self as client:
                return await test(client, *args, **kwargs)

        return run
