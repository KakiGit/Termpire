//! Nightfall Camp: the title screen and hunter camp.
//!
//! The layout is deliberately calm: one large animated pixel-art key scene on
//! the left, and a single clean command panel on the right with one obvious
//! primary action, secondary keys, stats, and a miniature Depot overview.

use crossterm::style::Color as C;

use crate::app::App;
use crate::game::items::{CharacterTrait, Stats};
use termforge::PixelMode;

use super::camp_art;
use super::item_art;
use super::pixel::{PixelCanvas, Rgb};
use super::{Canvas, clipped, colors_enabled, draw_panel};

const fn rgb(hex: u32) -> C {
    C::Rgb {
        r: ((hex >> 16) & 0xff) as u8,
        g: ((hex >> 8) & 0xff) as u8,
        b: (hex & 0xff) as u8,
    }
}

const BG: C = rgb(0x090617);
const FOOTER_BG: C = rgb(0x0C091C);
const SURFACE: C = rgb(0x110D26);
const BORDER: C = rgb(0x3A2E70);
const LINE: C = rgb(0x2B2354);
const INK: C = rgb(0xFFF6E8);
const MUTED: C = rgb(0xC3B5E3);
const DIM: C = rgb(0x8D7EB6);
const GOLD: C = rgb(0xFFD166);
const GOLD_BRIGHT: C = rgb(0xFFF0B8);
const GOLD_DARK: C = rgb(0xC8872A);
const GOLD_INK: C = rgb(0x25153A);
const PINK: C = rgb(0xFF8FBF);
const MINT: C = rgb(0x6FE7D2);
const SKY: C = rgb(0x7CC8FF);
const VIOLET: C = rgb(0xB69CFF);
const CORAL: C = rgb(0xFF8A8A);
const ORANGE: C = rgb(0xFFB26B);

const SCENE_BG: Rgb = Rgb::hex(0x060515);

pub(crate) fn draw_camp(canvas: &mut Canvas, app: &App, mode: PixelMode) {
    let w = canvas.width();
    let h = canvas.height();
    let color = colors_enabled();
    canvas.fill_rect(0, 0, w, h, ' ', INK, BG);
    if w >= 76 && h >= 20 {
        draw_full(canvas, app, mode, color);
    } else {
        draw_compact(canvas, app, mode, color);
    }
}

fn draw_full(canvas: &mut Canvas, app: &App, mode: PixelMode, color: bool) {
    let w = canvas.width();
    let h = canvas.height();
    let banner_h = if h >= 29 { 6 } else { 4 };
    draw_banner(canvas, app, banner_h, mode, color);
    let body_top = banner_h;
    let body_h = h - banner_h - 1;
    let left_x = 1;
    let left_w = (w * 48 / 100).clamp(36, 54);
    let right_x = left_x + left_w + 1;
    let right_w = (w - right_x - 1).max(20);
    draw_panel(
        canvas,
        left_x,
        body_top,
        left_w,
        body_h,
        SCENE_BG.color(),
        BORDER,
    );
    draw_scene(
        canvas,
        app,
        left_x + 1,
        body_top + 1,
        left_w - 2,
        body_h - 2,
        mode,
        color,
    );
    draw_menu_full(canvas, app, right_x, body_top, right_w, body_h, mode, color);
    draw_footer(canvas, h - 1, false);
}

fn draw_compact(canvas: &mut Canvas, app: &App, mode: PixelMode, color: bool) {
    let w = canvas.width();
    let h = canvas.height();
    draw_compact_header(canvas, app);
    let top = 1;
    let body_h = h - 2;
    let left_x = 1;
    let left_w = if w >= 64 {
        (w * 46 / 100).clamp(30, 36)
    } else {
        (w * 38 / 100).clamp(16, 26)
    };
    draw_panel(
        canvas,
        left_x,
        top,
        left_w,
        body_h,
        SCENE_BG.color(),
        BORDER,
    );
    draw_scene(
        canvas,
        app,
        left_x + 1,
        top + 1,
        left_w - 2,
        body_h - 2,
        mode,
        color,
    );
    let hunter = app.game().character();
    let label = format!(" {} ", hunter.trait_kind.label().to_uppercase());
    let label_w = label.chars().count() as i32;
    if label_w + 4 <= left_w {
        let lx = left_x + (left_w - label_w) / 2;
        let by = top + body_h - 1;
        let accent = trait_color(hunter.trait_kind);
        canvas.fill_rect(lx, by, label_w, 1, ' ', GOLD_INK, accent);
        canvas.text_on(lx, by, &label, GOLD_INK, accent, true);
    }
    let right_x = left_x + left_w + 1;
    let right_w = (w - right_x - 1).max(10);
    draw_menu_compact(canvas, app, right_x, top, right_w, body_h);
    draw_footer(canvas, h - 1, true);
}

