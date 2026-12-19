//! Pixel-art artwork for the Nightfall Camp title screen.
//!
//! Everything here draws in a logical grid where one unit is one terminal cell
//! wide and half a cell tall, so sprites stay square in both Quadrant and
//! HalfBlock render modes.

use std::f64::consts::TAU;

use crate::app::App;
use crate::game::items::{Appearance, DEPOT_COLS, DEPOT_ROWS, ItemKind};

use super::item_art;
use super::pixel::{PixelCanvas, Rgb, hash2};

// Night-sky ramp (deep indigo -> twilight violet -> magenta horizon).
const SKY_STOPS: [Rgb; 5] = [
    Rgb::hex(0x050412),
    Rgb::hex(0x0C0928),
    Rgb::hex(0x191243),
    Rgb::hex(0x2E1C61),
    Rgb::hex(0x552F86),
];
const GROUND_STOPS: [Rgb; 4] = [
    Rgb::hex(0x22335A),
    Rgb::hex(0x182642),
    Rgb::hex(0x111A32),
    Rgb::hex(0x0A1024),
];
const LOGO_RAMP: [Rgb; 5] = [
    Rgb::hex(0xFFF5C7),
    Rgb::hex(0xFFDF8C),
    Rgb::hex(0xFFB070),
    Rgb::hex(0xFF84BC),
    Rgb::hex(0xC27CFF),
];
const LOGO_SHADOW: Rgb = Rgb::hex(0x1A0D38);
const WHITE: Rgb = Rgb::hex(0xFFF8E8);
const CREAM: Rgb = Rgb::hex(0xFFF2D0);
const PINK: Rgb = Rgb::hex(0xFF8FBF);
const LAVENDER: Rgb = Rgb::hex(0xB69CFF);
const SKY: Rgb = Rgb::hex(0x7CC8FF);
const MINT: Rgb = Rgb::hex(0x6FE7D2);
const GOLD: Rgb = Rgb::hex(0xFFD166);
const FIRE_GLOW: Rgb = Rgb::hex(0xFF9A4A);

const OUTLINE: Rgb = Rgb::hex(0x24163F);
const SKIN: Rgb = Rgb::hex(0xFFE5CC);
const SKIN_SHADE: Rgb = Rgb::hex(0xE6AE93);
const EYE: Rgb = Rgb::hex(0x241A38);
const BLUSH: Rgb = Rgb::hex(0xFF8FA8);
const MOUTH: Rgb = Rgb::hex(0xB45A70);
const BOOT: Rgb = Rgb::hex(0x3B2A5C);
const GOLD_TRIM: Rgb = Rgb::hex(0xFFD166);

const BIG_HERO_SPRITE: [&str; 22] = [
    ".........ooooooo.........",
    ".......oobbbbbbboo.......",
    "......obbbbbbbbbbbo......",
    ".....ollllllllbbbbdo.....",
    "....oblllllllllbbbdbo....",
    "....obhhhhhhhhhhhhhbo....",
    "....obhhhhssssshhhhdo....",
    "....obhssssssssssshdo....",
    "....obhsswessswesshdo....",
    "....obhsseessseesshdo....",
    "....obhspssssssspshdo....",
    "....obhssssmmssssshdo....",
    "....obhssssssssssshdo....",
    "....occccccvgvcccccco....",
    "...obutttttttttttttTbo...",
    "....obutttttttttttTbo....",
    "....obutttgggggtttTbo....",
    "....obutttttttttttTbo....",
    "...odbutttttttttttTbdo...",
    "......oBBo.....oBBo......",
    "......oBBo.....oBBo......",
    ".....oBBBBo...oBBBBo.....",
];

const SMALL_HERO_SPRITE: [&str; 11] = [
    "....ooooo....",
    "...obbbbbo...",
    "..oblllllbo..",
    ".obhssssshbo.",
    ".obhseseshbo.",
    ".obhspspshbo.",
    "..osssmssso..",
    ".cobbbbbbboc.",
    ".cobbbgggboc.",
    "..obddddddo..",
    "..oBBo.oBBo..",
];

const FIRE_FRAMES: [[&str; 7]; 3] = [
    [
        "....r....",
        "...ror...",
        "..rooor..",
        ".rooyoor.",
        ".royyyor.",
        ".oywwwyo.",
        "..oyyyo..",
    ],
    [
        "...r.....",
        "..ror....",
        "..rooor..",
        ".rooyoor.",
        ".royyyor.",
        ".oywwwyo.",
        "..oyyyo..",
    ],
    [
        ".....r...",
        "....ror..",
        "..rooor..",
        ".rooyoor.",
        ".royyyor.",
        ".oywwwyo.",
        "..oyyyo..",
    ],
];

const MINI_FIRE: [&str; 5] = ["..r..", ".ror.", ".roy.", "royyr", ".ywy."];

const BAT_FRAMES: [[&str; 3]; 2] = [
    ["o.....o", ".oo.oo.", "...o..."],
    [".......", "oo.o.oo", "..ooo.."],
];

