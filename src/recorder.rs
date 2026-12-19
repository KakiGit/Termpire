//! Deterministic battle capture for the Termpire README GIF.
//!
//! Compiled only with the `demo-recorder` feature. Drives the real [`App`] at
//! 25 fps, renders the real UI at 100×21 cells, and writes the cell stream, a
//! native-resolution live scene stream (`scene.bin`), and a beat manifest for
//! `tools/record-gif/build_battle_gif.py`. The normal game binary never
//! includes any of this.

use std::fs::{self, File};
use std::io::{self, BufWriter, Write as _};
use std::path::{Path, PathBuf};

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};
use crossterm::style::Color;

use crate::app::{App, Mode};
use crate::game::battle::BATTLE_DURATION;
use crate::game::items::{
    Appearance, Depot, Item, ItemKind as GearKind, Rarity, StatKind, Stats, Synergy, SynergyTarget,
};
use crate::rng::Rng;
use crate::store::Store;
use crate::ui;

pub const FPS: u32 = 25;
pub const COLS: u16 = 100;
pub const ROWS: u16 = 21;
pub const CELL_W: u32 = 10;
pub const CELL_H: u32 = 20;
pub const SCENE_TOP: u32 = 1;
pub const SCENE_ROWS: u32 = ROWS as u32 - 2;
pub const SCENE_W: u32 = COLS as u32 * CELL_W;
pub const SCENE_H: u32 = SCENE_ROWS * CELL_H;

const START_NOW: u64 = 1_750_000_000;

struct Mark {
    name: &'static str,
    frame: usize,
}

struct Recorder {
    app: App,
    frame: usize,
    out: BufWriter<File>,
    scene_out: BufWriter<File>,
    scene_frames: usize,
    marks: Vec<Mark>,
}

impl Recorder {
    fn new(output_dir: &Path) -> io::Result<Self> {
        fs::create_dir_all(output_dir)?;
        let save = output_dir.join("recording-save.txt");
        for path in [
            save.clone(),
            with_suffix(&save, ".bak"),
            with_suffix(&save, ".tmp"),
        ] {
            let _ = fs::remove_file(path);
        }
        let app = App::new(Store::new(save), START_NOW, 1);
        let out = BufWriter::new(File::create(output_dir.join("frames.bin"))?);
        let scene_out = BufWriter::new(File::create(output_dir.join("scene.bin"))?);
        Ok(Self {
            app,
            frame: 0,
            out,
            scene_out,
            scene_frames: 0,
            marks: Vec::new(),
        })
    }

    fn now(&self) -> u64 {
        START_NOW + (self.frame as f64 / f64::from(FPS)) as u64
    }

    fn mark(&mut self, name: &'static str) {
        self.marks.push(Mark {
            name,
            frame: self.frame,
        });
    }

    fn press(&mut self, code: KeyCode) {
        self.app
            .handle_key(KeyEvent::new(code, KeyModifiers::NONE), self.now());
    }

    fn key_event(&mut self, code: KeyCode, kind: KeyEventKind) {
        self.app.handle_key(
            KeyEvent {
                code,
                modifiers: KeyModifiers::NONE,
                kind,
                state: KeyEventState::NONE,
            },
            self.now(),
        );
    }

    fn set_direction(&mut self, code: KeyCode, held: bool) {
        self.key_event(
            code,
            if held {
                KeyEventKind::Press
            } else {
                KeyEventKind::Release
            },
        );
    }

    fn warm(&mut self, dt: f64) {
        self.app.tick(dt, self.now());
    }

    fn frame_count(seconds: f64) -> usize {
        (seconds * f64::from(FPS)).round() as usize
    }

    fn step(&mut self) -> io::Result<()> {
        let dt = 1.0 / f64::from(FPS);
        let now = self.now();
        self.app.tick(dt, now);
        self.write_frame()?;
        self.frame += 1;
        Ok(())
    }

    fn run_seconds(&mut self, seconds: f64) -> io::Result<()> {
        for _ in 0..Self::frame_count(seconds) {
            self.step()?;
        }
        Ok(())
    }

