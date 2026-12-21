import pytest

from vaidcord.api_client import APIClient


@pytest.mark.parametrize("proxy", ["ss://secret", "socks6://localhost:123", "bad", "http://x:bad"])
def test_invalid_proxy(proxy):
    with pytest.raises(ValueError, match="unsupported REST proxy"):
        APIClient("local", proxy=proxy)
