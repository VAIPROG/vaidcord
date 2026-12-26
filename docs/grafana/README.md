# Discord REST traffic in Grafana

[Download the dashboard JSON](https://raw.githubusercontent.com/VAIPROG/vaidcord/main/docs/grafana/vaidcord.json) and import it in Grafana under **Dashboards → New → Import**. Select your Prometheus data source.

![Example with simulated REST traffic](https://raw.githubusercontent.com/VAIPROG/vaidcord/main/docs/assets/grafana.png)

This illustration uses simulated data. Grafana renders the panels in your theme. The dashboard combines all VaidCord instances in the selected data source. Use a dedicated source or add a job selector to isolate one deployment.

## Connect your client

Enable metrics once before the first request. Return a fresh snapshot from your application's private metrics endpoint on each scrape. The SDK starts no listener. If you have several clients, expose each separately or share a collector where supported. Avoid duplicate series in one response.

**Python** with an existing aiohttp web application and bot

```python
from aiohttp import web

metrics = bot.api_client.enable_metrics()

async def scrape(request: web.Request) -> web.Response:
    return web.Response(text=metrics.prometheus(), headers={
        "Content-Type": "text/plain; version=0.0.4; charset=utf-8",
    })

app.router.add_get("/metrics", scrape)
```

**Rust** with a REST client

```rust
use std::sync::Arc;
use vaidcord::RestMetrics;

let metrics = Arc::new(RestMetrics::default());
let client = client.with_metrics(metrics.clone());
// Inside the scrape handler
let body = metrics.prometheus();
```

**Go** with an existing ServeMux

```go
metrics := &vc.RestMetrics{}
client = client.WithMetrics(metrics)
mux.HandleFunc("/metrics", func(w http.ResponseWriter, r *http.Request) {
    w.Header().Set("Content-Type", "text/plain; version=0.0.4")
    io.WriteString(w, metrics.Prometheus())
})
```

**TypeScript** with Bun

```ts
import { RestMetrics } from "vaidcord";

const metrics = new RestMetrics();
client.withMetrics(metrics);
const scrape = () => new Response(metrics.prometheus(), {
  headers: { "Content-Type": "text/plain; version=0.0.4" },
});
```

Register `scrape` at GET /metrics. Keep the endpoint on an internal network. For Prometheus running on the same host as an app on port 9108, add this job to your scrape configuration.

```yaml
scrape_configs:
  - job_name: vaidcord
    scrape_interval: 15s
    static_configs:
      - targets: ["127.0.0.1:9108"]
```

Check **Targets** in Prometheus, send a few requests and wait for several scrapes. A flat counter produces zero rate. A new status series needs at least two samples for a rate. Counts from `increase` are estimates over the selected interval and can miss the first occurrence of a new code.

## Read the panels

A 429 followed by a successful 200 adds one request, two attempts and one retry. The timer includes queueing in the client rate limiter and retry delays. A 429 alone does not prove a retry happened. Retry policies differ by method and SDK.

| Metric | Meaning |
|---|---|
| `vaidcord_rest_attempts_total{sdk,status}` | Observed HTTP responses, including failures. `network` means the transport failed before returning a status. |
| `vaidcord_rest_retries_total{sdk}` | Additional attempts in a request. |
| `vaidcord_rest_duration_seconds{sdk}` | Histogram of logical REST calls, including unsuccessful calls. The dashboard estimates p10, p25, p50, p75, p90, p95 and p99 in milliseconds. The highest finite bucket is 120 seconds. |

The SDK exports no paths, tokens, guild IDs or request IDs as labels. Gateway events and voice packets are outside these REST metrics. Use [request IDs in logs](../logging.md) to investigate individual requests.
