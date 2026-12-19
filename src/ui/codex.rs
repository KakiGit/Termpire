//! Codex screen: Bestiary, Achievements, Unlocks, and lifetime hunter stats.

use crossterm::style::Color as C;

use crate::app::{App, CodexTab};
use crate::game::enemies::{EnemyKind, first_wave};
use crate::game::progression::{
    ACHIEVEMENT_COUNT, Achievement, Profile, UNLOCK_COUNT, Unlock, format_duration,
};
use termforge::PixelMode;

use super::enemy_art::{self, EnemyRank, SpriteSurface};
use super::pixel::{PixelCanvas, Rgb};
use super::{Canvas, clipped, colors_enabled};

const fn rgb(hex: u32) -> C {
    C::Rgb {
        r: ((hex >> 16) & 0xff) as u8,
        g: ((hex >> 8) & 0xff) as u8,
        b: (hex & 0xff) as u8,
    }
}

const BG: C = rgb(0x090617);
const HEADER_BG: C = rgb(0x1C1338);
const CARD: C = rgb(0x16112C);
const CARD_LOCKED: C = rgb(0x0E0B1E);
const BORDER: C = rgb(0x3A2E70);
const INK: C = rgb(0xFFF6E8);
const MUTED: C = rgb(0xC3B5E3);
const DIM: C = rgb(0x8D7EB6);
const GOLD: C = rgb(0xFFD166);
const GOLD_INK: C = rgb(0x1D1333);
const PINK: C = rgb(0xFF8FBF);
const MINT: C = rgb(0x6FE7D2);

pub(crate) fn draw_codex(canvas: &mut Canvas, app: &App, mode: PixelMode) {
    let w = canvas.width();
    let h = canvas.height();
    canvas.fill_rect(0, 0, w, h, ' ', INK, BG);
    canvas.fill_rect(0, 0, w, 1, ' ', GOLD, HEADER_BG);
    canvas.text_on(1, 0, "✦ TERMPIRE · CODEX", GOLD, HEADER_BG, true);
    let profile = app.game().profile();
    let full = w >= 80 && h >= 29;
    if full {
        draw_full(canvas, app, profile, w, h, mode);
    } else {
        draw_compact(canvas, app, profile, w, h);
    }
}

fn draw_tabs(canvas: &mut Canvas, app: &App, y: i32, compact: bool) {
    let labels: &[(&str, &str, CodexTab)] = if compact {
        &[
            ("1", "BESTIARY", CodexTab::Bestiary),
            ("2", "FEATS", CodexTab::Achievements),
            ("3", "UNLOCKS", CodexTab::Unlocks),
        ]
    } else {
        &[
            ("1", "BESTIARY", CodexTab::Bestiary),
            ("2", "ACHIEVEMENTS", CodexTab::Achievements),
            ("3", "UNLOCKS", CodexTab::Unlocks),
        ]
    };
    let mut x = 1;
    for (key, label, tab) in labels {
        let selected = app.codex_tab == *tab;
        let text = format!(" {key} {label} ");
        let (fg, bg) = if selected {
            (GOLD_INK, GOLD)
        } else {
            (MUTED, rgb(0x1B1538))
        };
        let text = clipped(&text, (canvas.width() - x).max(1) as usize);
        let len = text.chars().count() as i32;
        canvas.fill_rect(x, y, len, 1, ' ', fg, bg);
        canvas.text_on(x, y, &text, fg, bg, selected);
        x += len + 1;
    }
}

fn draw_full(canvas: &mut Canvas, app: &App, profile: &Profile, w: i32, h: i32, mode: PixelMode) {
    let back = "1-3 / ←→ tabs   ·   C / Esc back";
    let bx = (w - 1 - back.chars().count() as i32).max(1);
    if bx > 22 {
        canvas.text_on(bx, 0, back, MUTED, HEADER_BG, false);
    }
    let stats = format!(
        "RUNS {}  ·  WINS {}  ·  BEST {}  ·  DEEPEST WAVE {}/10  ·  BOSSES {}  ·  KILLS {}  ·  LOOT {}",
        profile.runs,
        profile.victories,
        format_duration(f64::from(profile.best_time)),
        profile.best_wave,
        profile.bosses_killed,
        profile.total_kills,
        profile.total_loot
    );
    canvas.text_on(
        2,
        1,
        &clipped(&stats, (w - 4).max(1) as usize),
        MUTED,
        BG,
        true,
    );
    draw_tabs(canvas, app, 2, false);
    let summary = format!(
        "Encounters {}/10  ·  Feats {}/{}  ·  Unlocks {}/{}",
        profile.encountered_count(),
        profile.earned_achievements(),
        ACHIEVEMENT_COUNT,
        profile.unlocked_count(),
        UNLOCK_COUNT
    );
    let sx = (w - 2 - summary.chars().count() as i32).max(1);
    if sx > 44 {
        canvas.text_on(sx, 2, &summary, DIM, BG, false);
    }
    match app.codex_tab {
        CodexTab::Bestiary => draw_bestiary_full(canvas, profile, w, h, mode),
        CodexTab::Achievements => draw_achievements_full(canvas, profile, w),
        CodexTab::Unlocks => draw_unlocks_full(canvas, profile, w),
    }
}