#[allow(clippy::too_many_arguments)]
fn draw_scene(
    canvas: &mut Canvas,
    app: &App,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    mode: PixelMode,
    color: bool,
) {
    if w < 4 || h < 4 {
        return;
    }
    let mut pixels = PixelCanvas::for_cells(mode, w, h, SCENE_BG);
    camp_art::paint_hero_scene(&mut pixels, app);
    blit_scene(canvas, &pixels, x, y, mode, color);
}

fn draw_banner(canvas: &mut Canvas, app: &App, banner_h: i32, mode: PixelMode, color: bool) {
    if !color {
        draw_ascii_banner(canvas, app, banner_h);
        return;
    }
    let w = canvas.width();
    let grand = banner_h >= 6;
    let mut pixels = PixelCanvas::for_cells(mode, w, banner_h, SCENE_BG);
    camp_art::paint_banner(&mut pixels, app.anim_time, grand);
    blit_scene(canvas, &pixels, 0, 0, mode, true);
    if banner_h >= 4 {
        let subtitle = "N I G H T F A L L   S U R V I V A L";
        let st = (w - subtitle.chars().count() as i32) / 2;
        draw_gradient_keep_bg(
            canvas,
            st,
            banner_h - 1,
            subtitle,
            &[Rgb::hex(0xD8C7FF), Rgb::hex(0xFF9CC8)],
        );
    }
    let meta = format!("RUNS {} · WINS {}", app.game.runs(), app.game.victories());
    let mx = w - meta.chars().count() as i32 - 2;
    if mx > 0 {
        paint_text_keep_bg(canvas, mx, 0, &meta, PINK, true);
    }
}

fn draw_ascii_banner(canvas: &mut Canvas, app: &App, banner_h: i32) {
    let w = canvas.width();
    canvas.fill_rect(0, 0, w, banner_h, ' ', INK, BG);
    let title_y = (banner_h - 2) / 2;
    let title = "✦ T E R M P I R E ✦";
    canvas.center_on(0, w, title_y, title, GOLD, BG, true);
    let subtitle = "NIGHTFALL SURVIVAL";
    if banner_h >= 4 {
        canvas.center_on(0, w, title_y + 1, subtitle, MUTED, BG, true);
    }
    let meta = format!("RUNS {} · WINS {}", app.game.runs(), app.game.victories());
    let mx = w - meta.chars().count() as i32 - 1;
    if mx > title.chars().count() as i32 + 2 {
        canvas.text_on(mx, 0, &meta, PINK, BG, true);
    }
}

fn draw_compact_header(canvas: &mut Canvas, app: &App) {
    let w = canvas.width();
    let left = Rgb::hex(0x0E0A24);
    let right = Rgb::hex(0x23164A);
    for x in 0..w {
        let t = if w > 1 {
            x as f64 / f64::from(w - 1)
        } else {
            0.0
        };
        canvas.paint(x, 0, ' ', INK, left.lerp(right, t).color(), false);
    }
    draw_gradient_keep_bg(
        canvas,
        1,
        0,
        "✦ TERMPIRE",
        &[
            Rgb::hex(0xFFE08A),
            Rgb::hex(0xFF9E7A),
            Rgb::hex(0xFF8FBF),
            Rgb::hex(0xC4B5FF),
        ],
    );
    let meta = format!(
        "{} RUNS · {} WINS",
        app.game().runs(),
        app.game().victories()
    );
    let mx = (w - 1 - meta.chars().count() as i32).max(1);
    if mx > 13 {
        paint_text_keep_bg(canvas, mx, 0, &meta, PINK, true);
    }
}

