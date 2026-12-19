//! Codex screen: achievements, unlocks, and lifetime hunter stats.

use crossterm::style::Color as C;

use crate::app::App;
use crate::game::progression::{
    ACHIEVEMENT_COUNT, Achievement, Profile, UNLOCK_COUNT, Unlock, format_duration,
};

use super::{Canvas, clipped, draw_panel};

const fn rgb(hex: u32) -> C {
    C::Rgb {
        r: ((hex >> 16) & 0xff) as u8,
        g: ((hex >> 8) & 0xff) as u8,
        b: (hex & 0xff) as u8,
    }
}

const BG: C = rgb(0x090617);
const SURFACE: C = rgb(0x110D26);
const BORDER: C = rgb(0x3A2E70);
const INK: C = rgb(0xFFF6E8);
const MUTED: C = rgb(0xC3B5E3);
const DIM: C = rgb(0x8D7EB6);
const GOLD: C = rgb(0xFFD166);
const PINK: C = rgb(0xFF8FBF);
const MINT: C = rgb(0x6FE7D2);

pub(crate) fn draw_codex(canvas: &mut Canvas, app: &App) {
    let w = canvas.width();
    let h = canvas.height();
    canvas.fill_rect(0, 0, w, h, ' ', INK, BG);
    canvas.fill_rect(0, 0, w, 1, ' ', GOLD, rgb(0x1C1338));
    canvas.text_on(1, 0, "✦ TERMPIRE · CODEX", GOLD, rgb(0x1C1338), true);
    let back = "C / Esc  back to camp";
    let bx = (w - 1 - back.chars().count() as i32).max(1);
    if bx > 22 {
        canvas.text_on(bx, 0, back, MUTED, rgb(0x1C1338), false);
    }
    let profile = app.game().profile();
    let full = w >= 78 && h >= 20;
    if full {
        draw_full(canvas, profile, w, h);
    } else {
        draw_compact(canvas, profile, w, h);
    }
}

fn draw_full(canvas: &mut Canvas, profile: &Profile, w: i32, h: i32) {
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
    let left_x = 1;
    let left_w = (w * 54 / 100).clamp(38, 58);
    let right_x = left_x + left_w + 1;
    let right_w = (w - right_x - 1).max(24);
    let top = 3;
    let body_h = (h - 4).max(4);
    draw_panel(canvas, left_x, top, left_w, body_h, SURFACE, BORDER);
    draw_panel(canvas, right_x, top, right_w, body_h, SURFACE, BORDER);
    let ach_header = format!(
        " ACHIEVEMENTS {}/{} ",
        profile.earned_achievements(),
        ACHIEVEMENT_COUNT
    );
    canvas.text_on(left_x + 2, top, &ach_header, GOLD, SURFACE, true);
    let row_w = (left_w - 4).max(10) as usize;
    for (index, achievement) in Achievement::ALL.into_iter().enumerate() {
        let y = top + 1 + index as i32;
        if y >= top + body_h - 1 {
            break;
        }
        draw_achievement_row(canvas, profile, left_x + 2, y, row_w, achievement);
    }
    let unlock_header = format!(" UNLOCKS {}/{} ", profile.unlocked_count(), UNLOCK_COUNT);
    canvas.text_on(right_x + 2, top, &unlock_header, MINT, SURFACE, true);
    let info_w = (right_w - 4).max(10) as usize;
    let mut y = top + 1;
    for unlock in Unlock::ALL {
        if y >= top + body_h - 1 {
            break;
        }
        let unlocked = profile.has_unlock(unlock);
        let (mark, color) = if unlocked { ("✦", GOLD) } else { ("·", DIM) };
        canvas.text_on(right_x + 2, y, mark, color, SURFACE, true);
        let title = if unlocked {
            format!("{} — {}", unlock.title(), unlock.effect())
        } else {
            format!("{} — {}", unlock.title(), unlock.requirement())
        };
        canvas.text_on(
            right_x + 4,
            y,
            &clipped(&title, info_w.saturating_sub(2).max(1)),
            if unlocked { INK } else { MUTED },
            SURFACE,
            unlocked,
        );
        y += 1;
    }
    if y + 1 < top + body_h - 1 {
        y += 1;
        canvas.text_on(
            right_x + 2,
            y,
            "Unlocks are permanent for every hunter.",
            DIM,
            SURFACE,
            false,
        );
    }
}

fn draw_achievement_row(
    canvas: &mut Canvas,
    profile: &Profile,
    x: i32,
    y: i32,
    width: usize,
    achievement: Achievement,
) {
    let earned = profile.has_achievement(achievement);
    let (mark, color) = if earned { ("✦", GOLD) } else { ("·", DIM) };
    canvas.text_on(x, y, mark, color, SURFACE, true);
    let progress = achievement.progress(profile);
    let text = if earned || achievement.target() <= 1 {
        format!("{} — {}", achievement.title(), achievement.description())
    } else {
        format!(
            "{} — {} ({}/{})",
            achievement.title(),
            achievement.description(),
            progress,
            achievement.target()
        )
    };
    let text = clipped(&text, width.saturating_sub(2).max(1));
    canvas.text_on(
        x + 2,
        y,
        &text,
        if earned { INK } else { MUTED },
        SURFACE,
        earned,
    );
}

fn draw_compact(canvas: &mut Canvas, profile: &Profile, w: i32, h: i32) {
    let inner = (w - 4).max(1) as usize;
    let line = format!(
        "Runs {} · Wins {} · Best {} · Wave {}/10 · Kills {}",
        profile.runs,
        profile.victories,
        format_duration(f64::from(profile.best_time)),
        profile.best_wave,
        profile.total_kills
    );
    canvas.text_on(2, 1, &clipped(&line, inner), MUTED, BG, true);
    let mut y = 2;
    let ach = format!(
        "Achievements {}/{}:",
        profile.earned_achievements(),
        ACHIEVEMENT_COUNT
    );
    canvas.text_on(2, y, &ach, PINK, BG, true);
    y += 1;
    for achievement in Achievement::ALL {
        if y >= h - 1 {
            return;
        }
        if profile.has_achievement(achievement) {
            let text = format!("✦ {}", achievement.title());
            canvas.text_on(2, y, &clipped(&text, inner), GOLD, BG, false);
            y += 1;
        }
    }
    if y < h - 1 {
        let unlocks = format!("Unlocks {}/{}:", profile.unlocked_count(), UNLOCK_COUNT);
        canvas.text_on(2, y, &unlocks, MINT, BG, true);
        y += 1;
    }
    for unlock in Unlock::ALL {
        if y >= h - 1 {
            return;
        }
        let text = format!(
            "{} {} — {}",
            if profile.has_unlock(unlock) {
                "✦"
            } else {
                "·"
            },
            unlock.title(),
            if profile.has_unlock(unlock) {
                unlock.effect()
            } else {
                unlock.requirement()
            }
        );
        canvas.text_on(
            2,
            y,
            &clipped(&text, inner),
            if profile.has_unlock(unlock) {
                INK
            } else {
                MUTED
            },
            BG,
            false,
        );
        y += 1;
    }
}