    fn write_frame(&mut self) -> io::Result<()> {
        let canvas = ui::render_with_mode(&self.app, COLS, ROWS, termforge::PixelMode::Quadrant);
        for cell in canvas.cells() {
            self.out.write_all(&(cell.ch as u32).to_le_bytes())?;
            self.out.write_all(&rgb(cell.fg).to_le_bytes())?;
            self.out.write_all(&rgb(cell.bg).to_le_bytes())?;
            self.out.write_all(&[u8::from(cell.bold)])?;
        }
        let live = self.app.mode == Mode::Battle
            && self
                .app
                .battle
                .as_ref()
                .is_some_and(|battle| !battle.finished());
        if live
            && let Some(pixels) = ui::battle_scene_rgb(
                &self.app,
                i32::from(COLS),
                i32::from(SCENE_ROWS as u16),
                SCENE_W as i32,
                SCENE_H as i32,
            )
        {
            self.scene_out.write_all(&pixels)?;
            self.scene_frames += 1;
        }
        Ok(())
    }

    fn write_manifest(&self, output_dir: &Path) -> io::Result<()> {
        let mut text = String::new();
        text.push_str("{\n");
        text.push_str(&format!("  \"fps\": {FPS},\n"));
        text.push_str(&format!("  \"cols\": {COLS},\n"));
        text.push_str(&format!("  \"rows\": {ROWS},\n"));
        text.push_str(&format!("  \"cell_w\": {CELL_W},\n"));
        text.push_str(&format!("  \"cell_h\": {CELL_H},\n"));
        text.push_str(&format!("  \"frames\": {},\n", self.frame));
        text.push_str(&format!("  \"width\": {},\n", u32::from(COLS) * CELL_W));
        text.push_str(&format!("  \"height\": {},\n", u32::from(ROWS) * CELL_H));
        text.push_str("  \"image_layers\": [\n");
        if self.scene_frames > 0 {
            text.push_str(&format!(
                "    {{\"file\": \"scene.bin\", \"width\": {SCENE_W}, \"height\": {SCENE_H}, \"channels\": 3, \"frames\": {}, \"start\": 0, \"col\": 0, \"row\": {SCENE_TOP}, \"cols\": {COLS}, \"rows\": {SCENE_ROWS}}}\n",
                self.scene_frames
            ));
        }
        text.push_str("  ],\n");
        text.push_str("  \"marks\": [\n");
        for (index, mark) in self.marks.iter().enumerate() {
            let comma = if index + 1 == self.marks.len() {
                ""
            } else {
                ","
            };
            text.push_str(&format!(
                "    {{\"name\": \"{}\", \"frame\": {}, \"time\": {:.3}}}{comma}\n",
                mark.name,
                mark.frame,
                mark.frame as f64 / f64::from(FPS)
            ));
        }
        text.push_str("  ]\n}\n");
        fs::write(output_dir.join("manifest.json"), text)
    }
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(suffix);
    PathBuf::from(name)
}

/// Map every cell color the UI emits to 0xRRGGBB.
fn rgb(color: Color) -> u32 {
    match color {
        Color::Rgb { r, g, b } => (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b),
        Color::Reset => 0,
        Color::Black => 0x000000,
        Color::DarkGrey => 0x555555,
        Color::Red => 0xAA0000,
        Color::DarkRed => 0x550000,
        Color::Green => 0x00AA00,
        Color::DarkGreen => 0x005500,
        Color::Yellow => 0xFFFF55,
        Color::DarkYellow => 0xAA5500,
        Color::Blue => 0x0000AA,
        Color::DarkBlue => 0x000055,
        Color::Magenta => 0xAA00AA,
        Color::DarkMagenta => 0x550055,
        Color::Cyan => 0x00AAAA,
        Color::DarkCyan => 0x005555,
        Color::White => 0xFFFFFF,
        Color::Grey => 0xAAAAAA,
        _ => 0,
    }
}

