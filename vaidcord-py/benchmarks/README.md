![The VaidCord heroine and robot at a laptop](https://raw.githubusercontent.com/VAIPROG/vaidcord/main/docs/assets/local.webp)

[VaidCord](https://github.com/VAIPROG/vaidcord/blob/main/README.md) · [Local setup](https://github.com/VAIPROG/vaidcord/blob/main/docs/local.md) · [Rust reactions](https://github.com/VAIPROG/vaidcord/blob/main/docs/reactions.md) · [REST models](https://github.com/VAIPROG/vaidcord/blob/main/tools/RESOURCES.md)

# Benchmarks

Small reproducible benchmarks for hot paths that are hard to protect with unit
tests alone.

Run the router hot-path benchmark from `vaidcord-py`:

```bash
python benchmarks/router_hot_path.py --events 10000 --filters 10 --middlewares 4
```

For quick CI or local smoke checks:

```bash
python benchmarks/router_hot_path.py --events 100 --filters 3 --middlewares 1
```

