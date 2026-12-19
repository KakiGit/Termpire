pub mod battle;
pub mod biome;
pub mod boons;
pub mod enemies;
pub mod items;
pub mod progression;

pub use battle::{Battle, BattleState, Boon};
pub use items::{Character, Depot, Item, ItemKind as GearKind, Rarity, Stats};
pub use progression::{Achievement, Profile, RunRewards, RunSummary, Unlock};

use crate::rng::Rng;

const HERO_SALT: u64 = 0x4857_4943_4B57_0001;
const LOOT_SALT: u64 = 0xD31B_0001_CAFE_BABE;

/// One hunter's persistent build: identity, loot roll state, Depot, and profile.
#[derive(Debug, Clone, PartialEq)]
pub struct Game {
    pub(crate) hero_seed: u64,
    pub(crate) rng: Rng,
    pub(crate) character: Character,
    pub(crate) depot: Depot,
    pub(crate) profile: Profile,
}

impl Game {
    pub fn new(seed: u64) -> Self {
        let hero_seed = seed ^ HERO_SALT;
        Self {
            hero_seed,
            rng: Rng::from_seed(seed ^ LOOT_SALT),
            character: Character::generate(hero_seed),
            depot: Depot::starter(hero_seed),
            profile: Profile::default(),
        }
    }

    pub fn restore(hero_seed: u64, rng_state: u64, depot: Depot, profile: Profile) -> Self {
        Self {
            hero_seed,
            rng: Rng::from_state(rng_state),
            character: Character::generate(hero_seed),
            depot,
            profile,
        }
    }

    /// Start a fresh hero while keeping account-wide Codex progress.
    pub fn with_fresh_hero(seed: u64, profile: Profile) -> Self {
        let mut game = Self::new(seed);
        game.profile = profile;
        game
    }

    pub fn character(&self) -> &Character {
        &self.character
    }

    pub fn depot(&self) -> &Depot {
        &self.depot
    }

    pub fn depot_mut(&mut self) -> &mut Depot {
        &mut self.depot
    }

    pub fn profile(&self) -> &Profile {
        &self.profile
    }

    pub fn has_unlock(&self, unlock: Unlock) -> bool {
        self.profile.has_unlock(unlock)
    }

    pub fn runs(&self) -> u32 {
        self.profile.runs
    }

    pub fn victories(&self) -> u32 {
        self.profile.victories
    }

    pub fn battle_stats(&self) -> Stats {
        self.character.stats.plus(self.depot.total_stats())
    }

    /// Finish a Delve run: update the profile, roll loot, and grant rewards.
    pub fn finish_run(&mut self, summary: RunSummary) -> RunRewards {
        self.profile.record_run(summary);
        let loot = self.roll_run_loot(summary);
        self.profile.record_loot(&loot);
        let achievements = self.profile.grant_achievements();
        let unlocks = self.profile.grant_unlocks();
        RunRewards {
            loot,
            achievements,
            unlocks,
        }
    }

    fn roll_run_loot(&mut self, summary: RunSummary) -> Vec<Item> {
        let count = loot_count(summary);
        let luck_bonus = (summary.kills / 20).min(20)
            + summary.wave.min(10) * 3
            + if summary.victory { 15 } else { 0 }
            + if self.has_unlock(Unlock::TreasureSense) {
                10
            } else {
                0
            };
        let mut loot = Vec::new();
        for index in 0..count {
            let rarity = items::roll_rarity(&mut self.rng, luck_bonus);
            let kind = if index % 2 == 1 {
                items::ItemKind::Decor
            } else if self.rng.range(2) == 0 {
                items::ItemKind::Weapon
            } else {
                items::ItemKind::Decor
            };
            let item = Item::random(&mut self.rng, kind, rarity);
            if self.depot.add(item.clone()).is_some() {
                loot.push(item);
            }
        }
        loot
    }

    pub fn sanitize(&mut self) {
        self.profile.sanitize();
        self.character = Character::generate(self.hero_seed);
    }
}

fn loot_count(summary: RunSummary) -> u32 {
    if summary.victory {
        3
    } else if summary.elapsed >= 90.0 || summary.wave >= 2 {
        2
    } else if summary.kills >= 5 && summary.elapsed >= 8.0 {
        1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_hero_is_deterministic() {
        assert_eq!(Game::new(42), Game::new(42));
        assert_ne!(Game::new(42).character(), Game::new(43).character());
        assert_eq!(Game::new(42).depot().item_count(), 2);
    }

    #[test]
    fn a_victory_awards_three_items_and_unlocks_progression() {
        let mut game = Game::new(7);
        let before = game.depot().item_count();
        let rewards = game.finish_run(RunSummary {
            victory: true,
            kills: 400,
            elapsed: 1800.0,
            level: 26,
            wave: 10,
            bosses_killed: 3,
            encountered: 0x3ff,
        });
        assert_eq!(rewards.loot.len(), 3);
        assert_eq!(game.depot().item_count(), before + 3);
        assert_eq!((game.runs(), game.victories()), (1, 1));
        assert!(game.has_unlock(Unlock::DelversOath));
        assert!(game.profile().has_achievement(Achievement::Dawnbreaker));
    }

    #[test]
    fn a_short_defeat_awards_nothing() {
        let mut game = Game::new(7);
        let rewards = game.finish_run(RunSummary {
            victory: false,
            kills: 2,
            elapsed: 5.0,
            level: 1,
            wave: 1,
            bosses_killed: 0,
            encountered: 0b11,
        });
        assert!(rewards.loot.is_empty());
        assert_eq!((game.runs(), game.victories()), (1, 0));
        assert!(rewards.achievements.contains(&Achievement::FirstSteps));
        assert!(rewards.unlocks.contains(&Unlock::Trailblazer));
    }

    #[test]
    fn a_fresh_hero_keeps_profile_progress() {
        let mut game = Game::new(7);
        game.finish_run(RunSummary {
            victory: false,
            kills: 40,
            elapsed: 100.0,
            level: 3,
            wave: 2,
            bosses_killed: 0,
            encountered: 0b101,
        });
        let profile = game.profile().clone();
        let fresh = Game::with_fresh_hero(99, profile.clone());
        assert_eq!(fresh.profile(), &profile);
        assert_ne!(fresh.character().seed, game.character().seed);
    }
}
