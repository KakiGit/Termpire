//! Survivor-style Delve battle simulation.
//!
//! The player moves with WASD/arrows while Depot weapons fire automatically.
//! A 30-minute Nightfall Delve is split into 10 three-minute waves with
//! bosses, level-up boons, and permanent profile unlocks. Pure game logic.

use std::f64::consts::TAU;

use crate::game::Game;
use crate::game::biome::BiomeMap;
use crate::game::items::{Appearance, Depot, ItemKind, Stats};
use crate::game::progression::Unlock;
use crate::rng::Rng;

pub use crate::game::boons::Boon;
pub use crate::game::enemies::{EnemyKind, WAVE_COUNT};
use crate::game::enemies::{
    WAVE_NAMES, WAVE_SECONDS, boss_for_wave, boss_title, roster_for_wave, wave_for_time,
};

pub const BATTLE_DURATION: f64 = WAVE_SECONDS * WAVE_COUNT as f64;
pub const MAX_TICK: f64 = 0.05;
pub const MAX_ENEMIES: usize = 90;
pub const MAX_PICKUPS: usize = 160;
pub const PLAYER_RADIUS: f64 = 2.6;
const SPAWN_MIN: f64 = 46.0;
const SPAWN_MAX: f64 = 58.0;
const BASE_PLAYER_SPEED: f64 = 16.0;
const BASE_PICKUP_RADIUS: f64 = 7.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BattleState {
    Running,
    Victory,
    Defeat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponStyle {
    Melee,
    Ranged,
}

#[derive(Debug, Clone)]
pub struct WeaponRuntime {
    pub slot: usize,
    pub name: String,
    pub style: WeaponStyle,
    pub appearance: Appearance,
    pub damage: f64,
    pub cooldown: f64,
    pub timer: f64,
    pub crit: f64,
}

#[derive(Debug, Clone)]
pub struct Enemy {
    pub kind: EnemyKind,
    pub x: f64,
    pub y: f64,
    pub hp: f64,
    pub max_hp: f64,
    pub speed: f64,
    pub damage: f64,
    pub radius: f64,
    pub hit_flash: f64,
    pub elite: bool,
    pub boss: bool,
    pub armor: f64,
    pub phase: f64,
}

#[derive(Debug, Clone)]
pub struct Projectile {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub damage: f64,
    pub crit: bool,
    pub life: f64,
    pub color_seed: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticleKind {
    Hit,
    Crit,
    Death,
    Heal,
    Slash,
}

#[derive(Debug, Clone)]
pub struct Particle {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub life: f64,
    pub max_life: f64,
    pub kind: ParticleKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickupKind {
    Heart,
    Xp(u16),
}

#[derive(Debug, Clone)]
pub struct Pickup {
    pub kind: PickupKind,
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone)]
pub struct Battle {
    pub seed: u64,
    pub rng: Rng,
    pub map: BiomeMap,
    pub worn: [Option<(Appearance, ItemKind)>; 3],
    pub state: BattleState,
    pub time: f64,
    pub player_x: f64,
    pub player_y: f64,
    /// Optional click-to-move destination in world coordinates.
    pub move_target: Option<(f64, f64)>,
    pub hp: f64,
    pub max_hp: f64,
    pub stats: Stats,
    pub weapons: Vec<WeaponRuntime>,
    pub enemies: Vec<Enemy>,
    pub projectiles: Vec<Projectile>,
    pub pickups: Vec<Pickup>,
    pub particles: Vec<Particle>,
    pub kills: u32,
    pub damage_dealt: f64,
    pub damage_taken: f64,
    pub player_invuln: f64,
    pub swing_timer: f64,
    pub player_hit_flash: f64,
    pub character_palette: u8,
    pub encountered: u16,
    pub wave: usize,
    pub level: u32,
    pub xp: u32,
    pub xp_next: u32,
    pub pending_level_ups: u32,
    pub choices: Vec<Boon>,
    pub choice_cursor: usize,
    pub boons: Vec<Boon>,
    pub bosses_killed: u32,
    pub elites_killed: u32,
    pub banner_text: String,
    pub banner_timer: f64,
    pub damage_mult: f64,
    pub attack_speed_mult: f64,
    pub move_speed_mult: f64,
    pub boss_damage_mult: f64,
    pub extra_shots: u32,
    pub area_mult: f64,
    pub xp_mult: f64,
    pub pickup_radius: f64,
    pub regen: f64,
    pub bonus_crit: f64,
    second_wind: bool,
    second_wind_used: bool,
    spawn_timer: f64,
    elite_timer: f64,
    boss_spawned_wave: Option<usize>,
}

impl Battle {
    pub fn new(game: &Game, seed: u64) -> Self {
        let character = game.character();
        let depot = game.depot();
        let stats = character.stats.plus(depot.total_stats());
        let max_hp = f64::from(stats.health.max(1));
        let weapons = build_weapons(depot, &character.stats, &stats);
        let worn = std::array::from_fn(|slot| {
            depot
                .worn_item(slot)
                .map(|item| (item.appearance, item.kind))
        });
        let map = BiomeMap::generate(seed ^ 0x51A7_E123_4567_89AB);
        let profile = game.profile();
        let damage_mult = if profile.has_unlock(Unlock::DelversOath) {
            1.10
        } else {
            1.0
        };
        let move_speed_mult = if profile.has_unlock(Unlock::Trailblazer) {
            1.08
        } else {
            1.0
        };
        let xp_mult = if profile.has_unlock(Unlock::NightScholar) {
            1.10
        } else {
            1.0
        };
        let boss_damage_mult = if profile.has_unlock(Unlock::BossHunter) {
            1.15
        } else {
            1.0
        };
        let second_wind = profile.has_unlock(Unlock::SecondWind);
        Self {
            seed,
            rng: Rng::from_seed(seed ^ 0xD31B_0001_CAFE_BABE),
            map,
            worn,
            state: BattleState::Running,
            time: 0.0,
            player_x: 0.0,
            player_y: 0.0,
            move_target: None,
            hp: max_hp,
            max_hp,
            stats,
            weapons,
            enemies: Vec::new(),
            projectiles: Vec::new(),
            pickups: Vec::new(),
            particles: Vec::new(),
            kills: 0,
            damage_dealt: 0.0,
            damage_taken: 0.0,
            player_invuln: 0.0,
            swing_timer: 0.0,
            player_hit_flash: 0.0,
            character_palette: character.palette,
            encountered: 0,
            wave: 0,
            level: 1,
            xp: 0,
            xp_next: xp_to_next(1),
            pending_level_ups: 0,
            choices: Vec::new(),
            choice_cursor: 0,
            boons: Vec::new(),
            bosses_killed: 0,
            elites_killed: 0,
            banner_text: format!("WAVE 1 · {}", WAVE_NAMES[0]),
            banner_timer: 2.6,
            damage_mult,
            attack_speed_mult: 1.0,
            move_speed_mult,
            boss_damage_mult,
            extra_shots: 0,
            area_mult: 1.0,
            xp_mult,
            pickup_radius: BASE_PICKUP_RADIUS,
            regen: 0.0,
            bonus_crit: 0.0,
            second_wind,
            second_wind_used: false,
            spawn_timer: 0.6,
            elite_timer: 32.0,
            boss_spawned_wave: None,
        }
    }

    pub fn time_left(&self) -> f64 {
        (BATTLE_DURATION - self.time).max(0.0)
    }

    pub fn finished(&self) -> bool {
        self.state != BattleState::Running
    }

    pub fn biome_name(&self) -> &'static str {
        self.map.biome_at(self.player_x, self.player_y).name()
    }

    pub fn wave_number(&self) -> usize {
        (self.wave + 1).min(WAVE_COUNT)
    }

    pub fn wave_name(&self) -> &'static str {
        WAVE_NAMES[self.wave.min(WAVE_COUNT - 1)]
    }

    pub fn progress(&self) -> f64 {
        (self.time / BATTLE_DURATION).clamp(0.0, 1.0)
    }

    pub fn boss(&self) -> Option<&Enemy> {
        self.enemies.iter().find(|enemy| enemy.boss)
    }

    pub fn choices_open(&self) -> bool {
        !self.choices.is_empty()
    }

    /// Walk toward a world-space point (for example a mouse click).
    pub fn set_move_target(&mut self, x: f64, y: f64) {
        if self.finished() || !x.is_finite() || !y.is_finite() {
            return;
        }
        self.move_target = Some((x, y));
    }

    pub fn clear_move_target(&mut self) {
        self.move_target = None;
    }

    pub fn tick(&mut self, dt: f64, input_x: f64, input_y: f64) {
        if self.finished() || !dt.is_finite() || dt <= 0.0 || self.choices_open() {
            return;
        }
        let remaining_time = (BATTLE_DURATION - self.time).max(0.0);
        let mut remaining = dt.min(remaining_time);
        let (ix, iy) = normalize_input(input_x, input_y);
        if ix != 0.0 || iy != 0.0 {
            self.move_target = None;
        }
        while remaining > 0.0 && !self.finished() && !self.choices_open() {
            let step = remaining.min(MAX_TICK);
            self.step(step, ix, iy);
            remaining -= step;
        }
        if !self.choices_open() {
            self.open_pending_choice();
        }
    }

    fn step(&mut self, dt: f64, input_x: f64, input_y: f64) {
        self.time += dt;
        self.player_invuln = (self.player_invuln - dt).max(0.0);
        self.swing_timer = (self.swing_timer - dt).max(0.0);
        self.player_hit_flash = (self.player_hit_flash - dt).max(0.0);
        self.banner_timer = (self.banner_timer - dt).max(0.0);
        if self.regen > 0.0 {
            self.hp = (self.hp + self.regen * dt).min(self.max_hp);
        }
        self.move_player(dt, input_x, input_y);
        self.spawn_wave(dt);
        self.fire_weapons(dt);
        self.update_projectiles(dt);
        self.update_enemies(dt);
        self.update_pickups(dt);
        self.update_particles(dt);
        if self.time + 1e-9 >= BATTLE_DURATION {
            self.time = BATTLE_DURATION;
            self.state = BattleState::Victory;
        } else if self.hp <= 0.0 {
            self.hp = 0.0;
            self.state = BattleState::Defeat;
        }
    }

    fn move_player(&mut self, dt: f64, input_x: f64, input_y: f64) {
        let speed_bonus = f64::from(self.stats.speed.clamp(-50, 200)) / 100.0;
        let speed = BASE_PLAYER_SPEED * (1.0 + speed_bonus * 0.55).max(0.55) * self.move_speed_mult;
        let (move_x, move_y) = if input_x != 0.0 || input_y != 0.0 {
            (input_x, input_y)
        } else if let Some((target_x, target_y)) = self.move_target {
            let dx = target_x - self.player_x;
            let dy = target_y - self.player_y;
            let distance = dx.hypot(dy);
            let step = speed * dt;
            if distance <= step.max(1e-6) {
                self.player_x = target_x;
                self.player_y = target_y;
                self.move_target = None;
                return;
            }
            (dx / distance, dy / distance)
        } else {
            return;
        };
        self.player_x += move_x * speed * dt;
        self.player_y += move_y * speed * dt;
    }

    fn spawn_wave(&mut self, dt: f64) {
        let wave = wave_for_time(self.time);
        if wave != self.wave {
            self.wave = wave;
            self.elite_timer = 32.0;
            self.set_banner(format!("WAVE {} · {}", wave + 1, WAVE_NAMES[wave]));
            self.vacuum_pickups();
        }
        if let Some(kind) = boss_for_wave(wave)
            && self.boss_spawned_wave != Some(wave)
        {
            self.boss_spawned_wave = Some(wave);
            let pos = self.spawn_position(-8.0);
            self.spawn_enemy(kind, pos.0, pos.1, false, true);
            self.set_banner(format!("☠ {} AWAKENS", boss_title(wave)));
        }
        if wave > 0 {
            self.elite_timer -= dt;
            if self.elite_timer <= 0.0 {
                self.elite_timer += 40.0;
                let kind = self.random_enemy_kind(wave);
                let pos = self.spawn_position(-2.0);
                self.spawn_enemy(kind, pos.0, pos.1, true, false);
            }
        }
        self.spawn_timer -= dt;
        let progress = self.progress();
        let extra_chance = 10 + (wave as u64) * 6;
        while self.spawn_timer <= 0.0 && self.enemies.len() < MAX_ENEMIES {
            let interval = (0.98 - 0.62 * progress) * (0.80 + fraction(self.rng.next_u64()) * 0.45);
            self.spawn_timer += interval.max(0.22);
            let kind = self.random_enemy_kind(wave);
            let jitter = self.rng.range(5) as f64 - 2.0;
            let pos = self.spawn_position(jitter);
            self.spawn_enemy(kind, pos.0, pos.1, false, false);
            if self.rng.range(100) < extra_chance && self.enemies.len() < MAX_ENEMIES {
                let extra = self.random_enemy_kind(wave);
                let pos = self.spawn_position(jitter + 3.0);
                self.spawn_enemy(extra, pos.0, pos.1, false, false);
            }
        }
    }

    fn random_enemy_kind(&mut self, wave: usize) -> EnemyKind {
        let roster = roster_for_wave(wave);
        let total: u64 = roster.iter().map(|(_, weight)| u64::from(*weight)).sum();
        let mut roll = self.rng.range(total.max(1));
        for (kind, weight) in roster {
            let weight = u64::from(*weight);
            if roll < weight {
                return *kind;
            }
            roll -= weight;
        }
        roster[0].0
    }

    fn spawn_position(&mut self, jitter: f64) -> (f64, f64) {
        let angle = fraction(self.rng.next_u64()) * TAU;
        let distance = SPAWN_MIN + fraction(self.rng.next_u64()) * (SPAWN_MAX - SPAWN_MIN) + jitter;
        (
            self.player_x + angle.cos() * distance,
            self.player_y + angle.sin() * distance,
        )
    }

    fn spawn_enemy(&mut self, kind: EnemyKind, x: f64, y: f64, elite: bool, boss: bool) {
        self.encountered |= 1 << kind.index();
        let profile = kind.profile();
        let progress = self.progress();
        let wave = self.wave as f64;
        let hp_scale = 1.0 + progress * 6.0 + wave * 0.15;
        let speed_scale = 0.92 + progress * 0.32;
        let damage_scale = 1.0 + progress * 2.1;
        let mut hp = profile.hp * hp_scale;
        let mut speed = profile.speed * speed_scale;
        let mut damage = profile.damage * damage_scale;
        let mut radius = profile.radius;
        if elite {
            hp *= 4.5;
            speed *= 0.9;
            damage *= 1.35;
            radius *= 1.2;
        }
        if boss {
            hp *= 8.0 + wave;
            speed *= 0.82;
            damage *= 1.6;
            radius *= 1.65;
        }
        self.enemies.push(Enemy {
            kind,
            x,
            y,
            hp,
            max_hp: hp,
            speed,
            damage,
            radius,
            hit_flash: 0.0,
            elite,
            boss,
            armor: profile.armor,
            phase: fraction(self.rng.next_u64()) * TAU,
        });
    }

    fn fire_weapons(&mut self, dt: f64) {
        let mut shots = Vec::new();
        let weapon_count = self.weapons.len();
        for index in 0..weapon_count {
            self.weapons[index].timer -= dt;
            if self.weapons[index].timer > 0.0 {
                continue;
            }
            let style = self.weapons[index].style;
            let Some(target_index) = self.nearest_enemy_index(style) else {
                continue;
            };
            let target = &self.enemies[target_index];
            let dx = target.x - self.player_x;
            let dy = target.y - self.player_y;
            let distance = (dx * dx + dy * dy).sqrt();
            if style == WeaponStyle::Melee && distance > 13.0 + target.radius {
                continue;
            }
            let crit_chance = (self.weapons[index].crit + self.bonus_crit).clamp(0.0, 100.0);
            let crit = self.rng.range(100) < crit_chance as u64;
            let damage = self.weapons[index].damage * if crit { 2.0 } else { 1.0 };
            self.weapons[index].timer =
                (self.weapons[index].cooldown / self.attack_speed_mult.max(0.25)).max(0.06);
            shots.push((index, target_index, damage, crit));
        }
        for (weapon_index, target_index, damage, crit) in shots {
            let style = self.weapons[weapon_index].style;
            match style {
                WeaponStyle::Melee => {
                    self.swing_timer = 0.16;
                    let tx = self.enemies[target_index].x;
                    let ty = self.enemies[target_index].y;
                    let reach = 3.0 * self.area_mult;
                    let reach2 = reach * reach;
                    let mut hits = Vec::new();
                    for (index, enemy) in self.enemies.iter().enumerate() {
                        let dx = enemy.x - tx;
                        let dy = enemy.y - ty;
                        if dx * dx + dy * dy <= reach2 {
                            hits.push(index);
                        }
                    }
                    hits.sort_unstable();
                    for index in hits.into_iter().rev() {
                        self.damage_enemy(index, damage, crit);
                    }
                    self.spawn_hit_particles(tx, ty, crit, ParticleKind::Slash);
                }
                WeaponStyle::Ranged => {
                    let target = &self.enemies[target_index];
                    let dx = target.x - self.player_x;
                    let dy = target.y - self.player_y;
                    let base = dy.atan2(dx);
                    let color_seed = self.weapons[weapon_index].appearance.primary;
                    for shot in 0..=self.extra_shots {
                        let offset = if self.extra_shots == 0 {
                            0.0
                        } else {
                            (shot as f64 - self.extra_shots as f64 / 2.0) * 0.16
                        };
                        let angle = base + offset;
                        self.projectiles.push(Projectile {
                            x: self.player_x,
                            y: self.player_y,
                            vx: angle.cos() * 48.0,
                            vy: angle.sin() * 48.0,
                            damage,
                            crit,
                            life: 1.35,
                            color_seed,
                        });
                    }
                }
            }
        }
    }

    fn nearest_enemy_index(&self, style: WeaponStyle) -> Option<usize> {
        let max_range = if style == WeaponStyle::Melee {
            18.0
        } else {
            64.0
        };
        let max_range2 = max_range * max_range;
        let mut best: Option<(usize, f64)> = None;
        for (index, enemy) in self.enemies.iter().enumerate() {
            let dx = enemy.x - self.player_x;
            let dy = enemy.y - self.player_y;
            let dist2 = dx * dx + dy * dy;
            if dist2 <= max_range2 && best.is_none_or(|(_, best_d)| dist2 < best_d) {
                best = Some((index, dist2));
            }
        }
        best.map(|(index, _)| index)
    }

    fn update_projectiles(&mut self, dt: f64) {
        let mut alive = Vec::new();
        let projectiles = std::mem::take(&mut self.projectiles);
        for mut projectile in projectiles {
            projectile.x += projectile.vx * dt;
            projectile.y += projectile.vy * dt;
            projectile.life -= dt;
            if projectile.life <= 0.0 {
                continue;
            }
            let mut hit_index = None;
            for (index, enemy) in self.enemies.iter().enumerate() {
                let dx = enemy.x - projectile.x;
                let dy = enemy.y - projectile.y;
                let reach = enemy.radius + 1.7;
                if dx * dx + dy * dy <= reach * reach {
                    hit_index = Some(index);
                    break;
                }
            }
            if let Some(index) = hit_index {
                self.damage_enemy(index, projectile.damage, projectile.crit);
                continue;
            }
            alive.push(projectile);
        }
        self.projectiles = alive;
    }

    fn damage_enemy(&mut self, index: usize, base_damage: f64, crit: bool) {
        if index >= self.enemies.len() {
            return;
        }
        let (ex, ey, killed);
        {
            let enemy = &mut self.enemies[index];
            let mut damage = base_damage * self.damage_mult;
            if enemy.elite || enemy.boss {
                damage *= self.boss_damage_mult;
            }
            damage *= (1.0 - enemy.armor).max(0.25);
            enemy.hp -= damage;
            enemy.hit_flash = 0.14;
            ex = enemy.x;
            ey = enemy.y;
            killed = enemy.hp <= 0.0;
        }
        self.damage_dealt += base_damage;
        self.spawn_hit_particles(
            ex,
            ey,
            crit,
            if crit {
                ParticleKind::Crit
            } else {
                ParticleKind::Hit
            },
        );
        if killed {
            self.kill_enemy(index);
        }
    }

    fn kill_enemy(&mut self, index: usize) {
        if index >= self.enemies.len() {
            return;
        }
        let removed = self.enemies.remove(index);
        self.kills += 1;
        self.spawn_hit_particles(removed.x, removed.y, false, ParticleKind::Death);
        if removed.boss {
            self.bosses_killed += 1;
            self.set_banner("WARDEN SLAIN");
        } else if removed.elite {
            self.elites_killed += 1;
        }
        let base_xp = u32::from(removed.kind.profile().xp);
        let xp_value = if removed.boss {
            base_xp * 20
        } else if removed.elite {
            base_xp * 4
        } else {
            base_xp
        };
        let gem_count = if removed.boss {
            3
        } else if removed.elite {
            2
        } else {
            1
        };
        let gem_value = (xp_value / gem_count).max(1) as u16;
        for index in 0..gem_count {
            let offset = if gem_count == 1 {
                0.0
            } else {
                index as f64 * 1.6 - (gem_count as f64 - 1.0) * 0.8
            };
            self.drop_xp(removed.x + offset, removed.y + offset, gem_value);
        }
        let heart_drops = if removed.boss {
            2
        } else if removed.elite || self.rng.range(100) < 6 {
            1
        } else {
            0
        };
        for index in 0..heart_drops {
            let offset = index as f64 * 1.4;
            self.drop_heart(removed.x + offset, removed.y);
        }
    }

    fn drop_xp(&mut self, x: f64, y: f64, value: u16) {
        if self.pickups.len() >= MAX_PICKUPS {
            self.gain_xp(u32::from(value));
        } else {
            self.pickups.push(Pickup {
                kind: PickupKind::Xp(value),
                x,
                y,
            });
        }
    }

    fn drop_heart(&mut self, x: f64, y: f64) {
        if self.pickups.len() < MAX_PICKUPS {
            self.pickups.push(Pickup {
                kind: PickupKind::Heart,
                x,
                y,
            });
        }
    }

    fn gain_xp(&mut self, raw_amount: u32) {
        let amount = ((f64::from(raw_amount) * self.xp_mult).round() as u32).max(1);
        self.xp = self.xp.saturating_add(amount);
        while self.xp >= self.xp_next {
            self.xp -= self.xp_next;
            self.level = self.level.saturating_add(1);
            self.pending_level_ups = self.pending_level_ups.saturating_add(1);
            self.xp_next = xp_to_next(self.level);
        }
    }

    fn open_pending_choice(&mut self) {
        if self.finished() || !self.choices.is_empty() || self.pending_level_ups == 0 {
            return;
        }
        self.pending_level_ups -= 1;
        let mut pool = Boon::ALL.to_vec();
        self.choices.clear();
        for _ in 0..3 {
            let index = self.rng.range(pool.len() as u64) as usize;
            self.choices.push(pool.swap_remove(index));
        }
        self.choice_cursor = 0;
    }

    pub fn move_choice(&mut self, delta: i32) {
        if self.choices.is_empty() {
            return;
        }
        let len = self.choices.len() as i32;
        self.choice_cursor = (self.choice_cursor as i32 + delta).rem_euclid(len) as usize;
    }

    pub fn choose_boon(&mut self, index: usize) -> bool {
        if self.finished() || index >= self.choices.len() {
            return false;
        }
        let boon = self.choices[index];
        self.apply_boon(boon);
        self.boons.push(boon);
        self.choices.clear();
        self.open_pending_choice();
        true
    }

    pub fn choose_selected(&mut self) -> bool {
        self.choose_boon(self.choice_cursor)
    }

    fn apply_boon(&mut self, boon: Boon) {
        match boon {
            Boon::Edge => self.damage_mult += 0.12,
            Boon::Fury => self.attack_speed_mult += 0.10,
            Boon::Vitality => {
                self.max_hp += 18.0;
                self.stats.health += 18;
                self.hp = (self.hp + 18.0).min(self.max_hp);
            }
            Boon::Swiftness => self.move_speed_mult *= 1.08,
            Boon::Keen => self.bonus_crit += 7.0,
            Boon::Aegis => self.stats.defense += 3,
            Boon::Regen => self.regen += 0.35,
            Boon::Greed => {
                self.xp_mult *= 1.15;
                self.pickup_radius *= 1.25;
            }
            Boon::Multishot => {
                self.extra_shots += 1;
                self.area_mult += 0.10;
            }
        }
    }

    fn spawn_hit_particles(&mut self, x: f64, y: f64, crit: bool, kind: ParticleKind) {
        if self.particles.len() > 140 {
            return;
        }
        let count = if kind == ParticleKind::Death {
            5
        } else if crit {
            3
        } else {
            2
        };
        for index in 0..count {
            let angle = self.rng.range(360) as f64 / 360.0 * TAU + index as f64 * 0.6;
            let speed = 4.0 + self.rng.range(8) as f64;
            let life = 0.20 + fraction(self.rng.next_u64()) * 0.22;
            self.particles.push(Particle {
                x,
                y,
                vx: angle.cos() * speed,
                vy: angle.sin() * speed,
                life,
                max_life: life,
                kind: if crit && kind == ParticleKind::Hit {
                    ParticleKind::Crit
                } else {
                    kind
                },
            });
        }
    }

    fn update_enemies(&mut self, dt: f64) {
        let mut damage_to_player: f64 = 0.0;
        let elapsed = self.time;
        for enemy in &mut self.enemies {
            enemy.hit_flash = (enemy.hit_flash - dt).max(0.0);
            step_enemy(enemy, self.player_x, self.player_y, dt, elapsed);
            let dx = self.player_x - enemy.x;
            let dy = self.player_y - enemy.y;
            let distance = (dx * dx + dy * dy).sqrt();
            if distance < enemy.radius + PLAYER_RADIUS && self.player_invuln <= 0.0 {
                damage_to_player = damage_to_player.max(enemy.damage);
            }
        }
        if damage_to_player > 0.0 && self.player_invuln <= 0.0 {
            self.hurt_player(damage_to_player);
        }
    }

    fn hurt_player(&mut self, raw_damage: f64) {
        let defense = f64::from(self.stats.defense.max(0));
        let taken = (raw_damage - defense * 0.35).max(0.8);
        self.hp -= taken;
        self.damage_taken += taken;
        self.player_invuln = 0.48;
        self.player_hit_flash = 0.2;
        self.spawn_hit_particles(self.player_x, self.player_y, false, ParticleKind::Hit);
        if self.hp > 0.0 {
            return;
        }
        if self.second_wind && !self.second_wind_used {
            self.second_wind_used = true;
            self.hp = (self.max_hp * 0.35).max(1.0);
            self.player_invuln = 2.2;
            self.set_banner("SECOND WIND");
            self.spawn_hit_particles(self.player_x, self.player_y, false, ParticleKind::Heal);
        } else {
            self.hp = 0.0;
            self.state = BattleState::Defeat;
        }
    }

    fn update_pickups(&mut self, dt: f64) {
        let mut remaining = Vec::new();
        let pickups = std::mem::take(&mut self.pickups);
        for mut pickup in pickups {
            let dx = self.player_x - pickup.x;
            let dy = self.player_y - pickup.y;
            let distance = (dx * dx + dy * dy).sqrt();
            if distance <= self.pickup_radius {
                let step = (26.0 * dt).min(distance);
                if distance > 1e-6 {
                    pickup.x += dx / distance * step;
                    pickup.y += dy / distance * step;
                }
                if distance <= 2.2 || step >= distance {
                    self.collect_pickup(pickup);
                    continue;
                }
            }
            remaining.push(pickup);
        }
        self.pickups = remaining;
    }

    fn vacuum_pickups(&mut self) {
        let pickups = std::mem::take(&mut self.pickups);
        for pickup in pickups {
            self.collect_pickup(pickup);
        }
    }

    fn collect_pickup(&mut self, pickup: Pickup) {
        match pickup.kind {
            PickupKind::Heart => {
                let heal = (self.max_hp * 0.18).max(3.5);
                self.hp = (self.hp + heal).min(self.max_hp);
                self.spawn_hit_particles(pickup.x, pickup.y, false, ParticleKind::Heal);
            }
            PickupKind::Xp(value) => self.gain_xp(u32::from(value)),
        }
    }

    fn update_particles(&mut self, dt: f64) {
        for particle in &mut self.particles {
            particle.x += particle.vx * dt;
            particle.y += particle.vy * dt;
            particle.vx *= (1.0 - dt * 2.4).max(0.0);
            particle.vy *= (1.0 - dt * 2.4).max(0.0);
            particle.life -= dt;
        }
        self.particles.retain(|particle| particle.life > 0.0);
    }

    fn set_banner(&mut self, text: impl Into<String>) {
        self.banner_text = text.into();
        self.banner_timer = 2.8;
    }
}