struct PixelFont {
    glyphs: &'static [(char, &'static [&'static str])],
    gap: i32,
}

const GRAND_FONT: PixelFont = PixelFont {
    glyphs: &[
        (
            'T',
            &[
                "#####", "..#..", "..#..", "..#..", "..#..", "..#..", "..#..",
            ],
        ),
        (
            'E',
            &[
                "#####", "#....", "#....", "####.", "#....", "#....", "#####",
            ],
        ),
        (
            'R',
            &[
                "####.", "#...#", "#...#", "####.", "#.#..", "#..#.", "#...#",
            ],
        ),
        (
            'M',
            &[
                "#...#", "##.##", "#.#.#", "#.#.#", "#...#", "#...#", "#...#",
            ],
        ),
        (
            'P',
            &[
                "####.", "#...#", "#...#", "####.", "#....", "#....", "#....",
            ],
        ),
        ('I', &["###", ".#.", ".#.", ".#.", ".#.", ".#.", "###"]),
    ],
    gap: 1,
};

const MINI_FONT: PixelFont = PixelFont {
    glyphs: &[
        ('T', &["###", ".#.", ".#.", ".#.", ".#."]),
        ('E', &["###", "#..", "##.", "#..", "###"]),
        ('R', &["##.", "#.#", "##.", "#.#", "#.#"]),
        ('M', &["#.#", "###", "###", "#.#", "#.#"]),
        ('P', &["##.", "#.#", "##.", "#..", "#.."]),
        ('I', &["###", ".#.", ".#.", ".#.", "###"]),
    ],
    gap: 1,
};

impl PixelFont {
    fn glyph(&self, ch: char) -> Option<&'static [&'static str]> {
        self.glyphs
            .iter()
            .find_map(|(candidate, rows)| (*candidate == ch).then_some(*rows))
    }

    fn word_width(&self, text: &str) -> i32 {
        let mut width = 0;
        for (index, ch) in text.chars().enumerate() {
            if index > 0 {
                width += self.gap;
            }
            width += self
                .glyph(ch)
                .map_or(0, |rows| rows[0].chars().count() as i32);
        }
        width
    }

    fn height(&self) -> i32 {
        self.glyphs
            .first()
            .and_then(|(_, rows)| rows.first())
            .map_or(0, |row| row.len() as i32)
    }
}

/// Paint the starry banner strip behind the TERMPIRE logo.
pub(crate) fn paint_banner(px: &mut PixelCanvas, time: f64, grand: bool) {
    let mut art = Art::new(px);
    let w = art.w();
    let h = art.h();
    paint_sky_gradient(&mut art, w, h);
    art.ellipse(w / 2, h, (w / 3).max(6), (h / 2).max(2), PINK, 0.10);
    art.ellipse(w / 8, h / 2, (w / 10).max(4), 2, MINT, 0.05);
    art.ellipse(w * 7 / 8, h / 2, (w / 10).max(4), 2, LAVENDER, 0.06);
    paint_stars(&mut art, time, h, false);
    if grand {
        draw_logo(
            &mut art,
            &GRAND_FONT,
            "TERMPIRE",
            (w - GRAND_FONT.word_width("TERMPIRE")) / 2,
            2,
        );
        paint_logo_sparkles(&mut art, w, h, time, 10);
    } else {
        draw_logo(
            &mut art,
            &MINI_FONT,
            "TERMPIRE",
            (w - MINI_FONT.word_width("TERMPIRE")) / 2,
            1,
        );
        paint_logo_sparkles(&mut art, w, h, time, 7);
    }
}

fn paint_logo_sparkles(art: &mut Art, w: i32, h: i32, time: f64, spread: i32) {
    let left = (w / 2 - spread - 22).max(2);
    let right = (w / 2 + spread + 22).min(w - 3);
    let points = [(left, 1, 0.0), (right, h - 3, 1.7), (left - 3, h - 4, 3.1)];
    for (index, (x, y, phase)) in points.into_iter().enumerate() {
        let twinkle = (time * 2.0 + phase).sin() * 0.5 + 0.5;
        let color = if index % 2 == 0 { GOLD } else { PINK };
        art.sparkle(x, y, color, 1, 0.3 + twinkle * 0.6);
    }
}

fn draw_logo(art: &mut Art, font: &PixelFont, text: &str, x: i32, y: i32) {
    // Pass 1: drop shadow.
    let mut cursor = x;
    for ch in text.chars() {
        let Some(rows) = font.glyph(ch) else { continue };
        draw_glyph(art, rows, cursor + 1, y + 1, |_, _| LOGO_SHADOW);
        cursor += rows[0].chars().count() as i32 + font.gap;
    }
    // Pass 2: hue-shifted gradient letters.
    let height = font.height().max(1);
    let mut cursor = x;
    for ch in text.chars() {
        let Some(rows) = font.glyph(ch) else { continue };
        draw_glyph(art, rows, cursor, y, |_, row| {
            gradient_at(&LOGO_RAMP, f64::from(row) / f64::from(height - 1))
        });
        cursor += rows[0].chars().count() as i32 + font.gap;
    }
}

fn draw_glyph(art: &mut Art, rows: &[&str], x: i32, y: i32, color: impl Fn(i32, i32) -> Rgb) {
    for (row, line) in rows.iter().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            if ch == '#' {
                art.fill(
                    x + col as i32,
                    y + row as i32,
                    1,
                    1,
                    color(col as i32, row as i32),
                );
            }
        }
    }
}

