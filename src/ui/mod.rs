mod battle;
mod depot;
mod item_art;
mod pixel;

pub use termforge::{Canvas, Cell};

use crossterm::style::Color as C;

use crate::app::{App, Mode};
use termforge::{EngineGraphics, PixelMode, colors_enabled as engine_colors_enabled};

pub const MIN_WIDTH: i32 = 50;
pub const MIN_HEIGHT: i32 = 13;

const fn rgb(hex: u32) -> C {
    C::Rgb {
        r: ((hex >> 16) & 0xff) as u8,
        g: ((hex >> 8) & 0xff) as u8,
        b: (hex & 0xff) as u8,
    }
}

const BAR_BG: C = rgb(0x241B38);
const BAR_BG_ALT: C = rgb(0x30244A);
const BAR_INK: C = rgb(0xFFF4E6);
const BAR_MUTED: C = rgb(0xB9AED6);
const BAR_GOLD: C = rgb(0xFFD86B);
const BAR_PINK: C = rgb(0xFF9EC4);
const PAPER: C = rgb(0xFFF8EB);
const INK: C = rgb(0x4A3B5C);
const EDGE: C = rgb(0xFF8FB3);
const PANEL_BG: C = rgb(0x2E2248);
const PANEL_EDGE: C = rgb(0x6D5A9C);
const DARK_BG: C = rgb(0x201832);

const CAMP_ROWS: &[(&str, bool)] = &[
    ("CONTROLS", true),
    (" [Enter]/[B]  Start a Delve run", false),
    (" [D]/[I]      Open the Depot", false),
    (" [WASD]/[Arrows] Move in a run / move Depot cursor", false),
    (" [Enter]      Depot: pick up, place or swap", false),
    (" [E]          Depot: wear / remove selected gear", false),
    (" [X]/[Del]    Depot: discard selected item", false),
    (" [N]          Roll a new hero (replaces progress)", false),
    (" [H]/[?]      Help      [S] Save      [Q] Quit", false),
    ("RUNS", true),
    (
        " Survive 45 seconds against escalating swarms. Weapons",
        false,
    ),
    (
        " auto-attack; position with WASD or click/drag. Win for",
        false,
    ),
    (" two loot drops, or fall with 5+ kills for one.", false),
    ("LOOT", true),
    (
        " Arrange gear in the 4x3 Depot. Adjacent items share",
        false,
    ),
    (" aura bonuses; worn gear orbits and protects you.", false),
];

const COMPACT_HELP_ROWS: &[(&str, bool)] = &[
    (" [Enter]/[B] Delve   [D] Depot", false),
    (" [WASD] Move   [Mouse] Click/Drag", false),
    (" [E] Wear  [X] Drop  [N] New hero", false),
    (" [H] Help   [S] Save   [Q] Quit", false),
    (" Survive 45s. Loot drops into the Depot.", false),
];

pub fn render(app: &App, width: u16, height: u16) -> Canvas {
    render_with_mode(app, width, height, PixelMode::Quadrant)
}

/// Deterministic software-rendered preview (used by tests and capture tools).
pub fn render_with_mode(app: &App, width: u16, height: u16, mode: PixelMode) -> Canvas {
    let mut canvas = Canvas::new(width, height);
    if !colors_enabled() {
        canvas = canvas.without_color();
    }
    let mut graphics = EngineGraphics::headless(mode);
    render_into(app, &mut canvas, &mut graphics);
    canvas
}

pub fn render_into(app: &App, canvas: &mut Canvas, graphics: &mut EngineGraphics) {
    if canvas.width() < MIN_WIDTH || canvas.height() < MIN_HEIGHT {
        draw_too_small(canvas);
        return;
    }
    let color = colors_enabled();
    match app.mode() {
        Mode::Camp => draw_camp(canvas, app, color),
        Mode::Help => draw_help(canvas),
        Mode::ConfirmQuit => {
            draw_camp(canvas, app, color);
            draw_confirm_quit(canvas, app);
        }
        Mode::ConfirmNew => {
            draw_camp(canvas, app, color);
            draw_confirm_new(canvas);
        }
        Mode::Depot => depot::draw_depot(canvas, app, graphics.mode()),
        Mode::Battle => battle::draw_battle(canvas, app, color, graphics),
        Mode::Recover => draw_recover(canvas, app),
    }
}

fn colors_enabled() -> bool {
    engine_colors_enabled()
}

