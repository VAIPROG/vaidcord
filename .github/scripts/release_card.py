#!/usr/bin/env python3
"""Render a self-contained VaidCord release cover for GitHub."""
import argparse
import base64
import datetime
from pathlib import Path
from xml.sax.saxutils import escape

ART = Path(__file__).resolve().parents[2] / "docs/assets/routegen.webp"
INK = {"typescript": "#84caff", "python": "#ffdf86", "rust": "#ffa384", "go": "#69e5fa"}


def label(value: str, limit: int) -> str:
    text = " ".join(value.split())
    return escape(text if len(text) <= limit else text[:limit - 1].rstrip() + "…")


def build_svg(args: argparse.Namespace) -> str:
    art = base64.b64encode(ART.read_bytes()).decode("ascii")
    accent = INK.get(args.language.lower(), "#bcb4ff")
    date = args.date or datetime.date.today().isoformat()
    install = {
        "python": "pip install vaidcord==",
        "go": "go get github.com/VAIPROG/vaidcord/vaidcord-go@v",
        "rust": "cargo add vaidcord@",
        "typescript": "bun add vaidcord@",
    }.get(args.language.lower())
    size = min(78, 1250 // (len(args.language) + len(args.version) + 2))
    title = escape(f"{args.package} {args.version} · {args.tag} · {args.repo}")
    lines = [f"""<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink"
 width="1440" height="520" viewBox="0 0 1440 520" font-family="Arial, sans-serif" fill="#f9f8ff">
<title>{title}</title>
<defs><linearGradient id="night">
<stop stop-color="#0d0b20" stop-opacity="0"/>
<stop offset="1" stop-color="#0d0b20"/>
</linearGradient></defs>
<rect width="1440" height="520" fill="#0d0b20"/>
<image x="-246" width="1560" height="520" xlink:href="data:image/webp;base64,{art}"/>
<rect x="490" width="258" height="520" fill="url(#night)"/>
<rect x="748" width="692" height="520" fill="#0d0b20"/>
<text x="660" y="68" font-size="21" letter-spacing="5" font-weight="bold">VAIDCORD</text>
<text x="1380" y="68" text-anchor="end" font-family="monospace" font-size="18" fill="#c1badb">{escape(date)}</text>
<text x="655" y="171" font-size="{size}" font-weight="bold" letter-spacing="-3">{label(args.language, 10)}<tspan fill="{accent}"> {label("v"+args.version, 12)}</tspan></text>"""]
    if install:
        command = escape(install + args.version)
        lines.append(f'<text x="660" y="225" font-size="19" font-family="monospace" fill="{accent}">{command}</text>')
    for i, item in enumerate(args.highlight[:3 if install else 4]):
        y = (283 if install else 236) + 42 * i
        lines.append(f'<text x="660" y="{y}" font-family="monospace" font-size="16" fill="{accent}">0{i+1}</text>')
        lines.append(f'<text x="700" y="{y}" font-size="20">{label(item, 74)}</text>')
    if args.stat:
        lines.append('<path d="M660 408H1380" stroke="#453e60"/>')
    for i, stat in enumerate(args.stat[:4]):
        value, _, name = stat.partition("=")
        x = 660 + i * 182
        lines.append(f'<text x="{x}" y="453" font-size="30" font-weight="bold" fill="{accent}">{label(value, 9)}</text>')
        lines.append(f'<text x="{x}" y="482" font-size="16" fill="#c1badb">{label(name, 20)}</text>')
    return "\n".join([*lines, "</svg>"])


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--package", required=True)
    parser.add_argument("--version", required=True)
    parser.add_argument("--language", required=True)
    parser.add_argument("--tag", default="")
    parser.add_argument("--repo", default="VAIPROG/vaidcord")
    parser.add_argument("--date", default="")
    parser.add_argument(
        "--stat",
        action="append",
        default=[],
        help="Statistic as 'VALUE=label'; up to 4.",
    )
    parser.add_argument(
        "--highlight",
        action="append",
        default=[],
        help="Feature highlight line; up to 4.",
    )
    parser.add_argument("--out", required=True)
    args = parser.parse_args()

    Path(args.out).write_text(build_svg(args), encoding="utf-8")
    print(f"wrote {args.out}")


if __name__ == "__main__":
    main()
