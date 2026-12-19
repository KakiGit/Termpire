mod battle;
mod camp;
mod camp_art;
mod codex;
mod depot;
mod enemy_art;
mod hero_art;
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
const PAPER: C = rgb(0xFFF8EB);
const INK: C = rgb(0x4A3B5C);
const EDGE: C = rgb(0xFF8FB3);

const CAMP_ROWS: &[(&str, bool)] = &[
    ("CONTROLS", true),
    (" [Enter]/[B]  Start a 30-minute Nightfall Delve", false),
    (" [D]/[I]      Open the Depot", false),
    (
        " [C]          Open the Codex (achievements & unlocks)",
        false,
    ),
    (" [WASD]/[Arrows] Move in a run / move Depot cursor", false),
    (" [1-3]/[Enter] Delve: pick a level-up boon", false),
    (" [Enter]      Depot: pick up, place or swap", false),
    (" [E]          Depot: wear / remove selected gear", false),
    (" [X]/[Del]    Depot: discard selected item", false),
    (
        " [N]          Roll a new hero (Codex progress stays)",
        false,
    ),
    (" [H]/[?]      Help      [S] Save      [Q] Quit", false),
    ("RUNS", true),
    (
        " Survive 10 escalating waves of 3 minutes each. Level",
        false,
    ),
    (" up from XP gems to choose Nightfall boons; Wardens", false),
    (" arrive at 09:00, 18:00 and 27:00. Clear 30:00 for", false),
    (" 3 loot drops, or fall with progress for up to 2.", false),
    ("CODEX & LOOT", true),
    (" Track 14 achievements and 6 permanent unlocks that", false),
    (
        " empower every hunter. Arrange gear in the 4x3 Depot;",
        false,
    ),
    (
        " neighbours share aura bonuses and worn gear orbits.",
        false,
    ),
];

const COMPACT_HELP_ROWS: &[(&str, bool)] = &[
    (" [Enter]/[B] Delve   [D] Depot   [C] Codex", false),
    (" [WASD] Move   [Mouse] Click/Drag", false),
    (" [1-3] Choose boon  [E] Wear  [X] Drop", false),
    (" [H] Help   [S] Save   [Q] Quit", false),
    (" Survive 30m / 10 waves. Loot drops into the Depot.", false),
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

/// Native-resolution live battle scene for deterministic GIF capture.
#[cfg(feature = "demo-recorder")]
pub(crate) fn battle_scene_rgb(
    app: &App,
    cells_w: i32,
    cells_h: i32,
    out_w: i32,
    out_h: i32,
) -> Option<Vec<u8>> {
    battle::render_scene_pixels(app, cells_w, cells_h, out_w, out_h)
}

pub fn render_into(app: &App, canvas: &mut Canvas, graphics: &mut EngineGraphics) {
    if canvas.width() < MIN_WIDTH || canvas.height() < MIN_HEIGHT {
        draw_too_small(canvas);
        return;
    }
    let color = colors_enabled();
    match app.mode() {
        Mode::Camp => camp::draw_camp(canvas, app, graphics.mode()),
        Mode::Help => draw_help(canvas),
        Mode::ConfirmQuit => {
            camp::draw_camp(canvas, app, graphics.mode());
            draw_confirm_quit(canvas, app);
        }
        Mode::ConfirmNew => {
            camp::draw_camp(canvas, app, graphics.mode());
            draw_confirm_new(canvas);
        }
        Mode::Depot => depot::draw_depot(canvas, app, graphics.mode()),
        Mode::Battle => battle::draw_battle(canvas, app, color, graphics),
        Mode::Codex => codex::draw_codex(canvas, app, graphics.mode()),
        Mode::Recover => draw_recover(canvas, app),
    }
}

fn colors_enabled() -> bool {
    engine_colors_enabled()
}

fn draw_too_small(canvas: &mut Canvas) {
    let (w, h) = (canvas.width(), canvas.height());
    let y = (h / 2).saturating_sub(2);
    canvas.center(0, w, y, "Terminal too small", C::Yellow, true);
    canvas.center(0, w, y + 1, "Need at least 50 x 13 cells.", C::Reset, false);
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
        "Hunter and Depot reset; Codex progress is kept.",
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