fn compact_layout(canvas: &Canvas) -> bool {
    canvas.width() < 68 || canvas.height() < 17
}

fn draw_too_small(canvas: &mut Canvas) {
    let (w, h) = (canvas.width(), canvas.height());
    let y = (h / 2).saturating_sub(2);
    canvas.center(0, w, y, "Terminal too small", C::Yellow, true);
    canvas.center(0, w, y + 1, "Need at least 50 x 13 cells.", C::Reset, false);
}

fn draw_camp(canvas: &mut Canvas, app: &App, _color: bool) {
    let w = canvas.width();
    let h = canvas.height();
    let compact = compact_layout(canvas);
    canvas.fill_rect(0, 0, w, h, ' ', BAR_INK, BAR_BG);
    canvas.fill_rect(0, 0, w, 1, ' ', BAR_INK, BAR_BG);
    canvas.text_on(1, 0, "✦ TERMPIRE", BAR_GOLD, BAR_BG, true);
    if w >= 62 {
        canvas.text_on(
            2 + "✦ TERMPIRE".chars().count() as i32,
            0,
            "· NIGHTFALL SURVIVAL",
            BAR_MUTED,
            BAR_BG,
            false,
        );
    }
    let right = format!("{} runs · {} wins", app.game.runs(), app.game.victories());
    let right_x = (w - 1 - right.chars().count() as i32).max(1);
    if right_x > 14 {
        canvas.text_on(right_x, 0, &right, BAR_PINK, BAR_BG, true);
    }

    let body_y = 1;
    let body_h = (h - 2).max(1);
    if compact {
        draw_camp_compact(canvas, app, body_y, body_h);
    } else {
        draw_camp_full(canvas, app, body_y, body_h);
    }

    let footer = if compact {
        "[Enter] Delve [D] Depot [N] New [H] Help [Q] Quit"
    } else {
        "[Enter] Delve  [D] Depot  [N] New hero  [H] Help  [S] Save  [Q] Quit"
    };
    let footer = if w < 56 && compact {
        "[Enter]Delve [D]Depot [H]Help [Q]Quit"
    } else {
        footer
    };
    canvas.fill_rect(0, h - 1, w, 1, ' ', BAR_GOLD, BAR_BG_ALT);
    canvas.center_on(0, w, h - 1, footer, BAR_GOLD, BAR_BG_ALT, true);
}

fn draw_camp_full(canvas: &mut Canvas, app: &App, top: i32, body_h: i32) {
    let w = canvas.width();
    let left_w = (w * 42 / 100).clamp(28, 44);
    let right_x = left_w + 1;
    let right_w = w - right_x;
    draw_panel(canvas, 0, top, left_w, body_h, PANEL_BG, PANEL_EDGE);
    draw_panel(canvas, right_x, top, right_w, body_h, DARK_BG, PANEL_EDGE);

    let hunter = app.game().character();
    canvas.text_on(2, top + 1, "YOUR HUNTER", BAR_GOLD, PANEL_BG, true);
    canvas.text_on(
        2,
        top + 2,
        hunter.trait_kind.label(),
        BAR_PINK,
        PANEL_BG,
        true,
    );
    canvas.text_on(
        2 + hunter.trait_kind.label().chars().count() as i32 + 1,
        top + 2,
        hunter.trait_kind.description(),
        BAR_MUTED,
        PANEL_BG,
        false,
    );
    let stats = app.game().battle_stats();
    let stat_rows = [
        ("ATK", stats.attack),
        ("DEF", stats.defense),
        ("HP", stats.health),
        ("SPD", stats.speed),
        ("CRIT", stats.crit),
        ("HASTE", stats.haste),
    ];
    let mut y = top + 4;
    for (label, value) in stat_rows {
        if y >= top + body_h - 1 {
            break;
        }
        canvas.text_on(2, y, label, BAR_MUTED, PANEL_BG, false);
        canvas.text_on(8, y, &value.to_string(), BAR_INK, PANEL_BG, true);
        y += 1;
    }
    if y + 2 < top + body_h {
        let worn = app
            .game()
            .depot()
            .worn
            .iter()
            .filter(|slot| slot.is_some())
            .count();
        let count = app.game().depot().item_count();
        canvas.text_on(
            2,
            y + 1,
            &format!("Depot: {count}/12 items · {worn}/3 worn"),
            BAR_MUTED,
            PANEL_BG,
            false,
        );
    }

    canvas.text_on(right_x + 2, top + 1, "THE DELVE", BAR_GOLD, DARK_BG, true);
    let lines = [
        ("Survive the night.", BAR_INK),
        ("Waves escalate for 45 seconds.", BAR_MUTED),
        ("", BAR_MUTED),
        ("Your Depot weapons fire on their own.", BAR_INK),
        ("Kite the swarm: WASD, arrows, or click.", BAR_MUTED),
        ("", BAR_MUTED),
        ("Victory drops two items. Defeat with 5+", BAR_MUTED),
        ("kills still drops one. Arrange gear in the", BAR_MUTED),
        ("Depot to share adjacency auras.", BAR_MUTED),
    ];
    let mut ty = top + 3;
    for (line, color) in lines {
        if ty >= top + body_h - 1 {
            break;
        }
        canvas.text_on(right_x + 2, ty, line, color, DARK_BG, false);
        ty += 1;
    }
    if ty + 2 < top + body_h {
        let message = app
            .recent_message()
            .or_else(|| app.messages().back().map(String::as_str));
        if let Some(message) = message {
            let clipped = clipped(message, (right_w - 4).max(1) as usize);
            canvas.text_on(
                right_x + 2,
                top + body_h - 2,
                &clipped,
                BAR_GOLD,
                DARK_BG,
                true,
            );
        }
    }
}