/// Paint the animated night-camp hero scene.
pub(crate) fn paint_hero_scene(px: &mut PixelCanvas, app: &App) {
    let mut art = Art::new(px);
    let layout = SceneLayout::new(art.w(), art.h());
    let time = app.anim_time;
    paint_sky_gradient(&mut art, layout.w, layout.h);
    paint_scene_sky(&mut art, &layout, time);
    paint_scene_land(&mut art, &layout, time);
    paint_campfire(&mut art, &layout, time);
    paint_hunter(&mut art, &layout, app, time);
    paint_gear(&mut art, &layout, app, time);
    if layout.big {
        paint_swarm(&mut art, &layout, time);
        paint_foreground(&mut art, &layout);
    }
    paint_wisp(&mut art, &layout, time);
}

struct SceneLayout {
    w: i32,
    h: i32,
    big: bool,
    horizon: i32,
    hero_x: i32,
    hero_y: i32,
    hero_w: i32,
    hero_h: i32,
    feet_y: i32,
    moon_x: i32,
    moon_y: i32,
    moon_r: i32,
    fire_x: i32,
    fire_y: i32,
}

impl SceneLayout {
    fn new(w: i32, h: i32) -> Self {
        let big = w >= 30 && h >= 26;
        let (hero_w, hero_h) = if big { (25, 22) } else { (13, 11) };
        let center_x = ((w as f64) * 0.46).round() as i32;
        let hero_x = (center_x - hero_w / 2).clamp(0, (w - hero_w).max(0));
        let feet_y = if big {
            h - if h >= 40 { 4 } else { 2 }
        } else {
            h - 2
        };
        let hero_y = feet_y - hero_h;
        let moon_r = if w >= 44 {
            if h >= 40 { 6 } else { 5 }
        } else if w >= 28 {
            4
        } else {
            2
        };
        let moon_x = if big { w - moon_r - 4 } else { w - moon_r - 2 };
        let moon_y = if big { (h / 5).max(moon_r + 2) } else { 4 };
        let fire_x = if big { (hero_x - 3).clamp(5, 9) } else { 3 };
        let fire_y = if big { h - 4 } else { h - 2 };
        Self {
            w,
            h,
            big,
            horizon: ((h as f64) * 0.57).round() as i32,
            hero_x,
            hero_y,
            hero_w,
            hero_h,
            feet_y,
            moon_x,
            moon_y,
            moon_r,
            fire_x,
            fire_y,
        }
    }

    fn hero_cx(&self) -> i32 {
        self.hero_x + self.hero_w / 2
    }

    fn hero_cy(&self) -> i32 {
        self.hero_y + self.hero_h / 2
    }
}

fn paint_sky_gradient(art: &mut Art, w: i32, h: i32) {
    for y in 0..h {
        let t = if h <= 1 {
            0.0
        } else {
            f64::from(y) / f64::from(h - 1)
        };
        art.fill(0, y, w, 1, gradient_at(&SKY_STOPS, t));
    }
}

fn paint_scene_sky(art: &mut Art, layout: &SceneLayout, time: f64) {
    let w = layout.w;
    let horizon = layout.horizon.max(2);
    // Twilight glow and cool aurora wash near the horizon.
    art.ellipse(
        w * 3 / 4,
        horizon,
        (w / 2).max(8),
        (horizon / 4).max(3),
        PINK,
        0.16,
    );
    art.ellipse(
        w / 4,
        horizon / 2,
        (w / 3).max(6),
        3,
        Rgb::hex(0x2A8CA4),
        0.07,
    );
    paint_stars(art, time, horizon, true);
    paint_shooting_star(art, time, horizon);
    paint_moon(art, layout, time);
    paint_clouds(art, layout, time);
    if layout.big {
        paint_bat(art, layout, time);
    }
}

fn paint_stars(art: &mut Art, time: f64, height: i32, scene: bool) {
    let w = art.w();
    let cols = (w / 4).max(1);
    let rows = (height / 4).max(1);
    for gy in 0..rows {
        for gx in 0..cols {
            let h = hash2(gx * 13 + 5, gy * 19 + 7);
            let step = if scene { 4 } else { 5 };
            if !h.is_multiple_of(step) {
                continue;
            }
            let x = gx * 4 + 1 + ((h >> 8) % 3) as i32;
            let y = gy * 4 + ((h >> 12) % 3) as i32;
            if x >= w || y >= height - 1 {
                continue;
            }
            let phase = f64::from(h % 97) / 97.0 * TAU;
            let twinkle = (time * (0.8 + f64::from((h >> 4) % 4) * 0.35) + phase).sin() * 0.5 + 0.5;
            let color = match (h >> 2) % 8 {
                0 => LAVENDER,
                1 => SKY,
                2 => PINK,
                _ => WHITE,
            };
            let alpha = 0.12 + twinkle * 0.42;
            if h.is_multiple_of(29) {
                art.sparkle(
                    x,
                    y,
                    color,
                    if h.is_multiple_of(53) { 2 } else { 1 },
                    (0.35 + twinkle * 0.55).min(1.0),
                );
            } else {
                art.px_blend(x, y, color, alpha);
            }
        }
    }
}