fn draw_bestiary_full(canvas: &mut Canvas, profile: &Profile, w: i32, h: i32, mode: PixelMode) {
    let color = colors_enabled();
    let col_w = (w - 3) / 2;
    for (index, kind) in EnemyKind::ALL.into_iter().enumerate() {
        let col = index % 2;
        let row = index / 2;
        let x = 1 + col as i32 * (col_w + 1);
        let y = 4 + row as i32 * 5;
        if y + 4 > h - 1 {
            break;
        }
        draw_bestiary_card(canvas, profile, kind, x, y, col_w, mode, color);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_bestiary_card(
    canvas: &mut Canvas,
    profile: &Profile,
    kind: EnemyKind,
    x: i32,
    y: i32,
    width: i32,
    mode: PixelMode,
    color: bool,
) {
    let seen = profile.has_encountered(kind);
    let bg = if seen { CARD } else { CARD_LOCKED };
    let accent = if seen { GOLD } else { BORDER };
    canvas.fill_rect(x, y, width, 4, ' ', INK, bg);
    canvas.fill_rect(x, y, 1, 4, ' ', accent, accent);
    draw_enemy_preview(canvas, kind, seen, x + 2, y, mode, color);

    let text_x = x + 11;
    let text_w = (width - 13).max(1) as usize;
    let (name, name_color) = if seen {
        (kind.name().to_string(), GOLD)
    } else {
        ("? ? ?".to_string(), DIM)
    };
    canvas.text_on(text_x, y, &clipped(&name, text_w), name_color, bg, true);
    let status = if seen { "SEEN" } else { "LOCKED" };
    let status_x = x + width - 2 - status.chars().count() as i32;
    canvas.text_on(
        status_x,
        y,
        status,
        if seen { MINT } else { DIM },
        bg,
        false,
    );

    let role = if seen {
        format!("{} · {}", kind.role(), kind.behavior_label())
    } else {
        "Undiscovered archetype".to_string()
    };
    canvas.text_on(
        text_x,
        y + 1,
        &clipped(&role, text_w),
        if seen { INK } else { DIM },
        bg,
        false,
    );

    let profile_stats = kind.profile();
    let detail = if seen {
        format!(
            "HP {:.0}  SPD {:.1}  DMG {:.1}  XP {}",
            profile_stats.hp, profile_stats.speed, profile_stats.damage, profile_stats.xp
        )
    } else {
        format!("Roams from Wave {}", first_wave(kind))
    };
    canvas.text_on(
        text_x,
        y + 2,
        &clipped(&detail, text_w),
        if seen { MUTED } else { DIM },
        bg,
        false,
    );
    let lore = if seen {
        kind.lore()
    } else {
        "Encounter in the Nightfall Delve to unlock."
    };
    canvas.text_on(
        x + 2,
        y + 3,
        &clipped(lore, (width - 4).max(1) as usize),
        if seen { MUTED } else { DIM },
        bg,
        false,
    );
}

fn draw_enemy_preview(
    canvas: &mut Canvas,
    kind: EnemyKind,
    unlocked: bool,
    x: i32,
    y: i32,
    mode: PixelMode,
    color: bool,
) {
    let bg = Rgb::hex(0x16112C);
    let mut pixels = PixelCanvas::for_cells(mode, 8, 3, bg);
    {
        let hs = pixels.horizontal_scale();
        let mut sprite = PreviewSprite {
            pixels: &mut pixels,
            hs,
            ox: 4.0,
            oy: 3.0,
            unit: 0.24,
        };
        enemy_art::draw_enemy(&mut sprite, kind, EnemyRank::Normal, 0.0, 0.0, 0.0);
    }
    if !unlocked {
        silhouette(&mut pixels, bg);
    }
    if color {
        pixels.blit_mode(canvas, x, y, mode);
    } else {
        pixels.blit_mono(canvas, x, y);
    }
}

fn silhouette(pixels: &mut PixelCanvas, bg: Rgb) {
    let dark = Rgb::hex(0x2E2456);
    for py in 0..pixels.height() {
        for px in 0..pixels.width() {
            let Some(color) = pixels.get(px, py) else {
                continue;
            };
            let diff = (i32::from(color.r) - i32::from(bg.r))
                .abs()
                .max((i32::from(color.g) - i32::from(bg.g)).abs())
                .max((i32::from(color.b) - i32::from(bg.b)).abs());
            if diff > 14 {
                pixels.set(px, py, dark);
            }
        }
    }
}

struct PreviewSprite<'a> {
    pixels: &'a mut PixelCanvas,
    hs: i32,
    ox: f64,
    oy: f64,
    unit: f64,
}

impl PreviewSprite<'_> {
    fn rect_pixels(&self, x: f64, y: f64, w: f64, h: f64) -> (i32, i32, i32, i32) {
        let x0 = ((self.ox + x * self.unit) * f64::from(self.hs)).round() as i32;
        let y0 = (self.oy + y * self.unit).round() as i32;
        let w0 = ((w * self.unit * f64::from(self.hs)).round() as i32).max(1);
        let h0 = ((h * self.unit).round() as i32).max(1);
        (x0, y0, w0, h0)
    }
}