fn draw_camp_compact(canvas: &mut Canvas, app: &App, top: i32, body_h: i32) {
    let w = canvas.width();
    draw_panel(canvas, 0, top, w, body_h, PANEL_BG, PANEL_EDGE);
    let hunter = app.game().character();
    let stats = app.game().battle_stats();
    let worn = app
        .game()
        .depot()
        .worn
        .iter()
        .filter(|slot| slot.is_some())
        .count();
    let lines = [
        format!(
            "{} · {}  ATK {} DEF {} HP {}",
            hunter.trait_kind.label(),
            hunter.trait_kind.description(),
            stats.attack,
            stats.defense,
            stats.health
        ),
        format!(
            "SPD {} CRIT {} HASTE {}  Depot {}/12 · {}/3 worn",
            stats.speed,
            stats.crit,
            stats.haste,
            app.game().depot().item_count(),
            worn
        ),
        "Survive 45s in the Delve. Weapons auto-fire;".to_string(),
        "move with WASD/arrows or click-drag.".to_string(),
    ];
    let mut y = top + 1;
    for line in lines {
        if y >= top + body_h - 1 {
            break;
        }
        let text = clipped(&line, (w - 4).max(1) as usize);
        canvas.text_on(2, y, &text, BAR_INK, PANEL_BG, false);
        y += 1;
    }
    if let Some(message) = app
        .recent_message()
        .or_else(|| app.messages().back().map(String::as_str))
        && y < top + body_h - 1
    {
        let text = clipped(message, (w - 4).max(1) as usize);
        canvas.text_on(2, top + body_h - 2, &text, BAR_GOLD, PANEL_BG, true);
    }
}

fn draw_help(canvas: &mut Canvas) {
    let w = canvas.width();
    let h = canvas.height();
    let compact = w < 70 || h < 22;
    canvas.fill_rect(0, 0, w, h, ' ', BAR_INK, BAR_BG);
    canvas.fill_rect(0, 0, w, 1, ' ', BAR_GOLD, BAR_BG_ALT);
    canvas.text_on(1, 0, "✦ TERMPIRE · HELP", BAR_GOLD, BAR_BG_ALT, true);
    let rows = if compact {
        COMPACT_HELP_ROWS
    } else {
        CAMP_ROWS
    };
    for (offset, (line, heading)) in rows.iter().enumerate() {
        let y = 2 + offset as i32;
        if y >= h - 2 {
            break;
        }
        let (fg, bold) = if *heading {
            (BAR_GOLD, true)
        } else {
            (BAR_INK, false)
        };
        let text = clipped(line, (w - 2).max(1) as usize);
        canvas.text_on(1, y, &text, fg, BAR_BG, bold);
    }
    draw_footer_line(canvas, h - 1, "H / Esc / Enter  back", BAR_MUTED, false);
}