fn paint_moon(art: &mut Art, layout: &SceneLayout, time: f64) {
    let r = layout.moon_r;
    let (cx, cy) = (layout.moon_x, layout.moon_y);
    if cx + r + 4 >= layout.w + 4 || cy <= 1 || cy + r >= layout.horizon {
        return;
    }
    let pulse = (time * 1.2).sin() * 0.02;
    let glow = Rgb::hex(0xFFE7A8);
    art.circle(cx, cy, r + 5, glow, 0.03 + pulse * 0.15);
    art.circle(cx, cy, r + 3, glow, 0.06 + pulse * 0.25);
    art.circle(cx, cy, r + 1, glow, 0.12 + pulse * 0.35);
    art.circle(cx, cy, r, CREAM, 1.0);
    // Soft craters and a moonlight highlight.
    art.circle(
        cx - r / 3,
        cy - r / 4,
        (r / 3).max(1),
        Rgb::hex(0xEDD09B),
        0.42,
    );
    art.circle(
        cx + r / 4,
        cy + r / 3,
        (r / 4).max(1),
        Rgb::hex(0xEDD09B),
        0.34,
    );
    art.circle(
        cx + r / 3,
        cy - r / 3,
        (r / 5).max(1),
        Rgb::hex(0xFFFBEA),
        0.5,
    );
}

fn paint_clouds(art: &mut Art, layout: &SceneLayout, time: f64) {
    let w = layout.w;
    if layout.horizon < 8 {
        return;
    }
    let cy = (layout.horizon - 6).max(3);
    let drift = (time * 1.8) % f64::from(w + 30);
    let cx1 = (drift - 15.0).round() as i32;
    let cx2 = ((drift * 0.6 + f64::from(w) * 0.6) % f64::from(w + 30) - 15.0).round() as i32;
    art.ellipse(cx1, cy, 9, 1, Rgb::hex(0xC6A9F2), 0.16);
    art.ellipse(cx1 + 3, cy + 1, 6, 1, Rgb::hex(0x8E6BC8), 0.12);
    art.ellipse(cx2, cy + 3, 11, 1, Rgb::hex(0xF0A7D8), 0.10);
    art.ellipse(cx2 - 4, cy + 4, 7, 1, Rgb::hex(0x8562BF), 0.10);
}

fn paint_shooting_star(art: &mut Art, time: f64, horizon: i32) {
    let w = art.w();
    if horizon < 12 || w < 26 {
        return;
    }
    let cycle = time % 9.5;
    if cycle > 0.85 {
        return;
    }
    let progress = cycle / 0.85;
    let start_x = (f64::from(w) * 0.12).round() as i32;
    let start_y = 3;
    for step in 0..5 {
        let x = start_x + (progress * 13.0) as i32 - step * 2;
        let y = start_y + (progress * 5.0) as i32 - step;
        if x >= 0 && x < w && y >= 0 && y < horizon - 1 {
            let fade = (1.0 - f64::from(step) / 5.0) * (1.0 - progress).max(0.2);
            art.px_blend(x, y, WHITE, fade * 0.9);
            if step == 0 {
                art.sparkle(x, y, GOLD, 1, fade);
            }
        }
    }
}

fn paint_bat(art: &mut Art, layout: &SceneLayout, time: f64) {
    let x = (layout.moon_x - layout.moon_r - 11).clamp(2, layout.w - 8);
    let y = (layout.moon_y - layout.moon_r + 1 + (time * 2.3).sin().round() as i32).max(1);
    let frame = ((time * 6.0).floor() as i64).rem_euclid(2) as usize;
    art.sprite(&BAT_FRAMES[frame], x, y, 1, |ch| {
        (ch == 'o').then_some(Rgb::hex(0x140E30))
    });
}

fn paint_scene_land(art: &mut Art, layout: &SceneLayout, time: f64) {
    let w = layout.w;
    let horizon = layout.horizon;
    for y in horizon..layout.h {
        let t = f64::from(y - horizon) / f64::from((layout.h - horizon).max(1));
        art.fill(0, y, w, 1, gradient_at(&GROUND_STOPS, t));
    }
    // Horizon mist and layered ridges.
    art.blend(0, horizon - 1, w, 2, PINK, 0.12);
    paint_ridges(art, layout);
    if layout.big {
        paint_pines(art, layout);
    }
    // Moonlit clearing and warm fire pool on the grass.
    art.ellipse(
        layout.moon_x,
        horizon + 5,
        (w / 4).max(6),
        3,
        Rgb::hex(0x7C8CC8),
        0.10,
    );
    art.ellipse(layout.fire_x, layout.fire_y - 2, 12, 4, FIRE_GLOW, 0.16);
    art.ellipse(layout.fire_x, layout.fire_y - 1, 7, 2, GOLD, 0.14);
    if layout.big {
        paint_grass_details(art, layout, time);
    }
}