impl SpriteSurface for PreviewSprite<'_> {
    fn fill_rect(&mut self, x: f64, y: f64, w: f64, h: f64, color: Rgb) {
        let (x0, y0, w0, h0) = self.rect_pixels(x, y, w, h);
        self.pixels.fill_rect(x0, y0, w0, h0, color);
    }

    fn blend_rect(&mut self, x: f64, y: f64, w: f64, h: f64, color: Rgb, alpha: f64) {
        let (x0, y0, w0, h0) = self.rect_pixels(x, y, w, h);
        self.pixels.blend_rect(x0, y0, w0, h0, color, alpha);
    }

    fn fill_ellipse(&mut self, cx: f64, cy: f64, rx: f64, ry: f64, color: Rgb) {
        self.blend_ellipse(cx, cy, rx, ry, color, 1.0);
    }

    fn blend_ellipse(&mut self, cx: f64, cy: f64, rx: f64, ry: f64, color: Rgb, alpha: f64) {
        let px = ((self.ox + cx * self.unit) * f64::from(self.hs)).round() as i32;
        let py = (self.oy + cy * self.unit).round() as i32;
        let prx = ((rx * self.unit * f64::from(self.hs)).round() as i32).max(1);
        let pry = ((ry * self.unit).round() as i32).max(1);
        self.pixels.ellipse_blend(px, py, prx, pry, color, alpha);
    }

    fn point(&mut self, x: f64, y: f64, size: f64, color: Rgb) {
        self.fill_rect(x - size * 0.5, y - size * 0.5, size, size, color);
    }
}

fn draw_achievements_full(canvas: &mut Canvas, profile: &Profile, w: i32) {
    let col_w = (w - 3) / 2;
    for (index, achievement) in Achievement::ALL.into_iter().enumerate() {
        let col = index / 7;
        let row = index % 7;
        let x = 1 + col as i32 * (col_w + 1);
        let y = 4 + row as i32 * 3;
        let earned = profile.has_achievement(achievement);
        let bg = if earned { CARD } else { CARD_LOCKED };
        canvas.fill_rect(x, y, col_w, 3, ' ', INK, bg);
        canvas.fill_rect(
            x,
            y,
            1,
            3,
            ' ',
            if earned { GOLD } else { BORDER },
            if earned { GOLD } else { BORDER },
        );
        let mark = if earned { "✦" } else { "·" };
        canvas.text_on(x + 2, y, mark, if earned { GOLD } else { DIM }, bg, true);
        canvas.text_on(
            x + 4,
            y,
            &clipped(achievement.title(), (col_w - 16).max(1) as usize),
            if earned { INK } else { MUTED },
            bg,
            earned,
        );
        let progress = achievement.progress(profile);
        let count = format!("{progress}/{}", achievement.target());
        let cx = x + col_w - 2 - count.chars().count() as i32;
        canvas.text_on(cx, y, &count, if earned { MINT } else { DIM }, bg, false);
        canvas.text_on(
            x + 4,
            y + 1,
            &clipped(achievement.description(), (col_w - 6).max(1) as usize),
            MUTED,
            bg,
            false,
        );
        let bar_x = x + 4;
        let bar_w = (col_w - 8).clamp(4, 22);
        let ratio = if achievement.target() == 0 {
            0.0
        } else {
            (progress as f64 / achievement.target() as f64).clamp(0.0, 1.0)
        };
        let filled = ((ratio * f64::from(bar_w)).round() as i32).clamp(0, bar_w);
        for offset in 0..bar_w {
            let (ch, color) = if offset < filled {
                ('█', if earned { GOLD } else { PINK })
            } else {
                ('░', rgb(0x4A3C86))
            };
            canvas.paint(bar_x + offset, y + 2, ch, color, bg, false);
        }
    }
}

