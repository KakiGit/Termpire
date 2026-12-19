//! Codex screen: Bestiary, Achievements, Unlocks, and lifetime hunter stats.

use crossterm::style::Color as C;

use crate::app::{App, CodexTab};
use crate::game::enemies::{EnemyKind, first_wave};
use crate::game::progression::{
    ACHIEVEMENT_COUNT, Achievement, Profile, UNLOCK_COUNT, Unlock, format_duration,
};
use termforge::PixelMode;

use super::camp_art;
use super::enemy_art::{self, EnemyRank, SpriteSurface};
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
const SURFACE: C = rgb(0x100C24);
const CARD: C = rgb(0x16112C);
const CARD_LOCKED: C = rgb(0x0D0A1C);
const BORDER: C = rgb(0x3A2E70);
const INK: C = rgb(0xFFF6E8);
const MUTED: C = rgb(0xC3B5E3);
const DIM: C = rgb(0x8D7EB6);
const GOLD: C = rgb(0xFFD166);
const GOLD_INK: C = rgb(0x1D1333);
const PINK: C = rgb(0xFF8FBF);
const MINT: C = rgb(0x6FE7D2);
const VIOLET: C = rgb(0xB69CFF);
const SKY: C = rgb(0x7CC8FF);
const CORAL: C = rgb(0xFF8A8A);
const ORANGE: C = rgb(0xFFB26B);

pub(crate) fn draw_codex(canvas: &mut Canvas, app: &App, mode: PixelMode) {
    let w = canvas.width();
    let h = canvas.height();
    let color = colors_enabled();
    canvas.fill_rect(0, 0, w, h, ' ', INK, BG);
    let profile = app.game().profile();
    if w >= 90 && h >= 30 {
        draw_full(canvas, app, profile, w, h, mode, color);
    } else {
        draw_compact(canvas, app, profile, w, h);
    }
}

fn draw_full(
    canvas: &mut Canvas,
    app: &App,
    profile: &Profile,
    w: i32,
    h: i32,
    mode: PixelMode,
    color: bool,
) {
    draw_banner(canvas, app, w, mode, color);
    draw_tabs(canvas, app, 4, w, profile, false);
    match app.codex_tab {
        CodexTab::Bestiary => draw_bestiary_full(canvas, profile, w, h, mode, color),
        CodexTab::Achievements => draw_achievements_full(canvas, profile, w),
        CodexTab::Unlocks => draw_unlocks_full(canvas, profile, w),
    }
    draw_footer(canvas, h - 1, false);
}

fn draw_banner(canvas: &mut Canvas, app: &App, w: i32, mode: PixelMode, color: bool) {
    let mut pixels = PixelCanvas::for_cells(mode, w, 4, Rgb::hex(0x060515));
    camp_art::paint_banner(&mut pixels, app.anim_time, false);
    if color {
        pixels.blit_mode(canvas, 0, 0, mode);
    } else {
        pixels.blit_mono(canvas, 0, 0);
    }
    // Keep the pixel sky visible behind the subtitle and meta text.
    let subtitle = "N I G H T F A L L   C O D E X";
    let sx = (w - subtitle.chars().count() as i32) / 2;
    draw_gradient_keep_bg(
        canvas,
        sx,
        3,
        subtitle,
        &[Rgb::hex(0xD8C7FF), Rgb::hex(0xFF9CC8)],
    );
    paint_text_keep_bg(canvas, 2, 0, "C / Esc  back", MUTED, false);
    let stats = if w >= 104 {
        format!(
            "RUNS {} · WINS {} · BEST {}",
            app.game().runs(),
            app.game().victories(),
            format_duration(f64::from(app.game().profile().best_time))
        )
    } else {
        format!(
            "WINS {} · BEST {}",
            app.game().victories(),
            format_duration(f64::from(app.game().profile().best_time))
        )
    };
    let mx = (w - stats.chars().count() as i32 - 2).max(1);
    if mx > 30 {
        paint_text_keep_bg(canvas, mx, 0, &stats, PINK, true);
    }
}