// ---------------------------------------------------------------------------
// Right-hand command panel
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
fn draw_menu_full(
    canvas: &mut Canvas,
    app: &App,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    mode: PixelMode,
    color: bool,
) {
    draw_panel(canvas, x, y, w, h, SURFACE, BORDER);
    let ix = x + 2;
    let iy = y + 1;
    let iw = (w - 4).max(10);
    let interior = h - 2;
    let last_row = y + h - 2;

    draw_identity(canvas, app, ix, iy, iw);
    if interior >= 5 {
        let label = if iw >= 38 {
            "▶  ENTER THE DELVE   [Enter]"
        } else {
            "▶ ENTER THE DELVE"
        };
        draw_button(canvas, ix, iy + 2, iw, app.anim_time, label);
    }
    if interior >= 7 {
        draw_actions(canvas, ix, iy + 6, iw, false, SURFACE);
    }
    if interior >= 12 {
        draw_section(canvas, ix, iy + 8, iw, "STATS", None, SURFACE);
        draw_stats(canvas, app, ix, iy + 9, iw, SURFACE);
    }
    if interior >= 21 && iw >= 38 {
        draw_depot_section(canvas, app, ix, iy + 13, iw, mode, color);
    } else if interior >= 16 {
        draw_depot_line(canvas, app, ix, iy + 13, iw, SURFACE);
    }
    if interior >= 14 {
        draw_message_line(canvas, app, ix, last_row, iw, SURFACE);
    }
}

fn draw_identity(canvas: &mut Canvas, app: &App, x: i32, y: i32, w: i32) {
    let hunter = app.game().character();
    canvas.text_on(x, y, "YOUR HUNTER", MUTED, SURFACE, true);
    let label = format!(" {} ", hunter.trait_kind.label().to_uppercase());
    let lw = label.chars().count() as i32;
    let lx = x + w - lw;
    let accent = trait_color(hunter.trait_kind);
    canvas.fill_rect(lx, y, lw, 1, ' ', GOLD_INK, accent);
    canvas.text_on(lx, y, &label, GOLD_INK, accent, true);
    canvas.text_on(x, y + 1, trait_bonus(hunter.trait_kind), INK, SURFACE, true);
}

fn draw_button(canvas: &mut Canvas, x: i32, y: i32, w: i32, time: f64, label: &str) {
    if w < 8 {
        return;
    }
    canvas.fill_rect(x, y, w, 1, ' ', GOLD_INK, GOLD_BRIGHT);
    canvas.fill_rect(x, y + 1, w, 1, ' ', GOLD_INK, GOLD);
    canvas.fill_rect(x, y + 2, w, 1, ' ', GOLD_DARK, GOLD_DARK);
    let len = label.chars().count() as i32;
    let rel_tx = ((w - len) / 2).max(1);
    let tx = x + rel_tx;
    canvas.text_on(tx, y + 1, label, GOLD_INK, GOLD, true);
    if w >= len + 8 {
        let pulse = (time * 2.6).sin() * 0.5 + 0.5;
        let spark = if pulse > 0.5 { GOLD_BRIGHT } else { GOLD_DARK };
        canvas.paint(x + 1, y + 1, '✦', spark, GOLD, true);
        canvas.paint(x + w - 2, y + 1, '✦', spark, GOLD, true);
    }
    let span = f64::from((w - 4).max(1));
    let sweep = ((time * 0.45).rem_euclid(1.0) * span) as i32 + 2;
    if sweep > 1 && sweep < w - 2 && (sweep < rel_tx || sweep >= rel_tx + len) {
        canvas.paint(x + sweep, y + 1, '✦', GOLD_BRIGHT, GOLD, true);
    }
}

fn draw_actions(canvas: &mut Canvas, x: i32, y: i32, max_w: i32, compact: bool, bg: C) -> i32 {
    let items: &[(&str, &str)] = if compact && max_w < 31 {
        &[("[D]", "Depot"), ("[N]", "New"), ("[C]", "Codex")]
    } else {
        &[
            ("[D]", "Depot"),
            ("[N]", "New Hero"),
            ("[H]", "Help"),
            ("[C]", "Codex"),
        ]
    };
    let seg_total: i32 = items
        .iter()
        .map(|(key, label)| key.chars().count() as i32 + 1 + label.chars().count() as i32)
        .sum();
    let gap = if seg_total + 2 * (items.len() as i32 - 1) <= max_w {
        2
    } else {
        1
    };
    let mut cx = x;
    let end = x + max_w;
    for (index, (key, label)) in items.iter().enumerate() {
        if index > 0 {
            cx += gap;
        }
        let seg_w = key.chars().count() as i32 + 1 + label.chars().count() as i32;
        if cx + seg_w > end {
            break;
        }
        canvas.text_on(cx, y, key, GOLD, bg, true);
        let after_key = cx + key.chars().count() as i32;
        canvas.text_on(after_key, y, " ", INK, bg, false);
        canvas.text_on(after_key + 1, y, label, INK, bg, false);
        cx += seg_w;
    }
    cx - x
}

