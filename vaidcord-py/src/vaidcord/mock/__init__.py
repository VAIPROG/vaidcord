"""The local Discord test server is now MockCord (Rust)."""
from .mockcord import MockCord, MockCordClient, client_for_mode

__all__ = ["MockCord", "MockCordClient", "client_for_mode"]


def __getattr__(name: str):
    if name.startswith(("Mock", "create_mock_", "GatewayHub", "GatewaySession", "SnowflakeGenerator", "snowflake_time")):
        raise ImportError(
            f"{name} was retired in 1.0. Use 'from vaidcord.mock import MockCord' and "
            "'async with MockCord() as api'. Install the Rust server with "
            "'cargo install --locked --path mockcord' from the repository root."
        )
    raise AttributeError(name)
