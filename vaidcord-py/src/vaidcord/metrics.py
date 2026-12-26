"""Bounded REST counters for a single asyncio event loop."""

from bisect import bisect_left
from collections import Counter

_LIMITS = (0.001, 0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1, 2.5, 5, 10, 30, 60, 120)


class RestMetrics:
    def __init__(self) -> None:
        self._statuses: Counter[str] = Counter()
        self._bins = [0] * (len(_LIMITS) + 1)
        self._seconds = 0.0
        self._retries = 0

    def attempt(self, status: int, retry: bool) -> None:
        self._statuses[str(status) if 100 <= status <= 599 else "network"] += 1
        self._retries += int(retry)

    def observe(self, seconds: float) -> None:
        self._bins[bisect_left(_LIMITS, seconds)] += 1
        self._seconds += seconds

    def prometheus(self) -> str:
        name = "vaidcord_rest_duration_seconds"
        lines = [f"# TYPE {name} histogram"]
        total = 0
        for limit, count in zip((*_LIMITS, "+Inf"), self._bins, strict=True):
            total += count
            lines.append(f'{name}_bucket{{sdk="python",le="{limit}"}} {total}')
        lines.extend([
            f'{name}_sum{{sdk="python"}} {self._seconds}',
            f'{name}_count{{sdk="python"}} {total}',
            "# TYPE vaidcord_rest_retries_total counter",
            f'vaidcord_rest_retries_total{{sdk="python"}} {self._retries}',
            "# TYPE vaidcord_rest_attempts_total counter",
        ])
        for status, count in sorted(self._statuses.items()):
            lines.append(f'vaidcord_rest_attempts_total{{sdk="python",status="{status}"}} {count}')
        return "\n".join(lines) + "\n"