/// Move in a wavering circle and steer away from the nearest enemy.
fn battle_desired_keys(app: &App, time: f64) -> [bool; 4] {
    let Some(battle) = app.battle() else {
        return [false; 4];
    };
    let angle = time * 1.55;
    let mut dx = angle.cos();
    let mut dy = angle.sin();
    if let Some(enemy) = battle.enemies.iter().min_by(|a, b| {
        let da = (a.x - battle.player_x).powi(2) + (a.y - battle.player_y).powi(2);
        let db = (b.x - battle.player_x).powi(2) + (b.y - battle.player_y).powi(2);
        da.total_cmp(&db)
    }) {
        let ex = battle.player_x - enemy.x;
        let ey = battle.player_y - enemy.y;
        let distance = (ex * ex + ey * ey).sqrt().max(0.001);
        if distance < 17.0 {
            dx = ex / distance + angle.cos() * 0.35;
            dy = ey / distance + angle.sin() * 0.35;
        }
    }
    [dx < -0.25, dx > 0.25, dy < -0.25, dy > 0.25]
}

fn update_battle_keys(r: &mut Recorder, held: &mut [bool; 4], time: f64) {
    let keys = [
        KeyCode::Char('a'),
        KeyCode::Char('d'),
        KeyCode::Char('w'),
        KeyCode::Char('s'),
    ];
    let desired = battle_desired_keys(&r.app, time);
    for index in 0..4 {
        if held[index] != desired[index] {
            r.set_direction(keys[index], desired[index]);
            held[index] = desired[index];
        }
    }
}

fn build_demo_depot() -> Depot {
    let mut depot = Depot::empty();
    let mut axe = Item::from_parts(31, GearKind::Weapon, Rarity::Legendary);
    axe.name = "Mythic Axe".to_string();
    axe.appearance = Appearance {
        shape: 3,
        pattern: 1,
        primary: 1,
        secondary: 5,
        accent: 8,
    };
    axe.stats = Stats {
        attack: 5,
        speed: 2,
        crit: 25,
        haste: 20,
        ..Stats::default()
    };
    axe.rate = 0.5;
    axe.synergy = Synergy {
        stat: StatKind::Attack,
        amount: 3,
        target: SynergyTarget::Weapons,
    };

    let mut bow = Item::from_parts(47, GearKind::Weapon, Rarity::Epic);
    bow.name = "Gilded Bow".to_string();
    bow.appearance = Appearance {
        shape: 1,
        pattern: 7,
        primary: 4,
        secondary: 9,
        accent: 1,
    };
    bow.stats = Stats {
        attack: 3,
        speed: 3,
        crit: 18,
        haste: 16,
        ..Stats::default()
    };
    bow.rate = 0.7;
    bow.synergy = Synergy {
        stat: StatKind::Crit,
        amount: 2,
        target: SynergyTarget::Weapons,
    };

    let mut lamp = Item::from_parts(59, GearKind::Decor, Rarity::Legendary);
    lamp.name = "Starlight Lamp".to_string();
    lamp.appearance = Appearance {
        shape: 0,
        pattern: 6,
        primary: 1,
        secondary: 8,
        accent: 2,
    };
    lamp.stats = Stats {
        defense: 4,
        health: 25,
        speed: 5,
        crit: 5,
        haste: 6,
        ..Stats::default()
    };
    lamp.synergy = Synergy {
        stat: StatKind::Haste,
        amount: 3,
        target: SynergyTarget::All,
    };

    let mut cushion = Item::from_parts(67, GearKind::Decor, Rarity::Epic);
    cushion.name = "Velvet Cushion".to_string();
    cushion.appearance = Appearance {
        shape: 6,
        pattern: 2,
        primary: 15,
        secondary: 3,
        accent: 0,
    };
    cushion.stats = Stats {
        defense: 2,
        health: 15,
        speed: 8,
        crit: 5,
        haste: 5,
        ..Stats::default()
    };
    cushion.synergy = Synergy {
        stat: StatKind::Speed,
        amount: 2,
        target: SynergyTarget::All,
    };

    depot.slots[0] = Some(axe);
    depot.slots[1] = Some(lamp);
    depot.slots[2] = Some(bow);
    depot.slots[3] = Some(cushion);
    depot.worn = [Some(0), Some(1), Some(3)];
    depot
}