fn paint_ridges(art: &mut Art, layout: &SceneLayout) {
    let w = layout.w;
    let horizon = layout.horizon;
    let far = Rgb::hex(0x241B58);
    let far_rim = Rgb::hex(0x3B2C7C);
    let mid = Rgb::hex(0x17123D);
    for x in 0..w {
        let wave =
            (f64::from(x) * 0.13 + 0.6).sin() * 2.2 + (f64::from(x) * 0.045 + 1.4).sin() * 1.8;
        let top = (horizon - 4 - wave.round() as i32).clamp(2, horizon - 1);
        art.fill(x, top, 1, horizon - top, far);
        if x > w * 3 / 5 {
            art.px_blend(x, top, far_rim, 0.55);
        }
        let wave2 = (f64::from(x) * 0.17 + 2.2).sin() * 1.4 + (f64::from(x) * 0.06).sin() * 0.8;
        let top2 = (horizon - 1 - wave2.round() as i32).clamp(horizon - 3, horizon);
        art.fill(x, top2, 1, horizon + 1 - top2, mid);
    }
}

fn paint_pines(art: &mut Art, layout: &SceneLayout) {
    let w = layout.w;
    let horizon = layout.horizon;
    if horizon < 8 {
        return;
    }
    let spots = [
        (4, 13, Rgb::hex(0x0E0C28)),
        (w - 5, 12, Rgb::hex(0x0E0C28)),
        (w - 11, 8, Rgb::hex(0x141138)),
    ];
    for (cx, height, color) in spots {
        let cx = cx.clamp(2, w - 3);
        draw_pine(art, cx, horizon + 1, height, color);
    }
}

fn draw_pine(art: &mut Art, cx: i32, base_y: i32, height: i32, color: Rgb) {
    let rim = color.lerp(Rgb::hex(0x4A3A8C), 0.45);
    for row in 0..height {
        let y = base_y - height + row;
        let half =
            ((row + 1) as f64 / f64::from(height) * (f64::from(height) * 0.30)).round() as i32;
        art.fill(cx - half, y, half * 2 + 1, 1, color);
        if half > 0 {
            art.px_blend(cx + half, y, rim, 0.5);
        }
    }
    art.fill(cx, base_y - 2, 1, 3, color);
}

fn paint_grass_details(art: &mut Art, layout: &SceneLayout, time: f64) {
    let w = layout.w;
    let top = layout.horizon + 3;
    let bottom = layout.h - 1;
    if bottom <= top {
        return;
    }
    let tufts = ((w * (bottom - top)) / 110).clamp(3, 10);
    for index in 0..tufts {
        let hash = hash2(index * 37 + 11, 521);
        let gx = (hash % w.max(1) as u32) as i32;
        let depth = ((hash >> 8) % (bottom - top).max(1) as u32) as i32;
        let gy = top + depth;
        let blade = Rgb::hex(0x36567C);
        let sway = if (time + f64::from(index)).sin() > 0.7 {
            1
        } else {
            0
        };
        art.px_blend(gx, gy, blade, 0.55);
        art.px_blend(gx + sway, gy - 1, blade, 0.45);
        if hash.is_multiple_of(5) {
            let bloom = if hash.is_multiple_of(2) { GOLD } else { PINK };
            art.px_blend(gx + 1, gy - 1, bloom, 0.65);
        }
    }
}

fn paint_campfire(art: &mut Art, layout: &SceneLayout, time: f64) {
    let cx = layout.fire_x;
    let base_y = layout.fire_y;
    if base_y < 4 {
        return;
    }
    let flicker = (time * 6.3).sin() * 0.12 + (time * 9.1).cos() * 0.06;
    art.ellipse(cx, base_y - 2, 10, 4, FIRE_GLOW, 0.12 + flicker * 0.4);
    art.circle(cx, base_y - 5, 7, Rgb::hex(0xFFB866), 0.07 + flicker * 0.3);
    // Logs and warm stones.
    art.fill(cx - 4, base_y, 8, 1, Rgb::hex(0x4D2E2E));
    art.fill(cx - 3, base_y + 1, 6, 1, Rgb::hex(0x2E1B24));
    art.fill(cx - 4, base_y, 2, 1, Rgb::hex(0x704838));
    art.fill(cx + 2, base_y, 2, 1, Rgb::hex(0x704838));
    if layout.big {
        for (dx, size) in [(-5, 2), (5, 2), (-2, 1), (3, 1)] {
            art.fill(cx + dx, base_y + 1, size, 1, Rgb::hex(0x454C72));
            art.fill(cx + dx, base_y + 1, 1, 1, Rgb::hex(0xFFB866));
        }
    }
    if layout.big {
        let frame = ((time * 8.0).floor() as i64).rem_euclid(3) as usize;
        art.sprite(&FIRE_FRAMES[frame], cx - 4, base_y - 6, 1, flame_color);
        paint_embers(art, cx, base_y, time);
    } else {
        let frame = ((time * 8.0).floor() as i64).rem_euclid(2) as usize;
        let rows: &[&str] = if frame == 0 {
            &MINI_FIRE
        } else {
            &["..r..", ".ror.", ".roy.", "royyr", ".ywy."]
        };
        art.sprite(rows, cx - 2, base_y - 4, 1, flame_color);
    }
}

fn flame_color(ch: char) -> Option<Rgb> {
    match ch {
        'r' => Some(Rgb::hex(0xFF5A3C)),
        'o' => Some(Rgb::hex(0xFF8A3D)),
        'y' => Some(Rgb::hex(0xFFC857)),
        'w' => Some(Rgb::hex(0xFFF3B0)),
        _ => None,
    }
}

