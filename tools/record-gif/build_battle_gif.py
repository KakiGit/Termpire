#!/usr/bin/env python3
"""Turn the deterministic Termpire Delve capture into the README GIF.

Pipeline:
  1. `cargo run --release --features demo-recorder --bin record-demo -- target/battle-frames`
  2. `python tools/record-gif/build_battle_gif.py`

Rendering, native scene-layer compositing, chapter pills, and ffmpeg encoding
come from the shared `termrec` package; this script owns only the Termpire
battle/loot storyboard.
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

from PIL import Image
from termrec import (
    BaseCompositor,
    Capture,
    RibbonSpec,
    TimedRibbon,
    contact_sheet,
    draw_ribbon_frame,
    encode_gif,
    load_capture,
    make_schedule,
)
from termrec.palette import GOLD, TEAL

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
DEFAULT_FRAMES = ROOT / "target" / "battle-frames"
DEFAULT_OUT = ROOT / "assets" / "termpire-delve.gif"
DEFAULT_PREVIEW = ROOT / "target" / "battle-preview"


class BattleCompositor(BaseCompositor):
    def __init__(self, capture: Capture):
        super().__init__(capture)
        self.schedule = build_schedule(capture.marks, capture.total, capture.fps)

    def compose(self, index: int) -> Image.Image:
        image = self.base(index).convert("RGBA")

        # A brief warm flash accents the exact moment the Delve ends.
        victory = self.marks.get("victory")
        if victory is not None:
            age = index - victory
            if 0 <= age < 3:
                alpha = (54, 26, 8)[age]
                image = Image.alpha_composite(
                    image, Image.new("RGBA", image.size, (255, 247, 224, alpha))
                )

        for ribbon in self.schedule:
            if ribbon.start <= index < ribbon.end:
                # Keep the pill clear of the HUD and loot panel.
                draw_ribbon_frame(image, ribbon, index, anchor=(18, 50))
                break
        return image.convert("RGB")


def build_schedule(marks: dict[str, int], frames: int, fps: int) -> list[TimedRibbon]:
    sec = lambda s: round(s * fps)  # noqa: E731
    start = marks.get("battle", 0)
    victory = marks["victory"]
    end = marks.get("end", frames)
    raw: list[tuple[int, int, RibbonSpec]] = [
        (
            start,
            start + sec(1.15),
            RibbonSpec("Termpire", "Bullet-heaven survival", GOLD),
        ),
        (
            start + sec(1.2),
            start + sec(2.45),
            RibbonSpec("Delve", "Survive the night swarm", TEAL),
        ),
        (
            victory,
            min(victory + sec(3.4), end),
            RibbonSpec("Loot reveal", "Epic + Legendary drops", GOLD),
        ),
    ]
    return make_schedule(raw, end)


class FrameSampler:
    """Resample a compositor to a lower constant frame rate."""

    def __init__(self, comp: BattleCompositor, fps: int):
        if fps <= 0:
            raise ValueError("fps must be positive")
        self.comp = comp
        self.width, self.height = comp.width, comp.height
        self.fps = min(fps, comp.fps)
        if self.fps == comp.fps:
            self.picks = list(range(comp.total))
        else:
            total = max(1, round(comp.total * self.fps / comp.fps))
            self.picks = [
                min(comp.total - 1, round(i * comp.fps / self.fps))
                for i in range(total)
            ]
        self.total = len(self.picks)

    def frame_bytes(self, index: int) -> bytes:
        return self.comp.frame_bytes(self.picks[index])


def save_previews(comp: BattleCompositor, out_dir: Path) -> list[Path]:
    out_dir.mkdir(parents=True, exist_ok=True)
    f = comp.fps
    marks = comp.marks
    battle = marks.get("battle", 0)
    victory = marks["victory"]
    landed = marks.get("loot_landed", victory + round(0.9 * f))
    end = marks.get("end", comp.total)
    picks: list[tuple[str, int]] = [
        ("01_battle_open", battle + round(0.55 * f)),
        ("02_battle_mid", battle + round(2.8 * f)),
        ("03_battle_late", victory - round(0.4 * f)),
        ("04_drop_start", victory + round(0.25 * f)),
        ("05_drop_falling", victory + round(0.55 * f)),
        ("06_drop_imminent", victory + round(0.82 * f)),
        ("07_shockwave", landed + round(0.12 * f)),
        ("08_reveal_hold", landed + round(2.1 * f)),
        ("09_reveal_end", max(0, end - round(0.5 * f))),
    ]
    paths: list[Path] = []
    for name, idx in picks:
        idx = max(0, min(comp.total - 1, idx))
        path = out_dir / f"{name}_{idx:04d}.png"
        comp.compose(idx).save(path)
        paths.append(path)
    return paths


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--frames-dir", type=Path, default=DEFAULT_FRAMES)
    parser.add_argument("--out", type=Path, default=DEFAULT_OUT)
    parser.add_argument("--preview-dir", type=Path, default=DEFAULT_PREVIEW)
    parser.add_argument("--preview", action="store_true", help="only save QA frames; skip GIF encode")
    parser.add_argument("--max-colors", type=int, default=128)
    parser.add_argument("--fps", type=int, default=12, help="output frame rate (default: 12)")
    parser.add_argument("--dither", default="none", help="ffmpeg paletteuse dither mode (default: none)")
    args = parser.parse_args(argv)

    comp = BattleCompositor(load_capture(args.frames_dir))
    print(
        f"timeline: {comp.total} frames at {comp.fps} fps "
        f"({comp.total / comp.fps:.2f}s), {comp.width}x{comp.height}"
    )
    for ribbon in comp.schedule:
        print(
            f"  {ribbon.start:4d}..{ribbon.end:4d} ({ribbon.length / comp.fps:4.2f}s)  "
            f"{ribbon.spec.title}  ·  {ribbon.spec.detail}"
        )

    previews = save_previews(comp, args.preview_dir)
    contact_sheet(previews, args.preview_dir / "contact-sheet.png", cols=3)
    print(f"previews: {len(previews)} frames + contact-sheet.png in {args.preview_dir}")
    if args.preview:
        return 0

    sampled = FrameSampler(comp, args.fps)
    encode_gif(sampled, args.out, args.max_colors, dither=args.dither)
    size_mb = args.out.stat().st_size / (1024 * 1024)
    print(f"wrote {args.out} ({size_mb:.2f} MiB)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