fn draw_section(
    canvas: &mut Canvas,
    x: i32,
    y: i32,
    w: i32,
    label: &str,
    right: Option<&str>,
    bg: C,
) {
    canvas.text_on(x, y, label, PINK, bg, true);
    let lw = label.chars().count() as i32;
    let right_w = right.map_or(0, |text| text.chars().count() as i32);
    let line_start = x + lw + 1;
    let line_end = x + w - if right.is_some() { right_w + 1 } else { 0 };
    for pos in line_start..line_end {
        canvas.paint(pos, y, '─', LINE, bg, false);
    }
    if let Some(text) = right {
        canvas.text_on(x + w - right_w, y, text, DIM, bg, false);
    }
}

fn draw_stats(canvas: &mut Canvas, app: &App, x: i32, y: i32, w: i32, bg: C) {
    let stats = app.game().battle_stats();
    let left = left_stats(stats);
    let right = right_stats(stats);
    let half = w / 2;
    let right_x = x + w - half;
    let bar_w = (half - 9).clamp(3, 10);
    for row in 0..3 {
        let (label, value, max, color) = left[row];
        draw_stat_line(
            canvas,
            x,
            y + row as i32,
            label,
            value,
            max,
            color,
            bar_w,
            bg,
        );
        let (label, value, max, color) = right[row];
        draw_stat_line(
            canvas,
            right_x,
            y + row as i32,
            label,
            value,
            max,
            color,
            bar_w,
            bg,
        );
    }
}

