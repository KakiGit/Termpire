<h1 align="center">✦ Termpire</h1>

<p align="center"><em>A bullet-heaven survivor game for your terminal — kite the night swarm, build a grid of auto-firing gear, and chase Epic loot.</em></p>

<p align="center">
  <a href="https://github.com/KakiGit/Termpire/actions/workflows/ci.yml"><img src="https://github.com/KakiGit/Termpire/actions/workflows/ci.yml/badge.svg" alt="CI status"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-ff9ec4.svg" alt="MIT license"></a>
  <img src="https://img.shields.io/badge/rust-2024-orange.svg" alt="Rust 2024">
  <img src="https://img.shields.io/badge/engine-Termforge-8fe3d1.svg" alt="Powered by Termforge">
  <a href="https://github.com/sponsors/KakiGit"><img src="https://img.shields.io/badge/%E2%99%A5-Sponsor-ff69b4?logo=github&logoColor=white" alt="Sponsor KakiGit"></a>
</p>

<p align="center">
  <img src="assets/termpire-camp.gif" alt="Termpire startup screen: a pixel-art hunter camps under a moonlit sky with a campfire, wisp, hovering gear, and slimes while the Nightfall Camp menu invites you into the Delve." width="1000">
</p>

<p align="center">
  <img src="assets/termpire-delve.gif" alt="Termpire gameplay: a geared hunter kites a late-game swarm across shifting biomes, clears the Delve, and reveals an Epic bow and Legendary chime through rarity beams, shockwaves, and confetti." width="1000">
</p>

