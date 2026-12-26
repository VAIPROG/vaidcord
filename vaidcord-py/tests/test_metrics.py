from vaidcord.api_client import APIClient


def test_metrics() -> None:
    client = APIClient("secret")
    metrics = client.enable_metrics()
    assert client.enable_metrics() is metrics
    metrics.attempt(0, False)
    metrics.attempt(200, True)
    metrics.observe(0.25)
    result = metrics.prometheus()
    assert "secret" not in result
    for field in ('status="network"', 'status="200"', 'le="0.25"', 'le="+Inf"'):
        assert field + "} 1" in result
    assert 'retries_total{sdk="python"} 1' in result
    assert '_count{sdk="python"} 1' in result