fn paint_embers(art: &mut Art, cx: i32, base_y: i32, time: f64) {
    for index in 0..5 {
        let life = (time * 0.55 + f64::from(index) * 0.23).fract();
        let sway = (time * 2.2 + f64::from(index) * 1.9).sin() * 2.6;
        let ex = cx + sway.round() as i32;
        let ey = base_y - 7 - (life * 11.0).round() as i32;
        if ey > 0 {
            let color = if index % 2 == 0 {
                GOLD
            } else {
                Rgb::hex(0xFF9A4A)
            };
            art.px_blend(ex, ey, color, (1.0 - life) * 0.85);
        }
    }
}

struct HeroLook {
    body: Rgb,
    body_light: Rgb,
    body_dark: Rgb,
    tunic: Rgb,
    tunic_light: Rgb,
    tunic_dark: Rgb,
    hair: Rgb,
    accent: Rgb,
}

fn hero_look(palette: u8) -> HeroLook {
    let (body, hair, accent) = match palette % 6 {
        0 => (0xF3A8C8, 0x6C4AB6, 0x8FE3D1),
        1 => (0x8FE3D1, 0x7A4E9C, 0xFF9EC4),
        2 => (0xB8A7FF, 0x9A5A2E, 0x8FD8FF),
        3 => (0x8FD8FF, 0x4A3D9E, 0xFFD86B),
        4 => (0xFFB7C8, 0x3F5B8C, 0xFFE08A),
        _ => (0xFFD08A, 0x5A3E7A, 0x8FE3D1),
    };
    let body = Rgb::hex(body);
    let tunic = body.lerp(Rgb::hex(0x241D4A), 0.62);
    HeroLook {
        body,
        body_light: body.lerp(CREAM, 0.30),
        body_dark: body.lerp(Rgb::hex(0x2B1C5A), 0.36),
        tunic,
        tunic_light: tunic.lerp(CREAM, 0.28),
        tunic_dark: tunic.lerp(Rgb::hex(0x0D0A1E), 0.35),
        hair: Rgb::hex(hair),
        accent: Rgb::hex(accent),
    }
}

fn paint_hunter(art: &mut Art, layout: &SceneLayout, app: &App, time: f64) {
    let look = hero_look(app.game().character().palette);
    let cx = layout.hero_cx();
    let bob = if (time * 2.1).sin() > 0.6 { -1 } else { 0 };
    let blink = (time % 3.6) > 3.46;
    art.ellipse(
        cx,
        layout.feet_y,
        (layout.hero_w / 2 - 2).max(2),
        2,
        Rgb::hex(0x05030F),
        0.6,
    );
    art.circle(
        cx,
        layout.hero_cy(),
        (layout.hero_w / 2 + 2).max(4),
        look.body,
        0.09,
    );
    paint_scarf(art, layout, &look, time, bob);
    let map = |ch: char| -> Option<Rgb> {
        match ch {
            'o' => Some(OUTLINE),
            'h' => Some(look.hair),
            'l' => Some(look.body_light),
            's' => Some(SKIN),
            'e' => Some(if blink { SKIN_SHADE } else { EYE }),
            'w' => Some(if blink { SKIN_SHADE } else { WHITE }),
            'p' => Some(BLUSH),
            'm' => Some(MOUTH),
            'c' => Some(look.accent),
            'v' => Some(look.accent.shade(0.72)),
            'b' => Some(look.body),
            'd' => Some(look.body_dark),
            't' => Some(look.tunic),
            'u' => Some(look.tunic_light),
            'T' => Some(look.tunic_dark),
            'g' => Some(GOLD_TRIM),
            'B' => Some(BOOT),
            _ => None,
        }
    };
    if layout.big {
        art.sprite(&BIG_HERO_SPRITE, layout.hero_x, layout.hero_y + bob, 1, map);
    } else {
        art.sprite(
            &SMALL_HERO_SPRITE,
            layout.hero_x,
            layout.hero_y + bob,
            1,
            map,
        );
    }
}

fn paint_scarf(art: &mut Art, layout: &SceneLayout, look: &HeroLook, time: f64, bob: i32) {
    if layout.big {
        let base_x = layout.hero_x + 4;
        let base_y = layout.hero_y + 14 + bob;
        for step in 0..4 {
            let wave = (time * 3.0 + f64::from(step) * 0.85).sin() * 1.3;
            let x = base_x - step * 2 - 2;
            let y = base_y + wave.round() as i32 + step / 2;
            let color = if step >= 3 {
                look.accent.shade(0.62)
            } else if step == 1 {
                look.accent.shade(0.82)
            } else {
                look.accent
            };
            art.fill(x, y, 2, 1, color);
        }
    } else {
        let scarf_y = layout.hero_y + 7 + bob;
        for step in 0..3 {
            let wave = (time * 3.0 + f64::from(step) * 0.9).sin() * 1.4;
            let sx = layout.hero_x - (step + 1) + 1;
            let sy = scarf_y + wave.round() as i32 + step;
            art.fill(
                sx,
                sy,
                1,
                1,
                if step == 2 {
                    look.body_dark
                } else {
                    look.accent
                },
            );
        }
    }
}