> **Survive** 30-minute, 10-wave Nightfall Delves against escalating swarms and Wardens. **Level up** to choose Nightfall boons, **equip** generated weapons and decor in a 4×3 Depot where neighbours share aura bonuses, and chase **achievements and permanent unlocks**. **Reveal** Epic and Legendary drops with light beams, rays, sparkles, and confetti — all rendered in your terminal by [Termforge](https://github.com/KakiGit/termforge).

<p align="center">
  <a href="#quick-start"><strong>▶ Play now</strong></a>
  &nbsp;·&nbsp;
  <a href="#the-delve"><strong>⚔ See the Delve</strong></a>
  &nbsp;·&nbsp;
  <a href="#the-depot"><strong>✦ See the Depot</strong></a>
  &nbsp;·&nbsp;
  <a href="https://github.com/sponsors/KakiGit"><strong>♥ Sponsor Termpire</strong></a>
</p>

---

## ✨ Why you'll love Termpire

| | |
| --- | --- |
| ⚔️ **30-minute Survivor-style Delve** | Ten 3-minute waves escalate through ten distinct enemy archetypes — Slimes, weaving Bats, armoured Beetles, orbiting Wisps, Skeletons, knife-happy Goblins, drifting Wraiths, fungal Myconids, mischievous Imps, and heavy Golems — with elite spawns and Wardens at 09:00, 18:00, and 27:00. |
| 🌟 **Level-up boons** | Enemies drop XP gems; level up to pick one of three Nightfall Boons (damage, attack speed, vitality, crit, defense, regen, greed, multishot, and more) so every run builds momentum. |
| 🌍 **Endless biome world** | A smooth subpixel camera follows you across an infinite map blending eight biomes — Meadow, Forest, Beach, Desert, Snowfield, Autumn, Swamp, and Crystal. |
| 🎒 **Backpack Battles-style Depot** | A 4×3 cubby grid of procedural weapons and decor. Adjacent items share aura bonuses; worn gear appears on your hero and orbits you in battle. |
| 🎁 **Dramatic loot reveals** | Clear Nightfall for three generated items; falling after 90 seconds or in wave 2+ drops up to two. Epic and Legendary drops arrive with rarity beams, bouncing icons, shockwave rings, ray bursts, sparkles, and confetti. |
| 🏆 **Codex, Bestiary, achievements & unlocks** | Fill a 10-entry Bestiary by encountering every enemy archetype, track 14 achievements, and unlock 6 permanent perks for every hunter — Trailblazer, Night Scholar, Boss Hunter, Treasure Sense, Second Wind, and Delver's Oath. Codex progress survives new heroes. |
| 🎲 **A fresh hunter every roll** | Each hero gets a generated look, a trait (Brave, Sturdy, Swift, or Clever), base stats, and starter gear, plus richer camp and Delve pixel sprites. Roll a new hero whenever you want a different build. |
| 🖱️ **Keyboard + mouse** | Click or drag anywhere on the map to walk there — keyboard input overrides immediately. |
| 🧊 **Engine-grade rendering** | One GPU/CPU renderer and one resolution setting for the whole game, powered by the standalone Termforge shell game engine. |
| 🪶 **Tiny and fast** | Rust 2024 with original procedural pixel art, `crossterm`, and Termforge — just two direct dependencies. |

---

<a id="quick-start"></a>

## ▶ Quick start

**Requirements:** a recent stable Rust toolchain (edition 2024), a terminal at least **50 × 13** cells, and optional `ffmpeg` only if you rebuild the README GIF. Truecolor is recommended.

```sh
# Run straight from source
cargo run --release

# Or install onto your PATH
cargo install --path .
termpire
```

```text
termpire [--save <PATH>]

    --save <PATH>    Use a specific save file
    -h, --help       Show help
    -V, --version    Show the version
```

### Terminal tips

- **Smaller terminal font / zoomed-out terminal** gives the game more cells; the HUD, Depot, and battle scale with the grid.
- GPU acceleration is automatic for the whole game. Set `TERMFORGE_GPU=0` to force the CPU renderer.
- `TERMFORGE_RESOLUTION=half` switches every scene to classic half-block cells; `TERMFORGE_GRAPHICS=cell` disables Kitty graphics.
- `NO_COLOR=1` gives a readable monochrome fallback.

> Legacy `HATCHWICK_*` engine variables are still accepted by Termforge when the matching `TERMFORGE_*` variable is unset.

---

## 🎮 Controls

| Input | Action |
| --- | --- |
| `Enter` / `B` | **Camp:** start a Delve run |
| `D` / `I` | **Camp:** open the Depot |
| `C` | **Camp / Help:** open the Codex (Bestiary, achievements & unlocks) · `1-3` / `←→` switch tabs |
| `N` | **Camp:** roll a new hero (keeps Codex progress) |
| `H` / `?` | Help |
| `S` | Save now |
| `Q` | Quit confirmation (`Y` saves and quits, `N` goes back) |
| `Esc` | Abort help/Depot, flee a running Delve, or leave results |
| `W` `A` `S` `D` / arrows | Delve: move · Depot: move cursor |
| `1` `2` `3` / arrows / `Enter` | Delve: choose and confirm a level-up boon |
| **Mouse click / drag** | Delve: walk to the clicked world position |
| `Enter` / `Space` | Depot: pick up / place / swap · Results: return to camp |
| `E` | Depot: wear / remove selected gear |
| `X` / `Delete` / `Backspace` | Depot: discard selected item |
| `F3` | Toggle the Termforge debug overlay (FPS, frame stages, input latency, backend) |

Held movement supports continuous steering. In the Delve, keyboard input always cancels click-to-move immediately. Every blocked action explains itself in the hint line.

---

<a id="the-delve"></a>

## ⚔️ The Delve

Press `Enter` or `B` in camp to enter the **Delve**, a top-down survivor-style run:

- Move with `WASD` / arrows, or **click / drag** anywhere on the map to walk there. Weapons placed in the Depot auto-attack nearby enemies.
- **Ten 3-minute waves** build across 30 minutes: Duskfall, Moonrise, Silver Mist, Howling Dark, Blood Moon, Witchlight, Starfall, The Long Night, Wraithtide, and Nightfall. Enemy HP, speed, damage, spawn pace, and roster escalate each wave.
- **Ten RPG-inspired enemy archetypes** each have a distinct truecolor sprite, behavior, and combat profile: swarming Slimes, weaving Bats, armoured Beetles, orbiting Wisps, undead Skeletons, knife-happy Goblins, evasive Imps, drifting Wraiths, sturdy Myconids, and hulking Golems. Gold elites appear each wave, Wardens spawn at 09:00, 18:00, and 27:00, and the Codex Bestiary unlocks entries as you encounter each kind. XP gems left on the field are vacuumed up at each wave transition.
- **Level up** by collecting XP gems. Each level pauses the Delve for a three-card Nightfall Boon choice; boons stack for the rest of the run.
- Defeated enemies drop XP gems and healing hearts; crits, melee swings, elite kills, and boss kills spawn pixel particles and banners.
- Survive all 30 minutes for **Victory** and three generated loot items; defeat after 90 seconds or in wave 2+ drops up to two, and a short heroic defeat with 5+ kills still drops one. Each run updates your Codex profile and can unlock achievements and permanent perks.
- The arena is endless, with a smooth subpixel camera centred on your hero over continuously sampled blended biomes. Terrain, decor, sprites, projectiles, and particles share the same fractional world transform so diagonal movement stays synchronized.
- Loot enters the Depot's first empty cubbies (12 slots); press `D` to arrange your build or `X` to discard.

<p align="center">
  <img src="assets/loot-reveal.png" alt="Termpire Delve victory ceremony showing a Legendary weapon and Epic decor dropping through rarity-coloured light beams with rays, rings, sparkles, and confetti." width="720">
</p>

---

<a id="the-depot"></a>

## 🎒 The Depot

Press `D` or `I` in camp to open the 4×3 gear grid.

<p align="center">
  <img src="assets/depot-items.png" alt="The Termpire Depot showing procedurally generated weapons and decor, each with a distinct pixel-art shape and palette, rarity markers, and a large preview of the selected item." width="720">
</p>

- **Generated gear:** every weapon and decor has a seed-derived name, rarity (`Normal`, `Rare`, `Epic`, `Legendary`), a 9×9 procedural pixel-art icon (8 archetypes per kind, 8 color patterns, 3 colors from 16), stats (`ATK`, `DEF`, `HP`, `SPD`, `CRIT`, `HASTE`), and an adjacency aura.
- **Visible everywhere:** item icons appear in Depot cubbies, a large preview fills the selected-item panel, worn gear appears on your hero, and equipped weapons orbit you in the Delve.
- **Rarity markers:** Rare `◆`, Epic `★`, Legendary `✦`.
- **Wear gear:** press `E` on a selected item to toggle it. Weapons use the **Weapon** slot; decor fills **Head** then **Charm**. Worn gear is tinted and marked with a `♥` badge; starter gear is worn automatically.
- **Auras & arrangement:** decor boosts adjacent items only when the target type matches (all adjacent, adjacent weapons, or adjacent decor). Move the cursor, `Enter` to pick up, move again, `Enter` to place or swap; the detail panel shows base, bonus, and effective stats. Swaps save immediately.

---

## 💾 Saves

The save path is chosen in this order:

1. `--save <PATH>`
2. `TERMPIRE_SAVE`
3. `$XDG_DATA_HOME/termpire/save.txt`
4. `~/.local/share/termpire/save.txt`
5. `./termpire/save.txt` when no home directory is available

Saves happen after every Delve, gear change, new hero, on quit, and every 30 seconds in camp.

- **Format:** versioned text (`TERMPIRE 3 <checksum>`, reads saves from versions 1 and 2 too), explicit `key=value` fields, 64-bit FNV-1a checksum — no serializer dependency.
- **Atomic writes:** write and sync `save.txt.tmp`, copy the previous valid save to `save.txt.bak`, then rename over the main save.
- **Recovery:** if the main file is unreadable, a recovery screen offers the backup, a new hero, or quitting without writing. A corrupt main file is never copied over a good backup.
- Unknown fields are ignored for forward compatibility; newer format versions are refused and left untouched.

---

## 🛠 Development

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release --locked
```

### Project layout

```text
src/main.rs              argument parsing; starts Termforge and runs App on it
src/lib.rs               library surface used by the binary
src/clock.rs             compatibility re-exports of Termforge timing helpers
src/rng.rs               small seeded xorshift PRNG
src/app.rs               ShellGame implementation: camp, Depot, Delve, saves
src/game/mod.rs          hero, profile, run rewards, loot rolls
src/game/battle.rs       survivor-style battle simulation, XP, boons, waves
src/game/enemies.rs      enemy profiles, wave rosters, boss schedule
src/game/boons.rs        level-up boon definitions
src/game/progression.rs  achievements, permanent unlocks, profile stats
src/game/biome.rs        infinite blended biome map
src/game/items.rs        procedural gear, stats, auras, Depot, hero generation
src/store.rs             save codec, checksums, atomic writes, recovery
src/ui/                  camp hub, Codex, Depot, Delve UI, shape-based enemy/hero art
src/recorder.rs          opt-in deterministic battle capture for the README GIF
assets/                  README GIF and screenshots
tools/record-gif/        Termpire storyboard; rendering/encoding via termrec
```

The game rules have no terminal, filesystem, or clock dependency. `App` implements Termforge's `ShellGame` trait and turns events into simulation ticks and rendered frames. The reusable engine lives at **[KakiGit/termforge](https://github.com/KakiGit/termforge)**, and the shared terminal GIF toolkit lives at **[KakiGit/termrec](https://github.com/KakiGit/termrec)**.

### Rebuilding the README GIF

The banner is a deterministic capture of the real renderer, not a mock-up. The opt-in `demo-recorder` feature drives the real app at 100 × 21 cells and 25 fps; [termrec](https://github.com/KakiGit/termrec) rasterizes cells, adds chapter ribbons, and encodes the GIF. The feature adds no dependencies to the game.

```sh
python3 -m pip install -r tools/record-gif/requirements.txt
# or for local development beside the repos:
python3 -m pip install -e ../termrec

cargo run --release --features demo-recorder --bin record-demo -- target/battle-frames
python3 tools/record-gif/build_battle_gif.py            # writes assets/termpire-delve.gif
python3 tools/record-gif/build_battle_gif.py --preview  # QA frames only, no encode
```

`ffmpeg` is needed for encoding. See [`tools/record-gif/README.md`](tools/record-gif/README.md) for details.

---

<a id="sponsor"></a>

## ♥ Sponsors

Termpire is free, open source, and built in public with Termforge, `crossterm`, and a lot of love for terminals. If it made your night, helped you ship a survivor-like, or you want more biomes, gear, and heroes:

<p align="center">
  <a href="https://github.com/sponsors/KakiGit"><strong>♥ Sponsor @KakiGit on GitHub →</strong></a>
  <br><br>
  <a href="https://github.com/KakiGit/Termpire"><strong>★ Star Termpire on GitHub →</strong></a>
</p>

Every star and sponsorship helps keep the updates — and the night hunts — coming. ✦
