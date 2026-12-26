const limits = [0.001,0.005,0.01,0.025,0.05,0.1,0.25,0.5,1,2.5,5,10,30,60,120,Infinity];

export class RestMetrics {
  #statuses = new Map<string, number>();
  #bins = new Float64Array(limits.length);
  #seconds = 0;
  #retries = 0;

  attempt(status: number, retry: boolean) {
    const key = Number.isInteger(status) && status >= 100 && status <= 599 ? String(status) : "network";
    this.#statuses.set(key, (this.#statuses.get(key) ?? 0) + 1);
    if (retry) this.#retries++;
  }

  observe(seconds: number) {
    this.#seconds += seconds;
    const index = limits.findIndex(limit => seconds <= limit);
    this.#bins[index] = this.#bins[index]! + 1;
  }

  prometheus() {
    const name = "vaidcord_rest_duration_seconds";
    const lines = ["# TYPE " + name + " histogram"];
    let total = 0;
    limits.forEach((limit, i) => {
      total += this.#bins[i]!;
      lines.push(name + '_bucket{sdk="typescript",le="' + (limit === Infinity ? "+Inf" : limit) + '"} ' + total);
    });
    lines.push(name + '_sum{sdk="typescript"} ' + this.#seconds,
      name + '_count{sdk="typescript"} ' + total,
      "# TYPE vaidcord_rest_retries_total counter",
      'vaidcord_rest_retries_total{sdk="typescript"} ' + this.#retries,
      "# TYPE vaidcord_rest_attempts_total counter");
    for (const [status, count] of this.#statuses) {
      lines.push('vaidcord_rest_attempts_total{sdk="typescript",status="' + status + '"} ' + count);
    }
    return lines.join("\n") + "\n";
  }
}