fn draw_tabs(canvas: &mut Canvas, app: &App, y: i32, w: i32, profile: &Profile, compact: bool) {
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
        let body = if selected {
            format!(" ✦ {key} {label} ")
        } else {
            format!("   {key} {label} ")
        };
        let (fg, bg) = if selected {
            (GOLD_INK, GOLD)
        } else {
            (MUTED, rgb(0x1D1638))
        };
        let body = clipped(&body, (w - x - 1).max(1) as usize);
        let len = body.chars().count() as i32;
        canvas.fill_rect(x, y, len, 1, ' ', fg, bg);
        canvas.text_on(x, y, &body, fg, bg, selected);
        x += len + 1;
    }
    if !compact {
        let summary = format!(
            "Encounters {}/10  ·  Feats {}/{}  ·  Unlocks {}/{}",
            profile.encountered_count(),
            profile.earned_achievements(),
            ACHIEVEMENT_COUNT,
            profile.unlocked_count(),
            UNLOCK_COUNT
        );
        let sx = (w - 2 - summary.chars().count() as i32).max(x + 1);
        if (sx + summary.chars().count() as i32) < w {
            canvas.text_on(sx, y, &summary, DIM, BG, false);
        }
    }
}

fn draw_footer(canvas: &mut Canvas, y: i32, compact: bool) {
    let w = canvas.width();
    let left = Rgb::hex(0x1E1436);
    let right = Rgb::hex(0x322155);
    for x in 0..w {
        let t = if w > 1 {
            x as f64 / f64::from(w - 1)
        } else {
            0.0
        };
        canvas.paint(x, y, ' ', MUTED, left.lerp(right, t).color(), false);
    }
    let segments: &[(&str, &str)] = if compact {
        &[("[Esc]", "Back"), ("[1-3]", "Tabs")]
    } else {
        &[
            ("[1]", "Bestiary"),
            ("[2]", "Achievements"),
            ("[3]", "Unlocks"),
            ("[←/→]", "Switch tab"),
            ("[C/Esc]", "Back"),
        ]
    };
    let total: i32 = segments
        .iter()
        .map(|(key, label)| key.chars().count() as i32 + 1 + label.chars().count() as i32)
        .sum::<i32>()
        + 3 * (segments.len() as i32 - 1);
    let mut cx = ((w - total) / 2).max(1);
    for (index, (key, label)) in segments.iter().enumerate() {
        if index > 0 {
            paint_text_keep_bg(canvas, cx, y, " · ", DIM, false);
            cx += 3;
        }
        paint_text_keep_bg(canvas, cx, y, key, GOLD, true);
        cx += key.chars().count() as i32;
        paint_text_keep_bg(canvas, cx, y, " ", INK, false);
        cx += 1;
        paint_text_keep_bg(canvas, cx, y, label, MUTED, false);
        cx += label.chars().count() as i32;
    }
}

fn draw_bestiary_full(
    canvas: &mut Canvas,
    profile: &Profile,
    w: i32,
    h: i32,
    mode: PixelMode,
    color: bool,
) {
    let col_w = (w - 3) / 2;
    draw_column_divider(canvas, col_w + 1, 5, h - 2);
    for (index, kind) in EnemyKind::ALL.into_iter().enumerate() {
        let col = index % 2;
        let row = index / 2;
        let x = 1 + col as i32 * (col_w + 1);
        let y = 5 + row as i32 * 5;
        if y + 4 > h - 1 {
            break;
        }
        draw_bestiary_card(canvas, profile, kind, x, y, col_w, mode, color);
    }
}