fn paint_gear(art: &mut Art, layout: &SceneLayout, app: &App, time: f64) {
    let depot = app.game().depot();
    let size = if layout.big { 9 } else { 5 };
    let icon_dim = size;
    let rx = (layout.w / 2 - icon_dim / 2 - 1).max(3);
    let ry = (layout.hero_h / 3).max(2);
    let cx = layout.hero_cx();
    let cy = layout.hero_cy();
    let can_top = layout.hero_y > icon_dim;
    for slot in 0..3 {
        let Some(item) = depot.worn_item(slot) else {
            continue;
        };
        let (ix, iy) = gear_position(layout, slot, can_top, cx, cy, rx, ry, icon_dim, time);
        let rarity = item_art::rarity_color(item.rarity);
        let pulse = (time * 2.5 + slot as f64 * 1.4).sin() * 0.5 + 0.5;
        art.circle(ix, iy, icon_dim / 2 + 3, rarity, 0.08 + pulse * 0.05);
        art.circle(ix, iy, icon_dim / 2 + 1, rarity, 0.80);
        art.circle(ix, iy, icon_dim / 2, Rgb::hex(0x120E2A), 0.88);
        art.item(&item.appearance, item.kind, ix, iy, size);
        if pulse > 0.72 {
            art.sparkle(
                ix + icon_dim / 2,
                iy - icon_dim / 2,
                if slot % 2 == 0 { GOLD } else { rarity },
                1,
                (pulse - 0.5) * 1.4,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn gear_position(
    layout: &SceneLayout,
    slot: usize,
    can_top: bool,
    cx: i32,
    cy: i32,
    rx: i32,
    ry: i32,
    icon_dim: i32,
    time: f64,
) -> (i32, i32) {
    if slot == 1 && can_top {
        let x = cx + (time * 1.1).sin().round() as i32;
        let y = layout.hero_y - icon_dim / 2 - 1 + (time * 2.4).sin().round() as i32;
        return (x, y);
    }
    let base = match (slot, can_top) {
        (0, _) => -0.32,
        (1, false) => std::f64::consts::PI + 0.32,
        (2, true) => std::f64::consts::PI + 0.32,
        _ => 0.42,
    };
    let angle = base + (time * 1.2 + slot as f64 * 1.7).sin() * 0.16;
    let x = cx + (angle.cos() * f64::from(rx)).round() as i32;
    let y = cy + (angle.sin() * f64::from(ry)).round() as i32 - if can_top { 2 } else { 0 };
    (x, y)
}

fn paint_wisp(art: &mut Art, layout: &SceneLayout, time: f64) {
    let w = layout.w;
    let cx = if layout.big { 6 } else { 4 };
    let cy = (if layout.big { 5.0 } else { 2.0 } + (time * 1.8).sin() * 1.4).round() as i32;
    let cy = cy.max(1);
    if cy + 2 >= layout.h || cx + 8 > w {
        return;
    }
    let pulse = (time * 2.4).sin() * 0.5 + 0.5;
    art.circle(cx, cy, 3, MINT, 0.09 + pulse * 0.05);
    art.fill(cx, cy, 2, 2, MINT);
    art.fill(cx, cy, 1, 1, WHITE);
    for step in 0..3 {
        let tx = cx + 3 + step * 2 + ((time * 1.6 + f64::from(step)).sin() * 1.5).round() as i32;
        let ty = cy + 1 + step - ((time * 1.2 + f64::from(step) * 0.8).cos() * 1.5).round() as i32;
        let alpha = (1.0 - f64::from(step) / 4.0) * (0.3 + pulse * 0.5);
        if tx >= 0 && tx < w && ty >= 0 && ty < layout.h {
            art.px_blend(tx, ty, MINT, alpha);
        }
    }
}

const SLIME_SPRITE: [&str; 5] = [
    "..ooooo..",
    ".ocbbbbo.",
    "ocbebebbo",
    "obbbbbbdo",
    ".odddddo.",
];

fn paint_swarm(art: &mut Art, layout: &SceneLayout, time: f64) {
    let w = layout.w;
    let h = layout.h;
    let spots = [(w - 13, h - 5, 0.0, true), (w - 10, h - 1, 1.7, false)];
    for (x, base_y, phase, faded) in spots {
        if x < 1 || x > w - 10 {
            continue;
        }
        let bob = ((time * 2.1 + phase).sin() > 0.2) as i32;
        art.sprite(&SLIME_SPRITE, x, base_y - 5 + bob, 1, |ch| match ch {
            'o' => Some(Rgb::hex(0x0A1F2C)),
            'c' => Some(if faded {
                Rgb::hex(0x1E6668)
            } else {
                Rgb::hex(0x2F9A8E)
            }),
            'b' => Some(if faded {
                Rgb::hex(0x13404E)
            } else {
                Rgb::hex(0x1B5F6C)
            }),
            'd' => Some(Rgb::hex(0x0B2C3C)),
            'e' => Some(if faded {
                Rgb::hex(0xE8D08C)
            } else {
                Rgb::hex(0xFFF3B0)
            }),
            _ => None,
        });
    }
}

fn paint_foreground(art: &mut Art, layout: &SceneLayout) {
    let w = layout.w;
    let h = layout.h;
    let base = h - 1;
    let dark = Rgb::hex(0x070A1A);
    for index in 0..(w / 2).max(1) {
        let hash = hash2(index * 19 + 3, 733);
        if hash.is_multiple_of(3) {
            continue;
        }
        let x = index * 2 + (hash % 2) as i32;
        let height = 2 + (hash >> 7) % 3;
        let sway = ((hash >> 11) % 3) as i32 - 1;
        for step in 0..height as i32 {
            let px = (x + sway * step / 2).clamp(0, w - 1);
            let py = base - step;
            if py >= 0 {
                art.px_blend(px, py, dark, 0.9);
            }
        }
    }
}

fn gradient_at(stops: &[Rgb], t: f64) -> Rgb {
    if stops.is_empty() {
        return WHITE;
    }
    if stops.len() == 1 {
        return stops[0];
    }
    let scaled = t.clamp(0.0, 1.0) * (stops.len() as f64 - 1.0);
    let index = (scaled.floor() as usize).min(stops.len() - 2);
    stops[index].lerp(stops[index + 1], scaled - index as f64)
}

/// Draws into a logical pixel grid (1 unit = 1 cell wide, half a cell tall).
struct Art<'a> {
    px: &'a mut PixelCanvas,
    hs: i32,
}

impl<'a> Art<'a> {
    fn new(px: &'a mut PixelCanvas) -> Self {
        let hs = px.horizontal_scale();
        Self { px, hs }
    }

    fn w(&self) -> i32 {
        self.px.width() / self.hs
    }

    fn h(&self) -> i32 {
        self.px.height()
    }

    fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, color: Rgb) {
        if w <= 0 || h <= 0 {
            return;
        }
        self.px.fill_rect(x * self.hs, y, w * self.hs, h, color);
    }

    fn blend(&mut self, x: i32, y: i32, w: i32, h: i32, color: Rgb, amount: f64) {
        if w <= 0 || h <= 0 {
            return;
        }
        self.px
            .blend_rect(x * self.hs, y, w * self.hs, h, color, amount);
    }

    fn px_blend(&mut self, x: i32, y: i32, color: Rgb, amount: f64) {
        if amount > 0.0 {
            self.px.blend(x * self.hs, y, color, amount);
        }
    }

    fn circle(&mut self, cx: i32, cy: i32, radius: i32, color: Rgb, amount: f64) {
        if radius > 0 && amount > 0.0 {
            self.px
                .circle_blend(cx * self.hs, cy, radius, color, amount);
        }
    }

    fn ellipse(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, color: Rgb, amount: f64) {
        if rx > 0 && ry > 0 && amount > 0.0 {
            self.px
                .ellipse_blend(cx * self.hs, cy, rx * self.hs, ry, color, amount);
        }
    }

    fn sparkle(&mut self, cx: i32, cy: i32, color: Rgb, size: i32, amount: f64) {
        if amount > 0.0 {
            self.px.sparkle(cx * self.hs, cy, color, size, amount);
        }
    }

    fn sprite<F>(&mut self, rows: &[&str], x: i32, y: i32, scale: i32, map: F)
    where
        F: Fn(char) -> Option<Rgb>,
    {
        for (row, line) in rows.iter().enumerate() {
            for (col, ch) in line.chars().enumerate() {
                if let Some(color) = map(ch) {
                    self.fill(
                        x + col as i32 * scale,
                        y + row as i32 * scale,
                        scale,
                        scale,
                        color,
                    );
                }
            }
        }
    }

    fn item(&mut self, appearance: &Appearance, kind: ItemKind, cx: i32, cy: i32, size: i32) {
        let art = item_art::bitmap(appearance, kind, size);
        let left = cx - size / 2;
        let top = cy - size / 2;
        for (index, pixel) in art.into_iter().enumerate() {
            let Some(color) = pixel else {
                continue;
            };
            self.fill(
                left + index as i32 % size,
                top + index as i32 / size,
                1,
                1,
                color,
            );
        }
    }
}

/// Paint the miniature 4x3 Depot overview shown in the camp menu.
pub(crate) fn paint_depot_grid(px: &mut PixelCanvas, app: &App) {
    let mut art = Art::new(px);
    let depot = app.game().depot();
    let placeholder = Rgb::hex(0x181234);
    for slot in 0..(DEPOT_COLS * DEPOT_ROWS) {
        let col = (slot % DEPOT_COLS) as i32;
        let row = (slot / DEPOT_COLS) as i32;
        let sx = col * 6;
        let sy = row * 4;
        let worn = depot.worn_slot_of(slot).is_some();
        let item = depot.get(slot);
        let bg = match item {
            Some(entry) => item_art::rarity_color(entry.rarity).lerp(Rgb::hex(0x100C24), 0.78),
            None => placeholder,
        };
        art.fill(sx, sy, 5, 4, bg);
        if worn {
            art.fill(sx + 5, sy, 1, 4, GOLD);
        }
        match item {
            Some(entry) => art.item(&entry.appearance, entry.kind, sx + 2, sy + 2, 4),
            None => {
                art.fill(sx + 2, sy + 1, 1, 2, Rgb::hex(0x342A5E));
            }
        }
    }
}