fn prepare_battle_game(app: &mut App) {
    let g = &mut app.game;
    g.depot = build_demo_depot();
    g.character.stats = Stats {
        attack: 3,
        defense: 6,
        health: 46,
        speed: 18,
        crit: 10,
        haste: 12,
    };
}

/// Capture the Delve battle + loot-reveal showcase into `output_dir`.
pub fn capture_battle(output_dir: &Path) -> io::Result<()> {
    let mut r = Recorder::new(output_dir)?;
    prepare_battle_game(&mut r.app);
    r.press(KeyCode::Char('b'));
    if r.app.mode != Mode::Battle {
        return Err(io::Error::other("battle did not start"));
    }

    // Start in the final wave near the 30-minute finish with a leveled build.
    if let Some(battle) = r.app.battle.as_mut() {
        battle.time = BATTLE_DURATION - 8.0;
        battle.level = 18;
        battle.xp = 90;
        battle.xp_next = 240;
        battle.damage_mult = 2.4;
        battle.attack_speed_mult = 1.5;
        battle.extra_shots = 2;
        battle.area_mult = 1.4;
    }
    let mut held = [false; 4];
    for step in 0..40 {
        update_battle_keys(&mut r, &mut held, step as f64 * 0.04);
        r.warm(1.0 / f64::from(FPS));
    }

    r.mark("battle");
    let mut battle_frames = 0usize;
    let mut prepared_loot = false;
    let mut choice_frames = 0usize;
    while r.app.mode == Mode::Battle && battle_frames < 220 {
        let finished = r
            .app
            .battle
            .as_ref()
            .is_some_and(|battle| battle.finished());
        if finished {
            break;
        }
        if r.app
            .battle
            .as_ref()
            .is_some_and(|battle| battle.choices_open())
        {
            // Let the level-up card sit on screen briefly, then take boon #1.
            if choice_frames >= 5 {
                r.press(KeyCode::Char('1'));
                choice_frames = 0;
            } else {
                choice_frames += 1;
            }
            r.step()?;
            battle_frames += 1;
            continue;
        }
        let mut battle_time = 0.0;
        if let Some(battle) = r.app.battle.as_mut() {
            if !prepared_loot && battle.time_left() <= 0.16 {
                // Demo script: guarantee the showcase loot roll (Epic + Legendary).
                battle.kills = 40;
                battle.hp = battle.max_hp;
                r.app.game.rng = Rng::from_seed(27);
                prepared_loot = true;
            }
            battle_time = battle.time;
        }
        update_battle_keys(&mut r, &mut held, battle_time);
        r.step()?;
        battle_frames += 1;
    }
    for index in 0..4 {
        if held[index] {
            let keys = [
                KeyCode::Char('a'),
                KeyCode::Char('d'),
                KeyCode::Char('w'),
                KeyCode::Char('s'),
            ];
            r.set_direction(keys[index], false);
            held[index] = false;
        }
    }
    if r.app.mode != Mode::Battle
        || !r
            .app
            .battle
            .as_ref()
            .is_some_and(|battle| battle.finished())
    {
        return Err(io::Error::other(format!(
            "battle did not finish cleanly after {battle_frames} frames"
        )));
    }
    r.mark("victory");
    r.run_seconds(0.9)?;
    r.mark("loot_landed");
    r.run_seconds(6.6)?;
    r.mark("end");
    r.out.flush()?;
    r.scene_out.flush()?;
    r.write_manifest(output_dir)?;
    println!(
        "captured battle: {} frames ({:.2}s), loot: {}",
        r.frame,
        r.frame as f64 / f64::from(FPS),
        r.app
            .battle_loot
            .iter()
            .map(|item| format!("{} ({})", item.name, item.rarity.label()))
            .collect::<Vec<_>>()
            .join(", ")
    );
    Ok(())
}
