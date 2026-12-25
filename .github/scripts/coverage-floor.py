"""Count each Go source block or Bun executable line once across runs."""
import sys
from pathlib import Path

path = Path(sys.argv[1])
if path.is_dir():
    blocks = {}
    for run in ("base", "local", "examples", "webhooks", "extended", "socks", "network"):
        header, *lines = (path / f"{run}.cover").read_text().splitlines()
        if header != "mode: atomic" or not lines:
            raise SystemExit(f"Missing or incompatible coverage for {run}")
        for line in lines:
            block, size, hits = line.split()
            key = block, int(size)
            blocks[key] = blocks.get(key, 0) + int(hits)
    total = sum(size for _, size in blocks)
    covered = sum(size for (_, size), hits in blocks.items() if hits)
    with (path / "combined.cover").open("w") as out:
        print("mode: atomic", file=out)
        for (block, size), hits in sorted(blocks.items()):
            print(block, size, hits, file=out)
else:
    lines = path.read_text().splitlines()
    total = sum(int(s[3:]) for s in lines if s.startswith("LF:"))
    covered = sum(int(s[3:]) for s in lines if s.startswith("LH:"))
if not total:
    raise SystemExit("Empty coverage data")
print(f"{path.name}: {covered}/{total} ({100 * covered / total:.2f}%)")
if covered * 100 < total * 90:
    raise SystemExit("Coverage below 90%")