fn draw_column_divider(canvas: &mut Canvas, x: i32, top: i32, bottom: i32) {
    for y in top..=bottom {
        canvas.put(x, y, '│', rgb(0x2A2254));
    }
    canvas.put(x, top, '✦', GOLD);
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

    let text_x = x + 13;
    let text_w = (width - 15).max(1) as usize;
    let name = if seen {
        format!("✦ {}", kind.name())
    } else {
        "? ? ?".to_string()
    };
    canvas.text_on(
        text_x,
        y,
        &clipped(&name, text_w),
        if seen { GOLD } else { DIM },
        bg,
        true,
    );
    let status = if seen { " SEEN " } else { " LOCKED " };
    let status_w = status.chars().count() as i32;
    let status_x = x + width - 2 - status_w;
    let (status_fg, status_bg) = if seen {
        (MINT, rgb(0x173B35))
    } else {
        (DIM, rgb(0x1C1638))
    };
    canvas.fill_rect(status_x, y, status_w, 1, ' ', status_fg, status_bg);
    canvas.text_on(status_x, y, status, status_fg, status_bg, true);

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
        "Encounter it to unlock this entry."
    };
    canvas.text_on(
        text_x,
        y + 3,
        &clipped(lore, text_w),
        if seen { VIOLET } else { DIM },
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
    let bg = Rgb::hex(0x1D1738);
    let mut pixels = PixelCanvas::for_cells(mode, 10, 4, bg);
    // Soft portrait glow behind the creature.
    if unlocked {
        let w = pixels.width();
        let h = pixels.height();
        pixels.ellipse_blend(
            w / 2,
            h / 2,
            (w / 3).max(2),
            (h / 2).max(2),
            Rgb::hex(0x3A2D6E),
            0.55,
        );
    }
    {
        let hs = pixels.horizontal_scale();
        let mut sprite = PreviewSprite {
            pixels: &mut pixels,
            hs,
            ox: 5.0,
            oy: 4.0,
            unit: 0.29,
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
    let dark = Rgb::hex(0x30255C);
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

fn achievement_emblem(achievement: Achievement) -> (&'static str, C, C) {
    match achievement {
        Achievement::FirstSteps => ("✦", GOLD, rgb(0x4A3818)),
        Achievement::SwarmBreaker => ("⚔", CORAL, rgb(0x4C2430)),
        Achievement::Exterminator => ("☠", VIOLET, rgb(0x3A2A5E)),
        Achievement::NightOwl => ("☾", SKY, rgb(0x1F3A5C)),
        Achievement::HalfMoon => ("★", PINK, rgb(0x4A2448)),
        Achievement::Dawnbreaker => ("☀", ORANGE, rgb(0x4C3320)),
        Achievement::GiantSlayer => ("⚔", GOLD, rgb(0x4A3818)),
        Achievement::TitanFall => ("☠", CORAL, rgb(0x4C2430)),
        Achievement::LevelHead => ("★", GOLD, rgb(0x4A3818)),
        Achievement::Ascendant => ("✦", VIOLET, rgb(0x3A2A5E)),
        Achievement::EpicCollector => ("◆", VIOLET, rgb(0x3A2A5E)),
        Achievement::LegendSeeker => ("★", GOLD, rgb(0x4A3818)),
        Achievement::Veteran => ("⚔", SKY, rgb(0x1F3A5C)),
        Achievement::PackRat => ("◆", MINT, rgb(0x173B35)),
    }
}

fn unlock_emblem(unlock: Unlock) -> (&'static str, C, C) {
    match unlock {
        Unlock::Trailblazer => ("✦", MINT, rgb(0x173B35)),
        Unlock::NightScholar => ("★", SKY, rgb(0x1F3A5C)),
        Unlock::BossHunter => ("⚔", CORAL, rgb(0x4C2430)),
        Unlock::TreasureSense => ("◆", GOLD, rgb(0x4A3818)),
        Unlock::SecondWind => ("♥", PINK, rgb(0x4A2448)),
        Unlock::DelversOath => ("☠", VIOLET, rgb(0x3A2A5E)),
    }
}

fn draw_emblem(canvas: &mut Canvas, x: i32, y: i32, glyph: &str, accent: C, bg: C, active: bool) {
    canvas.fill_rect(
        x,
        y,
        5,
        3,
        ' ',
        INK,
        if active { bg } else { rgb(0x15112A) },
    );
    let color = if active { accent } else { DIM };
    canvas.text_on(
        x + 2,
        y + 1,
        glyph,
        color,
        if active { bg } else { rgb(0x15112A) },
        true,
    );
    canvas.paint(
        x + 1,
        y,
        '·',
        color,
        if active { bg } else { rgb(0x15112A) },
        false,
    );
    canvas.paint(
        x + 3,
        y + 2,
        '·',
        color,
        if active { bg } else { rgb(0x15112A) },
        false,
    );
}

fn draw_achievements_full(canvas: &mut Canvas, profile: &Profile, w: i32) {
    let col_w = (w - 3) / 2;
    draw_column_divider(canvas, col_w + 1, 5, 25);
    for (index, achievement) in Achievement::ALL.into_iter().enumerate() {
        let col = index / 7;
        let row = index % 7;
        let x = 1 + col as i32 * (col_w + 1);
        let y = 5 + row as i32 * 3;
        let earned = profile.has_achievement(achievement);
        let bg = if earned { CARD } else { CARD_LOCKED };
        canvas.fill_rect(x, y, col_w, 3, ' ', INK, bg);
        let (glyph, accent, emblem_bg) = achievement_emblem(achievement);
        draw_emblem(canvas, x, y, glyph, accent, emblem_bg, earned);
        let text_x = x + 7;
        let text_w = (col_w - 8).max(1) as usize;
        let title = format!("{} {}", if earned { "✦" } else { "·" }, achievement.title());
        canvas.text_on(
            text_x,
            y,
            &clipped(&title, text_w.saturating_sub(8)),
            if earned { INK } else { MUTED },
            bg,
            earned,
        );
        let progress = achievement.progress(profile);
        let count = format!("{progress}/{}", achievement.target());
        let cx = x + col_w - 2 - count.chars().count() as i32;
        canvas.text_on(cx, y, &count, if earned { accent } else { DIM }, bg, false);
        canvas.text_on(
            text_x,
            y + 1,
            &clipped(achievement.description(), text_w),
            MUTED,
            bg,
            false,
        );
        let bar_x = text_x;
        let bar_w = (col_w - 16).clamp(8, 26);
        let ratio = if achievement.target() == 0 {
            0.0
        } else {
            (progress as f64 / achievement.target() as f64).clamp(0.0, 1.0)
        };
        let filled = ((ratio * f64::from(bar_w)).round() as i32).clamp(0, bar_w);
        for offset in 0..bar_w {
            let (ch, color) = if offset < filled {
                ('█', if earned { accent } else { PINK })
            } else {
                ('░', rgb(0x453876))
            };
            canvas.paint(bar_x + offset, y + 2, ch, color, bg, false);
        }
        let pct = format!(" {:>3.0}%", ratio * 100.0);
        canvas.text_on(bar_x + bar_w, y + 2, &pct, DIM, bg, false);
    }
    // Ornamental hall footer.
    let panel_y = 26;
    draw_panel(canvas, 1, panel_y, w - 2, 3, SURFACE, BORDER);
    let earned = profile.earned_achievements();
    canvas.center_on(
        1,
        w - 2,
        panel_y + 1,
        if earned == ACHIEVEMENT_COUNT {
            "✦  THE CODEX IS COMPLETE — EVERY FEAT CLAIMED  ✦"
        } else {
            "✦  FEATS EARNED  ·  Every run writes another verse of the Codex  ✦"
        },
        muted_gold(earned, ACHIEVEMENT_COUNT),
        SURFACE,
        true,
    );
}

fn muted_gold(earned: usize, total: usize) -> C {
    if earned >= total { GOLD } else { MUTED }
}

fn draw_unlocks_full(canvas: &mut Canvas, profile: &Profile, w: i32) {
    for (index, unlock) in Unlock::ALL.into_iter().enumerate() {
        let y = 5 + index as i32 * 4;
        let unlocked = profile.has_unlock(unlock);
        let bg = if unlocked { CARD } else { CARD_LOCKED };
        let accent = if unlocked { MINT } else { BORDER };
        let x = 1;
        let width = w - 2;
        canvas.fill_rect(x, y, width, 4, ' ', INK, bg);
        canvas.fill_rect(x, y, 1, 4, ' ', accent, accent);
        let (glyph, emblem_accent, emblem_bg) = unlock_emblem(unlock);
        draw_emblem(canvas, x + 2, y, glyph, emblem_accent, emblem_bg, unlocked);
        let text_x = x + 9;
        let text_w = (width - 11).max(1) as usize;
        canvas.text_on(
            text_x,
            y,
            &format!("{} {}", if unlocked { "✦" } else { "·" }, unlock.title()),
            if unlocked { INK } else { MUTED },
            bg,
            true,
        );
        let status = if unlocked { " UNLOCKED " } else { " LOCKED " };
        let sw = status.chars().count() as i32;
        let sx = x + width - 2 - sw;
        let (sfg, sbg) = if unlocked {
            (MINT, rgb(0x173B35))
        } else {
            (DIM, rgb(0x1C1638))
        };
        canvas.fill_rect(sx, y, sw, 1, ' ', sfg, sbg);
        canvas.text_on(sx, y, status, sfg, sbg, true);
        canvas.text_on(
            text_x,
            y + 1,
            &clipped(unlock.effect(), text_w),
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
            text_x,
            y + 2,
            &clipped(&requirement, text_w),
            DIM,
            bg,
            false,
        );
        canvas.text_on(
            text_x,
            y + 3,
            &clipped(unlock.flavor(), text_w),
            VIOLET,
            bg,
            false,
        );
    }
}

fn draw_compact(canvas: &mut Canvas, app: &App, profile: &Profile, w: i32, h: i32) {
    // Compact gradient header.
    let left = Rgb::hex(0x1A1238);
    let right = Rgb::hex(0x2C1C52);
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
        "✦ TERMPIRE · CODEX",
        &[
            Rgb::hex(0xFFE08A),
            Rgb::hex(0xFF9E7A),
            Rgb::hex(0xFF8FBF),
            Rgb::hex(0xC4B5FF),
        ],
    );
    let back = "C/Esc back";
    let bx = (w - 1 - back.chars().count() as i32).max(1);
    if bx > 18 {
        canvas.text_on(bx, 0, back, MUTED, rgb(0x2C1C52), false);
    }
    draw_tabs(canvas, app, 1, w, profile, true);
    let top = 2;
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
                    if unlocked { GOLD } else { MUTED },
                    BG,
                    unlocked,
                );
            }
        }
    }
    let summary = format!(
        "SEEN {}/10  ·  FEATS {}/{}  ·  UNLOCKS {}/{}",
        profile.encountered_count(),
        profile.earned_achievements(),
        ACHIEVEMENT_COUNT,
        profile.unlocked_count(),
        UNLOCK_COUNT
    );
    canvas.fill_rect(0, h - 1, w, 1, ' ', DIM, rgb(0x140F28));
    canvas.center_on(
        0,
        w,
        h - 1,
        &clipped(&summary, (w - 2).max(1) as usize),
        MUTED,
        rgb(0x140F28),
        false,
    );
}

fn draw_gradient_keep_bg(canvas: &mut Canvas, x: i32, y: i32, text: &str, stops: &[Rgb]) {
    let count = text.chars().count().max(1);
    for (index, ch) in text.chars().enumerate() {
        let t = if count <= 1 {
            0.0
        } else {
            index as f64 / (count as u32 - 1) as f64
        };
        let color = gradient_at(stops, t).color();
        let bg = canvas.get(x + index as i32, y).map_or(BG, |cell| cell.bg);
        canvas.paint(x + index as i32, y, ch, color, bg, true);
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
        let px = x + index as i32;
        let bg = canvas.get(px, y).map_or(BG, |cell| cell.bg);
        canvas.paint(px, y, ch, fg, bg, bold);
    }
}