fn step_enemy(enemy: &mut Enemy, px: f64, py: f64, dt: f64, time: f64) {
    let dx = px - enemy.x;
    let dy = py - enemy.y;
    let distance = (dx * dx + dy * dy).sqrt().max(0.001);
    let nx = dx / distance;
    let ny = dy / distance;
    let (mx, my) = match enemy.kind {
        EnemyKind::Bat => {
            let sway = (time * 5.2 + enemy.phase).sin() * 0.85;
            (nx - ny * sway, ny + nx * sway)
        }
        EnemyKind::Wisp if distance <= 12.0 => (-ny * 0.9 + nx * 0.35, nx * 0.9 + ny * 0.35),
        _ => (nx, ny),
    };
    let len = (mx * mx + my * my).sqrt().max(0.001);
    enemy.x += mx / len * enemy.speed * dt;
    enemy.y += my / len * enemy.speed * dt;
}

fn xp_to_next(level: u32) -> u32 {
    6 + level * 4 + level * level / 5
}

fn normalize_input(x: f64, y: f64) -> (f64, f64) {
    let x = if x.is_finite() {
        x.clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let y = if y.is_finite() {
        y.clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let len = (x * x + y * y).sqrt();
    if len > 1.0 {
        (x / len, y / len)
    } else {
        (x, y)
    }
}

fn fraction(value: u64) -> f64 {
    (value >> 11) as f64 / ((1_u64 << 53) as f64)
}

fn build_weapons(depot: &Depot, character: &Stats, total: &Stats) -> Vec<WeaponRuntime> {
    let haste = f64::from(total.haste.clamp(-50, 300)) / 100.0;
    let mut weapons: Vec<WeaponRuntime> = depot
        .weapons()
        .into_iter()
        .map(|slot| {
            let style = match slot.item.appearance.shape % 6 {
                0 | 3 | 4 => WeaponStyle::Melee,
                _ => WeaponStyle::Ranged,
            };
            let damage = 2.0 + f64::from(slot.effective.attack) + f64::from(character.attack) * 0.5;
            let crit = f64::from(total.crit.clamp(0, 100));
            let cooldown = (slot.item.rate / (1.0 + haste * 0.75)).clamp(0.16, 1.4);
            WeaponRuntime {
                slot: slot.slot,
                name: slot.item.name,
                style,
                appearance: slot.item.appearance,
                damage: damage.max(1.0),
                cooldown,
                timer: 0.15,
                crit,
            }
        })
        .collect();
    if weapons.is_empty() {
        weapons.push(WeaponRuntime {
            slot: usize::MAX,
            name: "Paw Swipe".to_string(),
            style: WeaponStyle::Melee,
            appearance: Appearance {
                shape: 0,
                pattern: 0,
                primary: 0,
                secondary: 1,
                accent: 2,
            },
            damage: 4.0 + f64::from(character.attack) * 0.55,
            cooldown: 0.85,
            timer: 0.2,
            crit: f64::from(total.crit.clamp(0, 100)),
        });
    }
    weapons
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::items::{Item, ItemKind};

    fn ready_game() -> Game {
        Game::new(42)
    }

    fn test_enemy(kind: EnemyKind, x: f64, y: f64, hp: f64) -> Enemy {
        let profile = kind.profile();
        Enemy {
            kind,
            x,
            y,
            hp,
            max_hp: hp,
            speed: 0.0,
            damage: 0.0,
            radius: profile.radius,
            hit_flash: 0.0,
            elite: false,
            boss: false,
            armor: profile.armor,
            phase: 0.0,
        }
    }

    #[test]
    fn battle_spawns_enemies_and_player_moves() {
        let game = ready_game();
        let mut battle = Battle::new(&game, 7);
        let start_x = battle.player_x;
        battle.tick(0.5, 1.0, 0.0);
        assert!(battle.player_x > start_x);
        battle.tick(1.0, 0.0, 0.0);
        assert!(!battle.enemies.is_empty());
        assert!(battle.time > 1.4);
        assert_eq!(battle.wave_number(), 1);
    }

    #[test]
    fn click_target_moves_player_and_stops_on_arrival() {
        let game = ready_game();
        let mut battle = Battle::new(&game, 17);
        battle.enemies.clear();
        battle.set_move_target(6.0, 3.0);
        for _ in 0..240 {
            battle.tick(1.0 / 120.0, 0.0, 0.0);
        }
        assert!((battle.player_x - 6.0).abs() < 1e-6);
        assert!((battle.player_y - 3.0).abs() < 1e-6);
        assert!(battle.move_target.is_none());

        battle.set_move_target(-4.0, 0.0);
        battle.tick(0.05, 1.0, 0.0);
        assert!(battle.move_target.is_none());
    }

    #[test]
    fn weapons_damage_nearby_enemies() {
        let game = ready_game();
        let mut battle = Battle::new(&game, 11);
        battle
            .enemies
            .push(test_enemy(EnemyKind::Slime, 4.0, 0.0, 30.0));
        for _ in 0..20 {
            battle.tick(0.05, 0.0, 0.0);
        }
        assert!(battle.damage_dealt > 0.0 || battle.kills > 0);
    }

    #[test]
    fn delve_is_thirty_minutes_and_finishes_at_duration() {
        assert_eq!(BATTLE_DURATION, 1800.0);
        let game = ready_game();
        let mut battle = Battle::new(&game, 3);
        battle.time = BATTLE_DURATION - 0.2;
        battle.enemies.clear();
        battle.tick(0.5, 0.0, 0.0);
        assert!(battle.finished());
        assert_eq!(battle.state, BattleState::Victory);
        assert!((battle.time - BATTLE_DURATION).abs() < 0.001);
    }

    #[test]
    fn level_up_pauses_for_boon_choice_and_applies_it() {
        let game = ready_game();
        let mut battle = Battle::new(&game, 5);
        battle.gain_xp(500);
        assert!(battle.pending_level_ups > 0);
        battle.open_pending_choice();
        assert_eq!(battle.choices.len(), 3);
        let before_time = battle.time;
        battle.tick(0.5, 1.0, 0.0);
        assert_eq!(battle.time, before_time);
        let before_level = battle.level;
        assert!(battle.choose_boon(0));
        assert_eq!(battle.boons.len(), 1);
        assert_eq!(battle.level, before_level);
        assert!(!battle.finished());
        if !battle.choices_open() {
            battle.tick(0.05, 0.0, 0.0);
            assert!(battle.time > before_time);
        }
    }

    #[test]
    fn bosses_spawn_on_wave_transitions() {
        let game = ready_game();
        let mut battle = Battle::new(&game, 9);
        battle.time = WAVE_SECONDS * 3.0 - 0.01;
        battle.tick(0.1, 0.0, 0.0);
        assert_eq!(battle.wave_number(), 4);
        let boss = battle.boss().expect("boss should spawn");
        assert!(boss.boss);
        assert_eq!(boss.kind, EnemyKind::Golem);
        assert!(boss.max_hp > 200.0);
    }

    #[test]
    fn second_wind_survives_one_lethal_hit_per_run() {
        let mut game = ready_game();
        game.finish_run(crate::game::RunSummary {
            victory: true,
            kills: 500,
            elapsed: 1800.0,
            level: 25,
            wave: 10,
            bosses_killed: 3,
            encountered: 0x3ff,
        });
        let mut battle = Battle::new(&game, 21);
        assert!(battle.second_wind);
        battle.hurt_player(9999.0);
        assert_eq!(battle.state, BattleState::Running);
        assert!(battle.hp > 0.0);
        battle.player_invuln = 0.0;
        battle.hurt_player(9999.0);
        assert_eq!(battle.state, BattleState::Defeat);
    }

    #[test]
    fn profile_unlocks_empower_new_runs() {
        let mut game = ready_game();
        game.finish_run(crate::game::RunSummary {
            victory: false,
            kills: 10,
            elapsed: 20.0,
            level: 2,
            wave: 1,
            bosses_killed: 0,
            encountered: 0b1,
        });
        let battle = Battle::new(&game, 13);
        assert!(battle.move_speed_mult > 1.0);
    }

    #[test]
    fn generated_depot_weapons_are_used_in_battle() {
        let mut game = ready_game();
        game.depot.slots[0] = Some(Item::from_parts(
            123,
            ItemKind::Weapon,
            crate::game::items::Rarity::Epic,
        ));
        let battle = Battle::new(&game, 5);
        assert!(battle.weapons.iter().any(|weapon| weapon.slot == 0));
        assert!(battle.stats.health > 0);
    }
}
