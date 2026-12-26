const ranks = { DEBUG: 10, INFO: 20, SUCCESS: 25, RETRYING: 30, WARN: 30, ERR: 40, FAILED: 40, CRASH: 50 };
export type LogLevel = keyof typeof ranks;
export type LogStyle = { fg: number; bg: number };
export type LogEvent = { level: LogLevel; module: string; message: string; trace?: string[] };
export interface LogConfig {
  level?: LogLevel;
  color?: boolean;
  styles?: Partial<Record<LogLevel, LogStyle>>;
  sink?: (event: LogEvent) => void;
}
const backgrounds = { DEBUG: 238, INFO: 24, SUCCESS: 22, RETRYING: 60, WARN: 94, ERR: 124, FAILED: 88, CRASH: 52 };

function logTrace(error: Error): string[] {
  const frames = new Map<string, string>();
  for (const line of (error.stack ?? "").split("\n")) {
    const match = /^\s*at (?:.*? \()?(.+):(\d+):(\d+)\)?$/.exec(line);
    if (!match) continue;
    const path = match[1].replaceAll("\\", "/").replace(/^file:\/\//, "");
    const file = path.split("/").pop()!;
    if (path === import.meta.path.replaceAll("\\", "/") || path.startsWith("bun:") || path.startsWith("node:")) continue;
    const sdk = path.startsWith(import.meta.dir.replaceAll("\\", "/") + "/") && !file.includes(".test.") && !path.includes("/examples/");
    const origin = sdk ? "SDK" : "APP";
    if (!frames.has(origin)) frames.set(origin, `${origin} ${file}:${match[2]}:${match[3]}`);
    if (frames.size === 2) break;
  }
  return [...frames.values()];
}

export class Logger {
  readonly #styles: LogConfig["styles"];
  constructor(readonly module: string, private config: LogConfig = {}) {
    this.#styles = structuredClone(config.styles ?? {});
    for (const { fg, bg } of Object.values(this.#styles!)) {
      if (![fg, bg].every(n => Number.isInteger(n) && n >= 0 && n <= 255))
        throw new RangeError("ANSI palette index must be 0..255");
    }
  }

  log(level: LogLevel, message: string, error?: Error) {
    if (ranks[level] < ranks[this.config.level ?? "INFO"]) return;
    const event: LogEvent = { level, module: this.module, message };
    if (ranks[level] >= 40) event.trace = logTrace(error ?? new Error());
    if (this.config.sink) return this.config.sink(event);
    const color = this.config.color !== false && process.stderr.isTTY &&
      !process.env.NO_COLOR && process.env.TERM !== "dumb";
    process.stderr.write(this.format(level, message, !!color) + (event.trace ?? []).map(f => "\n    at " + f).join("") + "\n");
  }

  format(level: LogLevel, message: string, color = false) {
    const { fg, bg } = this.#styles?.[level] ?? { fg: 15, bg: backgrounds[level] };
    const badge = color ? `\x1b[1;38;5;${fg};48;5;${bg}m${level.padEnd(8)}\x1b[0m` : level.padEnd(8);
    const chars = Array.from(this.module);
    const module = chars.length > 24 ? "…" + chars.slice(-23).join("") : this.module + " ".repeat(24 - chars.length);
    return `[${badge}] [${module}] ${message}`;
  }

  debug(message: string) { this.log("DEBUG", message); }
  info(message: string) { this.log("INFO", message); }
  success(message: string) { this.log("SUCCESS", message); }
  retrying(message: string) { this.log("RETRYING", message); }
  warn(message: string) { this.log("WARN", message); }
  err(message: string, error?: Error) { this.log("ERR", message, error); }
  failed(message: string, error?: Error) { this.log("FAILED", message, error); }
  crash(message: string, error?: Error) { this.log("CRASH", message, error); }
}