fn draw_unlocks_full(canvas: &mut Canvas, profile: &Profile, w: i32) {
    let card_w = w - 4;
    for (index, unlock) in Unlock::ALL.into_iter().enumerate() {
        let y = 4 + index as i32 * 4;
        let unlocked = profile.has_unlock(unlock);
        let bg = if unlocked { CARD } else { CARD_LOCKED };
        let accent = if unlocked { MINT } else { BORDER };
        canvas.fill_rect(2, y, card_w, 3, ' ', INK, bg);
        canvas.fill_rect(2, y, 1, 3, ' ', accent, accent);
        canvas.text_on(
            4,
            y,
            if unlocked { "✦" } else { "·" },
            if unlocked { MINT } else { DIM },
            bg,
            true,
        );
        canvas.text_on(
            6,
            y,
            unlock.title(),
            if unlocked { INK } else { MUTED },
            bg,
            true,
        );
        let status = if unlocked { "UNLOCKED" } else { "LOCKED" };
        let sx = 2 + card_w - 2 - status.chars().count() as i32;
        canvas.text_on(sx, y, status, if unlocked { MINT } else { DIM }, bg, false);
        canvas.text_on(
            6,
            y + 1,
            unlock.effect(),
            if unlocked { GOLD } else { MUTED },
            bg,
            unlocked,
        );
        let requirement = if unlocked {
            format!("Earned — {}", unlock.requirement())
        } else {
            format!("Requirement — {}", unlock.requirement())
        };
        canvas.text_on(
            6,
            y + 2,
            &clipped(&requirement, (card_w - 8).max(1) as usize),
            DIM,
            bg,
            false,
        );
    }
}

fn draw_compact(canvas: &mut Canvas, app: &App, profile: &Profile, w: i32, h: i32) {
    let back = "1-3 tabs · Esc back";
    let bx = (w - 1 - back.chars().count() as i32).max(1);
    if bx > 16 {
        canvas.text_on(bx, 0, back, MUTED, HEADER_BG, false);
    }
    let summary = format!(
        "SEEN {}/10 · FEATS {}/{} · UNLOCK {}",
        profile.encountered_count(),
        profile.earned_achievements(),
        ACHIEVEMENT_COUNT,
        profile.unlocked_count(),
    );
    canvas.text_on(
        2,
        1,
        &clipped(&summary, (w - 4).max(1) as usize),
        MUTED,
        BG,
        true,
    );
    draw_tabs(canvas, app, 2, true);
    let top = 3;
    let rows = (h - 1 - top).max(1) as usize;
    let inner = (w - 4).max(1) as usize;
    match app.codex_tab {
        CodexTab::Bestiary => {
            for (index, kind) in EnemyKind::ALL.into_iter().enumerate() {
                if index >= rows {
                    break;
                }
                let seen = profile.has_encountered(kind);
                let y = top + index as i32;
                let mark = if seen { "✦" } else { "·" };
                canvas.text_on(2, y, mark, if seen { GOLD } else { DIM }, BG, false);
                let text = if seen {
                    format!(
                        "{} — {} ({})",
                        kind.name(),
                        kind.role(),
                        kind.behavior_label()
                    )
                } else {
                    format!("??? — Roams from Wave {}", first_wave(kind))
                };
                canvas.text_on(
                    4,
                    y,
                    &clipped(&text, inner.saturating_sub(2)),
                    if seen { INK } else { DIM },
                    BG,
                    seen,
                );
            }
        }
        CodexTab::Achievements => {
            let col_w = (w - 2) / 2;
            for (index, achievement) in Achievement::ALL.into_iter().enumerate() {
                let col = index / 7;
                let row = index % 7;
                if row >= rows {
                    break;
                }
                let x = 1 + col as i32 * col_w;
                let y = top + row as i32;
                let earned = profile.has_achievement(achievement);
                let text = format!(
                    "{} {} {}/{}",
                    if earned { "✦" } else { "·" },
                    achievement.title(),
                    achievement.progress(profile),
                    achievement.target()
                );
                canvas.text_on(
                    x,
                    y,
                    &clipped(&text, (col_w - 2).max(1) as usize),
                    if earned { GOLD } else { MUTED },
                    BG,
                    earned,
                );
            }
        }
        CodexTab::Unlocks => {
            for (index, unlock) in Unlock::ALL.into_iter().enumerate() {
                if index >= rows {
                    break;
                }
                let unlocked = profile.has_unlock(unlock);
                let y = top + index as i32;
                let text = format!(
                    "{} {} — {}",
                    if unlocked { "✦" } else { "·" },
                    unlock.title(),
                    if unlocked {
                        unlock.effect()
                    } else {
                        unlock.requirement()
                    }
                );
                canvas.text_on(
                    2,
                    y,
                    &clipped(&text, inner),
                    if unlocked { INK } else { MUTED },
                    BG,
                    unlocked,
                );
            }
        }
    }
}