fn draw_recover(canvas: &mut Canvas, app: &App) {
    let w = canvas.width();
    let h = canvas.height();
    canvas.fill_rect(0, 0, w, h, ' ', BAR_INK, BAR_BG);
    let box_width = 60.min(w - 2);
    let box_height = 8.min(h - 2);
    let x = (w - box_width) / 2;
    let y = (h - box_height) / 2;
    draw_panel(canvas, x, y, box_width, box_height, PAPER, EDGE);
    canvas.center_on(
        x + 1,
        box_width - 2,
        y + 1,
        "Save file needs attention",
        rgb(0xC85C7A),
        PAPER,
        true,
    );
    let message = clipped(&app.recovery_message, (box_width - 4).max(1) as usize);
    canvas.center_on(x + 1, box_width - 2, y + 2, &message, INK, PAPER, false);
    if app.recovery_backup.is_some() {
        canvas.center_on(
            x + 1,
            box_width - 2,
            y + 3,
            "A backup save is available.",
            INK,
            PAPER,
            false,
        );
        canvas.center_on(
            x + 1,
            box_width - 2,
            y + 5,
            "[B] Restore backup   [N] New hero   [Q] Quit",
            INK,
            PAPER,
            true,
        );
    } else {
        canvas.center_on(
            x + 1,
            box_width - 2,
            y + 4,
            "[N] New hero      [Q] Quit",
            INK,
            PAPER,
            true,
        );
    }
}

fn draw_confirm_quit(canvas: &mut Canvas, app: &App) {
    let (w, h) = (canvas.width(), canvas.height());
    let box_width = 54.min(w - 4);
    let box_height = 7;
    let x = (w - box_width) / 2;
    let y = (h - box_height) / 2;
    draw_panel(canvas, x, y, box_width, box_height, PAPER, EDGE);
    canvas.center_on(
        x + 1,
        box_width - 2,
        y + 1,
        "Quit Termpire?",
        rgb(0xC85C7A),
        PAPER,
        true,
    );
    let subtitle = if app.has_game {
        "Your hunter and Depot will be saved."
    } else {
        "No hunter has been created yet."
    };
    canvas.center_on(x + 1, box_width - 2, y + 2, subtitle, INK, PAPER, false);
    let actions = if app.has_game {
        "[Y] Save and quit      [N] Keep playing"
    } else {
        "[Y] Quit      [N] Go back"
    };
    canvas.center_on(x + 1, box_width - 2, y + 4, actions, INK, PAPER, true);
}

fn draw_confirm_new(canvas: &mut Canvas) {
    let (w, h) = (canvas.width(), canvas.height());
    let box_width = 58.min(w - 4);
    let box_height = 7;
    let x = (w - box_width) / 2;
    let y = (h - box_height) / 2;
    draw_panel(canvas, x, y, box_width, box_height, PAPER, EDGE);
    canvas.center_on(
        x + 1,
        box_width - 2,
        y + 1,
        "Start a new hero?",
        rgb(0xC85C7A),
        PAPER,
        true,
    );
    canvas.center_on(
        x + 1,
        box_width - 2,
        y + 2,
        "Current hero, gear, and run history will be replaced.",
        INK,
        PAPER,
        false,
    );
    canvas.center_on(
        x + 1,
        box_width - 2,
        y + 4,
        "[Y] New hero      [N] Back",
        INK,
        PAPER,
        true,
    );
}

fn clipped(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_string();
    }
    if max_chars <= 1 {
        return "…".to_string();
    }
    let mut out: String = text.chars().take(max_chars - 1).collect();
    out.push('…');
    out
}

fn draw_footer_line(canvas: &mut Canvas, y: i32, text: &str, fg: C, bold: bool) {
    let w = canvas.width();
    canvas.fill_rect(0, y, w, 1, ' ', fg, BAR_BG_ALT);
    canvas.center_on(0, w, y, text, fg, BAR_BG_ALT, bold);
}

fn draw_panel(canvas: &mut Canvas, x: i32, y: i32, width: i32, height: i32, bg: C, edge: C) {
    if width < 2 || height < 2 {
        return;
    }
    canvas.fill_rect(x, y, width, height, ' ', INK, bg);
    let right = x + width - 1;
    let bottom = y + height - 1;
    for col in x + 1..right {
        canvas.paint(col, y, '─', edge, bg, false);
        canvas.paint(col, bottom, '─', edge, bg, false);
    }
    for row in y + 1..bottom {
        canvas.paint(x, row, '│', edge, bg, false);
        canvas.paint(right, row, '│', edge, bg, false);
    }
    for (col, row, ch) in [
        (x, y, '╭'),
        (right, y, '╮'),
        (x, bottom, '╰'),
        (right, bottom, '╯'),
    ] {
        canvas.paint(col, row, ch, edge, bg, false);
    }
}

#[cfg(test)]
mod tests;
