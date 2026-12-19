use std::env;
use std::fs;
use std::sync::atomic::{AtomicU32, Ordering};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use termforge::PixelMode;

use super::*;
use crate::store::Store;

static NEXT_ID: AtomicU32 = AtomicU32::new(1);

fn temp_store() -> Store {
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    Store::new(
        env::temp_dir()
            .join(format!("termpire-ui-test-{}-{id}", std::process::id()))
            .join("save.txt"),
    )
}

fn text(canvas: &Canvas) -> String {
    let mut out = String::new();
    for y in 0..canvas.height() {
        for x in 0..canvas.width() {
            out.push(canvas.get(x, y).map_or(' ', |cell| cell.ch));
        }
        out.push('\n');
    }
    out
}

#[test]
fn camp_help_depot_and_battle_render() {
    let store = temp_store();
    let mut app = crate::app::App::new(store.clone(), 100, 42);
    let camp = text(&render_with_mode(&app, 100, 30, PixelMode::Quadrant));
    assert!(camp.contains("YOUR HUNTER"));
    assert!(camp.contains("THE DELVE"));

    app.handle_key(KeyEvent::new(KeyCode::Char('h'), KeyModifiers::NONE), 101);
    let help = text(&render_with_mode(&app, 100, 30, PixelMode::Quadrant));
    assert!(help.contains("TERMPIRE · HELP"));

    app.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE), 102);
    app.handle_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::NONE), 103);
    let codex = text(&render_with_mode(&app, 100, 30, PixelMode::Quadrant));
    assert!(codex.contains("BESTIARY"));
    assert!(codex.contains("ACHIEVEMENTS"));
    assert!(codex.contains("UNLOCKS"));

    app.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE), 104);
    app.handle_key(KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE), 105);
    let depot = text(&render_with_mode(&app, 100, 30, PixelMode::Quadrant));
    assert!(depot.contains("DEPOT"));

    app.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE), 106);
    app.handle_key(KeyEvent::new(KeyCode::Char('b'), KeyModifiers::NONE), 107);
    let battle = text(&render_with_mode(&app, 100, 30, PixelMode::Quadrant));
    assert!(battle.contains("DELVE"));
    assert!(battle.contains("WAVE"));
    let _ = fs::remove_dir_all(store.path().parent().unwrap());
}

#[test]
fn camp_scales_from_compact_to_large() {
    let store = temp_store();
    let app = crate::app::App::new(store.clone(), 100, 42);
    for (w, h) in [(50, 13), (70, 19), (76, 20), (80, 24), (100, 21), (120, 40)] {
        let camp = text(&render_with_mode(&app, w, h, PixelMode::Quadrant));
        assert!(camp.contains("ENTER THE DELVE"), "missing CTA at {w}x{h}");
    }
    let compact = text(&render_with_mode(&app, 50, 13, PixelMode::Quadrant));
    assert!(compact.contains("TERMPIRE"));
    let compact = text(&render_with_mode(&app, 50, 13, PixelMode::Quadrant));
    assert!(compact.contains("THE DELVE"));
    assert!(
        compact.contains("STURDY")
            || compact.contains("BRAVE")
            || compact.contains("SWIFT")
            || compact.contains("CLEVER")
    );
    let _ = fs::remove_dir_all(store.path().parent().unwrap());
}

#[test]
fn boon_overlay_and_compact_codex_render() {
    let store = temp_store();
    let mut app = crate::app::App::new(store.clone(), 100, 42);
    app.handle_key(KeyEvent::new(KeyCode::Char('b'), KeyModifiers::NONE), 101);
    if let Some(battle) = app.battle.as_mut() {
        battle.pending_level_ups = 1;
    }
    app.tick(0.05, 102);
    let battle = text(&render_with_mode(&app, 100, 30, PixelMode::Quadrant));
    assert!(battle.contains("Choose a Nightfall Boon"));
    assert!(battle.contains("L E V E L") || battle.contains("LEVEL UP"));
    assert!(battle.contains("DELVE"));

    app.handle_key(KeyEvent::new(KeyCode::Char('1'), KeyModifiers::NONE), 103);
    app.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE), 104);
    app.handle_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::NONE), 105);
    let compact = text(&render_with_mode(&app, 50, 13, PixelMode::Quadrant));
    assert!(compact.contains("CODEX"));
    let _ = fs::remove_dir_all(store.path().parent().unwrap());
}

#[test]
fn codex_tabs_and_bestiary_track_encounters() {
    let store = temp_store();
    let mut app = crate::app::App::new(store.clone(), 100, 42);
    app.game.finish_run(crate::game::RunSummary {
        victory: false,
        kills: 40,
        elapsed: 120.0,
        level: 4,
        wave: 2,
        bosses_killed: 0,
        encountered: 0b11,
    });
    app.handle_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::NONE), 101);
    let bestiary = text(&render_with_mode(&app, 100, 30, PixelMode::Quadrant));
    assert!(bestiary.contains("BESTIARY"));
    assert!(bestiary.contains("Slime"));
    assert!(bestiary.contains("SEEN"));
    assert!(bestiary.contains("? ? ?"));
    app.handle_key(KeyEvent::new(KeyCode::Char('2'), KeyModifiers::NONE), 102);
    assert_eq!(app.codex_tab, crate::app::CodexTab::Achievements);
    app.handle_key(KeyEvent::new(KeyCode::Right, KeyModifiers::NONE), 103);
    assert_eq!(app.codex_tab, crate::app::CodexTab::Unlocks);
    let unlocks = text(&render_with_mode(&app, 100, 30, PixelMode::Quadrant));
    assert!(unlocks.contains("UNLOCKED"));
    let _ = fs::remove_dir_all(store.path().parent().unwrap());
}

#[test]
fn tiny_terminals_get_a_friendly_message() {
    let store = temp_store();
    let app = crate::app::App::new(store.clone(), 100, 42);
    let tiny = text(&render_with_mode(&app, 40, 10, PixelMode::Quadrant));
    assert!(tiny.contains("Terminal too small"));
    let _ = fs::remove_dir_all(store.path().parent().unwrap());
}
