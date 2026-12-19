use std::env;
use std::fs;
use std::sync::atomic::{AtomicU32, Ordering};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::*;
use crate::store::Store;

static NEXT_ID: AtomicU32 = AtomicU32::new(1);

fn temp_store() -> Store {
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    Store::new(
        env::temp_dir()
            .join(format!("termpire-app-test-{}-{id}", std::process::id()))
            .join("save.txt"),
    )
}

fn press(app: &mut App, code: KeyCode, now: u64) {
    app.handle_key(KeyEvent::new(code, KeyModifiers::NONE), now);
}

#[test]
fn a_fresh_app_creates_a_hero_and_saves() {
    let store = temp_store();
    let app = App::new(store.clone(), 100, 42);
    assert_eq!(app.mode(), Mode::Camp);
    assert_eq!(app.game().runs(), 0);
    assert!(matches!(store.load(), LoadOutcome::Loaded(_)));
    let _ = fs::remove_dir_all(store.path().parent().unwrap());
}

#[test]
fn pressing_b_starts_a_battle_and_esc_flees_to_camp() {
    let store = temp_store();
    let mut app = App::new(store.clone(), 100, 42);
    press(&mut app, KeyCode::Char('b'), 101);
    assert_eq!(app.mode(), Mode::Battle);
    assert!(app.battle().is_some());
    press(&mut app, KeyCode::Esc, 102);
    assert_eq!(app.mode(), Mode::Camp);
    let _ = fs::remove_dir_all(store.path().parent().unwrap());
}

#[test]
fn depot_equip_saves_and_survives_reload() {
    let store = temp_store();
    let mut app = App::new(store.clone(), 100, 42);
    press(&mut app, KeyCode::Char('d'), 101);
    assert_eq!(app.mode(), Mode::Depot);
    let before = app.game().depot().worn;
    press(&mut app, KeyCode::Char('e'), 102);
    let after = app.game().depot().worn;
    assert_ne!(before, after);
    let LoadOutcome::Loaded(saved) = store.load() else {
        panic!("expected save");
    };
    assert_eq!(saved.game.depot().worn, after);
    let _ = fs::remove_dir_all(store.path().parent().unwrap());
}

#[test]
fn codex_opens_from_camp_and_returns() {
    let store = temp_store();
    let mut app = App::new(store.clone(), 100, 42);
    press(&mut app, KeyCode::Char('c'), 101);
    assert_eq!(app.mode(), Mode::Codex);
    press(&mut app, KeyCode::Esc, 102);
    assert_eq!(app.mode(), Mode::Camp);
    let _ = fs::remove_dir_all(store.path().parent().unwrap());
}

#[test]
fn boon_choice_accepts_number_keys() {
    let store = temp_store();
    let mut app = App::new(store.clone(), 100, 42);
    press(&mut app, KeyCode::Char('b'), 101);
    let battle = app.battle.as_mut().expect("battle");
    battle.pending_level_ups = 1;
    app.tick(0.05, 102);
    assert!(app.battle.as_ref().unwrap().choices_open());
    press(&mut app, KeyCode::Char('1'), 103);
    assert_eq!(app.battle.as_ref().unwrap().boons.len(), 1);
    assert!(!app.battle.as_ref().unwrap().choices_open());
    let _ = fs::remove_dir_all(store.path().parent().unwrap());
}

#[test]
fn new_hero_confirmation_replaces_progress() {
    let store = temp_store();
    let mut app = App::new(store.clone(), 100, 42);
    let seed = app.game.hero_seed;
    let profile = app.game.profile().clone();
    press(&mut app, KeyCode::Char('n'), 101);
    assert_eq!(app.mode(), Mode::ConfirmNew);
    press(&mut app, KeyCode::Char('y'), 102);
    assert_eq!(app.mode(), Mode::Camp);
    assert_ne!(app.game.hero_seed, seed);
    assert_eq!(app.game.profile(), &profile);
    let _ = fs::remove_dir_all(store.path().parent().unwrap());
}