fn left_stats(stats: Stats) -> [(&'static str, i32, i32, C); 3] {
    [
        ("ATK", stats.attack, 16, CORAL),
        ("HP", stats.health, 60, MINT),
        ("CRIT", stats.crit, 35, VIOLET),
    ]
}

fn right_stats(stats: Stats) -> [(&'static str, i32, i32, C); 3] {
    [
        ("DEF", stats.defense, 12, SKY),
        ("SPD", stats.speed, 50, GOLD),
        ("HASTE", stats.haste, 35, ORANGE),
    ]
}

#[allow(clippy::too_many_arguments)]
fn draw_stat_line(
    canvas: &mut Canvas,
    x: i32,
    y: i32,
    label: &str,
    value: i32,
    max: i32,
    color: C,
    bar_w: i32,
    bg: C,
) {
    canvas.text_on(x, y, label, MUTED, bg, false);
    canvas.text_on(x + 6, y, &format!("{value:>2}"), INK, bg, true);
    let bar_x = x + 9;
    let ratio = (f64::from(value.max(0)) / f64::from(max.max(1))).clamp(0.0, 1.0);
    let filled = ((ratio * f64::from(bar_w)).round() as i32).clamp(0, bar_w);
    for offset in 0..bar_w {
        let (ch, fg) = if offset < filled {
            ('█', color)
        } else {
            ('░', LINE)
        };
        canvas.paint(bar_x + offset, y, ch, fg, bg, false);
    }
}

fn draw_depot_line(canvas: &mut Canvas, app: &App, x: i32, y: i32, w: i32, bg: C) {
    let depot = app.game().depot();
    let right = format!(
        "{}/12 GEAR · {}/3 WORN",
        depot.item_count(),
        worn_count(app)
    );
    draw_section(canvas, x, y, w, "DEPOT", Some(&right), bg);
}

fn draw_depot_section(
    canvas: &mut Canvas,
    app: &App,
    x: i32,
    y: i32,
    w: i32,
    mode: PixelMode,
    color: bool,
) {
    let depot = app.game().depot();
    let right = format!(
        "{}/12 GEAR · {}/3 WORN",
        depot.item_count(),
        worn_count(app)
    );
    draw_section(canvas, x, y, w, "DEPOT", Some(&right), SURFACE);
    let grid_y = y + 1;
    let mut pixels = PixelCanvas::for_cells(mode, 24, 6, Rgb::hex(0x110D26));
    camp_art::paint_depot_grid(&mut pixels, app);
    blit_scene(canvas, &pixels, x, grid_y, mode, color);
    let info_x = x + 26;
    let info_w = (w - 26).max(1);
    for slot in 0..3 {
        let row = grid_y + slot as i32;
        if let Some(item) = depot.worn_item(slot) {
            let rarity = item_art::rarity_color(item.rarity).color();
            canvas.text_on(info_x, row, "●", rarity, SURFACE, true);
            let name = clipped(&item.name, info_w.saturating_sub(2).max(1) as usize);
            canvas.text_on(info_x + 2, row, &name, INK, SURFACE, false);
        } else {
            canvas.text_on(info_x, row, "· empty", DIM, SURFACE, false);
        }
    }
    if info_w >= 8 {
        let hint = clipped("Auras: neighbours", info_w as usize);
        canvas.text_on(info_x, grid_y + 5, &hint, DIM, SURFACE, false);
    }
}

fn draw_message_line(canvas: &mut Canvas, app: &App, x: i32, y: i32, w: i32, bg: C) {
    let (text, fg, bold) = if let Some(message) = app.recent_message() {
        (format!("✦ {message}"), GOLD, true)
    } else {
        (
            "WASD / Arrows / Click to move · gear auto-fires".to_string(),
            DIM,
            false,
        )
    };
    let line = clipped(&text, w as usize);
    canvas.text_on(x, y, &line, fg, bg, bold);
}

// ---------------------------------------------------------------------------
// Compact layout
// ---------------------------------------------------------------------------

fn draw_menu_compact(canvas: &mut Canvas, app: &App, x: i32, y: i32, w: i32, h: i32) {
    let bottom = y + h - 1;
    let mut ry = y;
    if ry <= bottom {
        canvas.text_on(x, ry, "⚔ THE DELVE", GOLD, BG, true);
        ry += 1;
    }
    if ry <= bottom {
        let pitch = if w >= 34 {
            "Survive 30 min. Gear auto-fires."
        } else {
            "Survive 30 min. Auto-fire."
        };
        canvas.text_on(x, ry, &clipped(pitch, w as usize), MUTED, BG, false);
        ry += 1;
    }
    if ry + 2 <= bottom {
        let label = if w >= 27 {
            "▶ ENTER THE DELVE · [Enter]"
        } else {
            "▶ ENTER THE DELVE"
        };
        draw_button(canvas, x, ry, w, app.anim_time, label);
        ry += 4;
    }
    if ry <= bottom {
        draw_actions(canvas, x, ry, w, true, BG);
        ry += 1;
    }
    let bars_fit = w >= 30 && bottom - ry >= 8;
    if bars_fit {
        ry += 1;
        draw_section(canvas, x, ry, w, "STATS", None, BG);
        ry += 1;
        draw_stats(canvas, app, x, ry, w, BG);
        ry += 3;
        if bottom - ry >= 2 {
            ry += 1;
            draw_depot_line(canvas, app, x, ry, w, BG);
        }
    } else if bottom - ry >= 3 {
        ry += 1;
        draw_compact_stats(canvas, app, x, ry, w);
    }
    if bottom >= y + 9 {
        draw_message_line(canvas, app, x, bottom, w, BG);
    }
}

fn draw_compact_stats(canvas: &mut Canvas, app: &App, x: i32, y: i32, w: i32) {
    let stats = app.game().battle_stats();
    let line1 = format!(
        "ATK {}  DEF {}  HP {}  SPD {}",
        stats.attack, stats.defense, stats.health, stats.speed
    );
    let line2 = format!(
        "CRIT {}  HASTE {}  Gear {}/3",
        stats.crit,
        stats.haste,
        worn_count(app)
    );
    canvas.text_on(x, y, &clipped(&line1, w as usize), INK, BG, true);
    if y + 1 < canvas.height() {
        canvas.text_on(x, y + 1, &clipped(&line2, w as usize), MUTED, BG, false);
    }
}

// ---------------------------------------------------------------------------
// Shared chrome
// ---------------------------------------------------------------------------

fn draw_footer(canvas: &mut Canvas, y: i32, compact: bool) {
    let w = canvas.width();
    canvas.fill_rect(0, y, w, 1, ' ', MUTED, FOOTER_BG);
    let full_segments: &[(&str, &str)] = &[
        ("[Enter]", "Delve"),
        ("[D]", "Depot"),
        ("[C]", "Codex"),
        ("[H]", "Help"),
        ("[S]", "Save"),
        ("[Q]", "Quit"),
    ];
    let short_segments: &[(&str, &str)] = &[
        ("[Enter]", "Delve"),
        ("[D]", "Depot"),
        ("[C]", "Codex"),
        ("[Q]", "Quit"),
    ];
    let segments = if compact || footer_width(full_segments) > w - 2 {
        short_segments
    } else {
        full_segments
    };
    let total = footer_width(segments);
    let mut cx = ((w - total) / 2).max(1);
    for (index, (key, label)) in segments.iter().enumerate() {
        if index > 0 {
            canvas.text_on(cx, y, " · ", DIM, FOOTER_BG, false);
            cx += 3;
        }
        canvas.text_on(cx, y, key, GOLD, FOOTER_BG, true);
        cx += key.chars().count() as i32;
        canvas.text_on(cx, y, " ", INK, FOOTER_BG, false);
        cx += 1;
        canvas.text_on(cx, y, label, MUTED, FOOTER_BG, false);
        cx += label.chars().count() as i32;
    }
}

fn footer_width(segments: &[(&str, &str)]) -> i32 {
    let items: i32 = segments
        .iter()
        .map(|(key, label)| key.chars().count() as i32 + 1 + label.chars().count() as i32)
        .sum();
    items + 3 * (segments.len() as i32 - 1).max(0)
}

fn trait_color(kind: CharacterTrait) -> C {
    match kind {
        CharacterTrait::Brave => CORAL,
        CharacterTrait::Sturdy => SKY,
        CharacterTrait::Swift => MINT,
        CharacterTrait::Clever => VIOLET,
    }
}

fn trait_bonus(kind: CharacterTrait) -> &'static str {
    match kind {
        CharacterTrait::Brave => "+2 ATK",
        CharacterTrait::Sturdy => "+1 DEF · +4 HP",
        CharacterTrait::Swift => "+15 SPD",
        CharacterTrait::Clever => "+10 CRIT",
    }
}

fn worn_count(app: &App) -> usize {
    app.game()
        .depot()
        .worn
        .iter()
        .filter(|slot| slot.is_some())
        .count()
}

fn blit_scene(
    canvas: &mut Canvas,
    pixels: &PixelCanvas,
    x: i32,
    y: i32,
    mode: PixelMode,
    color: bool,
) {
    if color {
        pixels.blit_mode(canvas, x, y, mode);
    } else {
        pixels.blit_mono(canvas, x, y);
    }
}

fn draw_gradient_keep_bg(canvas: &mut Canvas, x: i32, y: i32, text: &str, stops: &[Rgb]) {
    let count = text.chars().count().max(1);
    for (index, ch) in text.chars().enumerate() {
        let t = if count <= 1 {
            0.0
        } else {
            index as f64 / f64::from(count as u32 - 1)
        };
        let color = gradient_at(stops, t);
        paint_char_keep_bg(canvas, x + index as i32, y, ch, color.color(), true);
    }
}

fn gradient_at(stops: &[Rgb], t: f64) -> Rgb {
    if stops.len() == 1 {
        return stops[0];
    }
    let scaled = t.clamp(0.0, 1.0) * (stops.len() as f64 - 1.0);
    let index = (scaled.floor() as usize).min(stops.len() - 2);
    stops[index].lerp(stops[index + 1], scaled - index as f64)
}

fn paint_text_keep_bg(canvas: &mut Canvas, x: i32, y: i32, text: &str, fg: C, bold: bool) {
    for (index, ch) in text.chars().enumerate() {
        paint_char_keep_bg(canvas, x + index as i32, y, ch, fg, bold);
    }
}

fn paint_char_keep_bg(canvas: &mut Canvas, x: i32, y: i32, ch: char, fg: C, bold: bool) {
    let bg = canvas.get(x, y).map_or(BG, |cell| cell.bg);
    canvas.paint(x, y, ch, fg, bg, bold);
}
