use std::collections::VecDeque;
use std::path::Path;
use std::time::Duration;

use crossterm::event::{
    KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

use crate::clock::Delta;
use crate::game::Game;
use crate::game::battle::{Battle, BattleState};
use crate::game::items::{DEPOT_COLS, DEPOT_ROWS, Item};
use crate::game::{Achievement, RunSummary, Unlock};
use crate::store::{LoadOutcome, Saved, Store};
use crate::ui::{self, Canvas};
use termforge::{DirectionInput, EngineGraphics, ShellGame};

pub(crate) const LOG_LIMIT: usize = 3;
const AUTOSAVE_SECS: f64 = 30.0;
const MESSAGE_FRESH_SECS: f64 = 4.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodexTab {
    Bestiary,
    Achievements,
    Unlocks,
}

impl CodexTab {
    pub fn next(self) -> Self {
        match self {
            Self::Bestiary => Self::Achievements,
            Self::Achievements => Self::Unlocks,
            Self::Unlocks => Self::Bestiary,
        }
    }

    pub fn previous(self) -> Self {
        match self {
            Self::Bestiary => Self::Unlocks,
            Self::Achievements => Self::Bestiary,
            Self::Unlocks => Self::Achievements,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Camp,
    Help,
    ConfirmQuit,
    ConfirmNew,
    Depot,
    Battle,
    Codex,
    Recover,
}

pub struct App {
    pub(crate) game: Game,
    pub(crate) mode: Mode,
    pub(crate) confirm_return: Mode,
    pub(crate) recovery_backup: Option<Saved>,
    pub(crate) recovery_message: String,
    pub(crate) messages: VecDeque<String>,
    pub(crate) has_game: bool,
    pub(crate) should_quit: bool,
    pub(crate) exit_warning: Option<String>,
    pub(crate) anim_time: f64,
    pub(crate) battle: Option<Battle>,
    pub(crate) battle_loot: Vec<Item>,
    pub(crate) battle_achievements: Vec<Achievement>,
    pub(crate) battle_unlocks: Vec<Unlock>,
    pub(crate) battle_result_age: f64,
    pub(crate) depot_cursor: usize,
    pub(crate) depot_held: Option<usize>,
    pub(crate) depot_message: String,
    pub(crate) codex_tab: CodexTab,
    battle_rewarded: bool,
    reliable_release: bool,
    holds: DirectionInput,
    message_age: f64,
    autosave: f64,
    store: Store,
}

impl App {
    pub fn new(store: Store, now: u64, seed: u64) -> Self {
        let mut app = Self {
            game: Game::new(seed),
            mode: Mode::Camp,
            confirm_return: Mode::Camp,
            recovery_backup: None,
            recovery_message: String::new(),
            messages: VecDeque::new(),
            has_game: false,
            should_quit: false,
            exit_warning: None,
            anim_time: 0.0,
            battle: None,
            battle_loot: Vec::new(),
            battle_achievements: Vec::new(),
            battle_unlocks: Vec::new(),
            battle_result_age: 0.0,
            depot_cursor: 0,
            depot_held: None,
            depot_message: String::new(),
            codex_tab: CodexTab::Bestiary,
            battle_rewarded: false,
            reliable_release: true,
            holds: DirectionInput::new(),
            message_age: 0.0,
            autosave: 0.0,
            store,
        };

        match app.store.load() {
            LoadOutcome::Missing => app.new_game(seed, now),
            LoadOutcome::Loaded(saved) => app.resume(saved),
            LoadOutcome::Corrupt { message, backup } => {
                app.mode = Mode::Recover;
                app.confirm_return = Mode::Recover;
                app.recovery_message = message;
                app.recovery_backup = backup;
            }
        }
        app
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn game(&self) -> &Game {
        &self.game
    }

    pub fn battle(&self) -> Option<&Battle> {
        self.battle.as_ref()
    }

    pub fn messages(&self) -> &VecDeque<String> {
        &self.messages
    }

    pub(crate) fn recent_message(&self) -> Option<&str> {
        if self.message_age < MESSAGE_FRESH_SECS {
            self.messages.back().map(String::as_str)
        } else {
            None
        }
    }

    pub fn store_path(&self) -> &Path {
        self.store.path()
    }

    pub fn exit_warning(&self) -> Option<&str> {
        self.exit_warning.as_deref()
    }

    pub fn set_reliable_release(&mut self, reliable: bool) {
        self.reliable_release = reliable;
    }

    pub fn should_quit(&self) -> bool {
        self.should_quit
    }

    pub fn tick(&mut self, dt: f64, now: u64) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        self.anim_time += dt;
        self.message_age += dt;
        match self.mode {
            Mode::Battle => {
                self.tick_battle(dt, now);
                return;
            }
            Mode::Depot => {
                self.holds.clear();
                return;
            }
            Mode::Camp | Mode::Help | Mode::ConfirmQuit | Mode::Codex => {}
            Mode::ConfirmNew | Mode::Recover => {
                self.holds.clear();
                return;
            }
        }
        if self.has_game {
            self.autosave += dt;
            if self.autosave >= AUTOSAVE_SECS {
                self.autosave = 0.0;
                if !self.save_now(now) {
                    self.autosave = AUTOSAVE_SECS;
                }
            }
        }
    }

    pub fn tick_away(&mut self, seconds: f64, now: u64) {
        if !seconds.is_finite() || seconds <= 0.0 {
            return;
        }
        if self.mode == Mode::Battle {
            self.battle = None;
            self.battle_loot.clear();
            self.holds.clear();
            self.mode = Mode::Camp;
        } else if matches!(self.mode, Mode::Depot | Mode::ConfirmNew | Mode::Codex) {
            self.holds.clear();
            self.mode = Mode::Camp;
        }
        self.autosave = 0.0;
        if self.has_game {
            self.save_now(now);
        }
    }

    fn tick_battle(&mut self, dt: f64, now: u64) {
        let (dx, dy) = self.holds.axes(dt, self.reliable_release, true);
        let finished = if let Some(battle) = self.battle.as_mut() {
            battle.tick(dt, dx, dy);
            battle.finished()
        } else {
            self.mode = Mode::Camp;
            return;
        };
        if finished {
            self.battle_result_age += dt;
        }
        if finished && !self.battle_rewarded {
            self.battle_rewarded = true;
            let summary = self
                .battle
                .as_ref()
                .map(|battle| RunSummary {
                    victory: battle.state == BattleState::Victory,
                    kills: battle.kills,
                    elapsed: battle.time,
                    level: battle.level,
                    wave: battle.wave_number() as u32,
                    bosses_killed: battle.bosses_killed,
                    encountered: battle.encountered,
                })
                .unwrap_or(RunSummary {
                    victory: false,
                    kills: 0,
                    elapsed: 0.0,
                    level: 1,
                    wave: 1,
                    bosses_killed: 0,
                    encountered: 0,
                });
            let rewards = self.game.finish_run(summary);
            self.battle_loot = rewards.loot;
            self.battle_achievements = rewards.achievements;
            self.battle_unlocks = rewards.unlocks;
            self.log_run_result(summary);
            self.autosave = 0.0;
            self.save_now(now);
        }
    }

    fn log_run_result(&mut self, summary: RunSummary) {
        let minutes = crate::game::progression::format_duration(summary.elapsed);
        let text = if summary.victory {
            format!(
                "Delve cleared in {minutes} with {} kills at level {}!",
                summary.kills, summary.level
            )
        } else {
            format!(
                "Returned from wave {} after {minutes} ({} kills).",
                summary.wave, summary.kills
            )
        };
        self.log(text);
        if !self.battle_loot.is_empty() {
            let names: Vec<String> = self
                .battle_loot
                .iter()
                .map(|item| format!("{} ({})", item.name, item.rarity.label()))
                .collect();
            self.log(format!("Loot: {}.", names.join(", ")));
        }
        for achievement in self.battle_achievements.clone() {
            self.log(format!("Achievement: {}", achievement.title()));
        }
        for unlock in self.battle_unlocks.clone() {
            self.log(format!(
                "Unlocked: {} — {}",
                unlock.title(),
                unlock.effect()
            ));
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent, now: u64) {
        if key.kind == KeyEventKind::Release {
            self.holds.release(&key.code);
            return;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL) {
            if matches!(key.code, KeyCode::Char('c' | 'C')) {
                self.interrupt(now);
            }
            return;
        }
        if key.modifiers.contains(KeyModifiers::ALT) {
            return;
        }
        let repeated = key.kind == KeyEventKind::Repeat;
        let fresh_press = self
            .holds
            .press(&key.code, repeated, !self.reliable_release);

        match self.mode {
            Mode::Camp => {
                if !repeated {
                    self.key_camp(key, now);
                }
            }
            Mode::Help => self.key_help(key),
            Mode::ConfirmQuit => self.key_confirm_quit(key, now),
            Mode::ConfirmNew => self.key_confirm_new(key, now),
            Mode::Depot => self.key_depot(key, now),
            Mode::Battle => self.key_battle(key, now),
            Mode::Codex => self.key_codex(key),
            Mode::Recover => self.key_recover(key, now, fresh_press),
        }
    }

    pub fn handle_mouse(&mut self, mouse: MouseEvent, width: u16, height: u16, now: u64) {
        let _ = now;
        if self.mode == Mode::Battle
            && matches!(
                mouse.kind,
                MouseEventKind::Down(MouseButton::Left) | MouseEventKind::Drag(MouseButton::Left)
            )
        {
            self.click_battle_target(mouse.column, mouse.row, width, height);
        }
    }

    fn click_battle_target(&mut self, column: u16, row: u16, width: u16, height: u16) {
        if width == 0 || height == 0 {
            return;
        }
        let row = i32::from(row);
        let height_i = i32::from(height);
        if row == 0 || row >= height_i - 1 {
            return;
        }
        let Some(battle) = self.battle.as_mut() else {
            return;
        };
        if battle.finished() || battle.choices_open() {
            return;
        }
        let scene_rows = (height_i - 2).max(1);
        let col = f64::from(column.min(width - 1));
        let rel_row = row - 1;
        let cam_x = battle.player_x - f64::from(width) / 2.0;
        let cam_y = battle.player_y - f64::from(scene_rows);
        let world_x = cam_x + col + 0.5;
        let world_y = cam_y + f64::from(rel_row) * 2.0 + 1.0;
        battle.set_move_target(world_x, world_y);
        self.holds.clear();
    }

    fn interrupt(&mut self, now: u64) {
        match self.mode {
            Mode::ConfirmQuit => self.confirm_quit(now),
            Mode::Recover => self.should_quit = true,
            Mode::Battle | Mode::Depot | Mode::ConfirmNew => {
                self.reset_battle();
                self.holds.clear();
                self.mode = Mode::Camp;
                self.open_confirm();
            }
            _ => self.open_confirm(),
        }
    }

    fn key_camp(&mut self, key: KeyEvent, now: u64) {
        match key.code {
            KeyCode::Enter | KeyCode::Char('b' | 'B') => self.start_battle(now),
            KeyCode::Char('d' | 'D' | 'i' | 'I') => self.open_depot(),
            KeyCode::Char('n' | 'N') => {
                self.holds.clear();
                self.mode = Mode::ConfirmNew;
            }
            KeyCode::Char('h' | 'H' | '?') => self.mode = Mode::Help,
            KeyCode::Char('c' | 'C') => self.mode = Mode::Codex,
            KeyCode::Char('s' | 'S') => self.manual_save(now),
            KeyCode::Char('q' | 'Q') => self.open_confirm(),
            _ => {}
        }
    }

    fn start_battle(&mut self, now: u64) {
        let seed = now.rotate_left(17)
            ^ self.game.hero_seed.rotate_left(7)
            ^ u64::from(self.game.runs()).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        self.battle = Some(Battle::new(&self.game, seed));
        self.battle_loot.clear();
        self.battle_achievements.clear();
        self.battle_unlocks.clear();
        self.battle_result_age = 0.0;
        self.battle_rewarded = false;
        self.holds.clear();
        self.mode = Mode::Battle;
    }

    fn key_battle(&mut self, key: KeyEvent, now: u64) {
        if let Some(battle) = self.battle.as_mut()
            && battle.choices_open()
        {
            match key.code {
                KeyCode::Char('1') => {
                    battle.choose_boon(0);
                }
                KeyCode::Char('2') => {
                    battle.choose_boon(1);
                }
                KeyCode::Char('3') => {
                    battle.choose_boon(2);
                }
                KeyCode::Left | KeyCode::Char('a' | 'A') => battle.move_choice(-1),
                KeyCode::Right | KeyCode::Char('d' | 'D') => battle.move_choice(1),
                KeyCode::Enter | KeyCode::Char(' ') => {
                    battle.choose_selected();
                }
                _ => {}
            }
            return;
        }
        let finished = self.battle.as_ref().is_some_and(Battle::finished);
        if finished {
            if matches!(
                key.code,
                KeyCode::Enter
                    | KeyCode::Esc
                    | KeyCode::Char(' ')
                    | KeyCode::Char('b' | 'B' | 'd' | 'D')
            ) {
                self.leave_battle();
            }
        } else if key.code == KeyCode::Esc {
            self.flee_battle(now);
        }
    }

    fn reset_battle(&mut self) {
        self.battle = None;
        self.battle_loot.clear();
        self.battle_achievements.clear();
        self.battle_unlocks.clear();
        self.battle_result_age = 0.0;
        self.battle_rewarded = false;
        self.holds.clear();
    }

    fn leave_battle(&mut self) {
        self.reset_battle();
        self.mode = Mode::Camp;
    }

    fn flee_battle(&mut self, now: u64) {
        self.reset_battle();
        self.mode = Mode::Camp;
        self.log("Fled the Delve.");
        self.autosave = 0.0;
        self.save_now(now);
    }

    fn open_depot(&mut self) {
        self.holds.clear();
        self.depot_held = None;
        self.depot_message.clear();
        self.depot_cursor = self
            .game
            .depot()
            .items()
            .next()
            .map(|(slot, _)| slot)
            .unwrap_or(0);
        self.mode = Mode::Depot;
    }

    fn key_depot(&mut self, key: KeyEvent, now: u64) {
        let col = (self.depot_cursor % DEPOT_COLS) as i32;
        let row = (self.depot_cursor / DEPOT_COLS) as i32;
        match key.code {
            KeyCode::Left | KeyCode::Char('a' | 'A') => {
                let next = (col - 1).max(0) as usize;
                self.depot_cursor = row as usize * DEPOT_COLS + next;
            }
            KeyCode::Right | KeyCode::Char('d' | 'D') => {
                let next = (col + 1).min(DEPOT_COLS as i32 - 1) as usize;
                self.depot_cursor = row as usize * DEPOT_COLS + next;
            }
            KeyCode::Up | KeyCode::Char('w' | 'W') => {
                let next = (row - 1).max(0) as usize;
                self.depot_cursor = next * DEPOT_COLS + col as usize;
            }
            KeyCode::Down | KeyCode::Char('s' | 'S') => {
                let next = (row + 1).min(DEPOT_ROWS as i32 - 1) as usize;
                self.depot_cursor = next * DEPOT_COLS + col as usize;
            }
            KeyCode::Enter | KeyCode::Char(' ') => {
                if let Some(source) = self.depot_held.take() {
                    if source != self.depot_cursor {
                        self.game.depot_mut().swap(source, self.depot_cursor);
                        self.depot_message =
                            format!("Moved item to cubby {}.", self.depot_cursor + 1);
                        self.autosave = 0.0;
                        self.save_now(now);
                    } else {
                        self.depot_message = "Put the item back.".to_string();
                    }
                } else if self.game.depot().get(self.depot_cursor).is_some() {
                    self.depot_held = Some(self.depot_cursor);
                    self.depot_message =
                        "Picked up. Move and press Enter to place or swap.".to_string();
                } else {
                    self.depot_message = "Empty cubby.".to_string();
                }
            }
            KeyCode::Char('e' | 'E') => match self.game.depot_mut().equip(self.depot_cursor) {
                Ok(message) => {
                    self.depot_message = message;
                    self.autosave = 0.0;
                    self.save_now(now);
                }
                Err(message) => self.depot_message = message,
            },
            KeyCode::Char('x' | 'X') | KeyCode::Delete | KeyCode::Backspace => {
                if self.game.depot_mut().remove(self.depot_cursor).is_some() {
                    if self.depot_held == Some(self.depot_cursor) {
                        self.depot_held = None;
                    }
                    self.depot_message = "Discarded item.".to_string();
                    self.autosave = 0.0;
                    self.save_now(now);
                } else {
                    self.depot_message = "Nothing to discard.".to_string();
                }
            }
            KeyCode::Esc | KeyCode::Char('b' | 'B') => {
                if self.depot_held.take().is_some() {
                    self.depot_message = "Put the item back.".to_string();
                } else {
                    self.holds.clear();
                    self.mode = Mode::Camp;
                }
            }
            _ => {}
        }
    }

    fn manual_save(&mut self, now: u64) {
        if self.save_now(now) {
            self.log("Game saved.");
        }
    }

    fn key_help(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('h' | 'H' | '?') | KeyCode::Esc | KeyCode::Enter => {
                self.mode = Mode::Camp;
            }
            KeyCode::Char('c' | 'C') => self.mode = Mode::Codex,
            KeyCode::Char('q' | 'Q') => self.open_confirm(),
            _ => {}
        }
    }

    fn key_codex(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('1') => self.codex_tab = CodexTab::Bestiary,
            KeyCode::Char('2') => self.codex_tab = CodexTab::Achievements,
            KeyCode::Char('3') => self.codex_tab = CodexTab::Unlocks,
            KeyCode::Right | KeyCode::Char('d' | 'D') | KeyCode::Tab => {
                self.codex_tab = self.codex_tab.next();
            }
            KeyCode::Left | KeyCode::Char('a' | 'A') => {
                self.codex_tab = self.codex_tab.previous();
            }
            KeyCode::Esc | KeyCode::Enter | KeyCode::Char('c' | 'C' | 'h' | 'H' | 'q' | 'Q') => {
                self.mode = Mode::Camp;
            }
            _ => {}
        }
    }

    fn key_confirm_quit(&mut self, key: KeyEvent, now: u64) {
        match key.code {
            KeyCode::Char('y' | 'Y') | KeyCode::Enter => self.confirm_quit(now),
            KeyCode::Char('n' | 'N' | 'q' | 'Q') | KeyCode::Esc => self.cancel_confirm(),
            _ => {}
        }
    }

    fn key_confirm_new(&mut self, key: KeyEvent, now: u64) {
        match key.code {
            KeyCode::Char('y' | 'Y') | KeyCode::Enter => {
                let seed = now.rotate_left(21)
                    ^ self.game.hero_seed.rotate_left(11)
                    ^ u64::from(self.game.runs().saturating_add(1))
                        .wrapping_mul(0x9E37_79B9_7F4A_7C15);
                self.new_game(seed, now);
            }
            KeyCode::Char('n' | 'N' | 'q' | 'Q') | KeyCode::Esc => {
                self.holds.clear();
                self.mode = Mode::Camp;
            }
            _ => {}
        }
    }

    fn open_confirm(&mut self) {
        self.confirm_return = self.mode;
        self.mode = Mode::ConfirmQuit;
    }

    fn cancel_confirm(&mut self) {
        self.mode = self.confirm_return;
    }

    fn confirm_quit(&mut self, now: u64) {
        if self.has_game
            && let Err(error) = self.store.save(&self.game, now)
        {
            self.exit_warning = Some(format!("Could not save before quitting: {error}"));
        }
        self.should_quit = true;
    }

    fn new_game(&mut self, seed: u64, now: u64) {
        self.game = if self.has_game {
            Game::with_fresh_hero(seed, self.game.profile().clone())
        } else {
            Game::new(seed)
        };
        self.has_game = true;
        self.reset_battle();
        self.depot_held = None;
        self.depot_message.clear();
        self.holds.clear();
        self.mode = Mode::Camp;
        self.autosave = 0.0;
        self.anim_time = 0.0;
        self.recovery_backup = None;
        self.recovery_message.clear();
        self.messages.clear();
        let trait_name = self.game.character().trait_kind.description();
        self.log(format!("A new hunter arrives. {trait_name}."));
        self.save_now(now);
    }

    fn resume(&mut self, saved: Saved) {
        self.game = saved.game;
        self.has_game = true;
        self.reset_battle();
        self.depot_held = None;
        self.depot_message.clear();
        self.holds.clear();
        self.autosave = 0.0;
        self.mode = Mode::Camp;
        self.confirm_return = Mode::Camp;
        self.log(format!(
            "Welcome back, hunter. {} runs · {} victories.",
            self.game.runs(),
            self.game.victories()
        ));
    }

    fn key_recover(&mut self, key: KeyEvent, now: u64, _fresh: bool) {
        match key.code {
            KeyCode::Char('b' | 'B') => {
                if let Some(saved) = self.recovery_backup.take() {
                    self.recovery_message.clear();
                    self.resume(saved);
                    self.log("Backup restored.");
                    self.save_now(now);
                }
            }
            KeyCode::Char('n' | 'N') => {
                let seed = now.rotate_left(21) ^ 0x9E37_79B9_7F4A_7C15;
                self.new_game(seed, now);
            }
            KeyCode::Char('q' | 'Q') | KeyCode::Esc => self.should_quit = true,
            _ => {}
        }
    }

    fn log(&mut self, text: impl Into<String>) {
        while self.messages.len() >= LOG_LIMIT {
            self.messages.pop_front();
        }
        self.messages.push_back(text.into());
        self.message_age = 0.0;
    }

    fn save_now(&mut self, now: u64) -> bool {
        if !self.has_game {
            return true;
        }
        match self.store.save(&self.game, now) {
            Ok(()) => true,
            Err(error) => {
                self.log(format!("Save failed: {error}"));
                false
            }
        }
    }
}

impl ShellGame for App {
    fn on_ready(&mut self, keyboard_enhanced: bool) {
        self.set_reliable_release(keyboard_enhanced);
    }

    fn update(&mut self, delta: Delta, now: u64) {
        match delta {
            Delta::Active(elapsed) => self.tick(elapsed.as_secs_f64(), now),
            Delta::Away(elapsed) => self.tick_away(elapsed.as_secs_f64(), now),
        }
    }

    fn handle_key(&mut self, key: KeyEvent, now: u64) {
        App::handle_key(self, key, now);
    }

    fn handle_mouse(&mut self, mouse: MouseEvent, width: u16, height: u16, now: u64) {
        App::handle_mouse(self, mouse, width, height, now);
    }

    fn draw(&mut self, canvas: &mut Canvas, graphics: &mut EngineGraphics) {
        ui::render_into(self, canvas, graphics);
    }

    fn should_quit(&self) -> bool {
        self.should_quit
    }

    fn poll_interval(&self) -> Duration {
        if self.mode == Mode::Battle {
            Duration::from_millis(16)
        } else {
            Duration::from_millis(50)
        }
    }
}

#[cfg(test)]
mod tests;
