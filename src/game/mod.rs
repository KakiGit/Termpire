pub mod battle;
pub mod biome;
pub mod items;

pub use battle::{Battle, BattleState};
pub use items::{Character, Depot, Item, ItemKind as GearKind, Rarity, Stats};

use crate::rng::Rng;

const HERO_SALT: u64 = 0x4857_4943_4B57_0001;
const LOOT_SALT: u64 = 0xD31B_0001_CAFE_BABE;

/// One hunter's persistent build: identity, loot roll state, and Depot.
#[derive(Debug, Clone, PartialEq)]
pub struct Game {
    pub(crate) hero_seed: u64,
    pub(crate) rng: Rng,
    pub(crate) character: Character,
    pub(crate) depot: Depot,
    pub(crate) runs: u32,
    pub(crate) victories: u32,
}

impl Game {
    pub fn new(seed: u64) -> Self {
        let hero_seed = seed ^ HERO_SALT;
        Self {
            hero_seed,
            rng: Rng::from_seed(seed ^ LOOT_SALT),
            character: Character::generate(hero_seed),
            depot: Depot::starter(hero_seed),
            runs: 0,
            victories: 0,
        }
    }

    pub fn restore(
        hero_seed: u64,
        rng_state: u64,
        depot: Depot,
        runs: u32,
        victories: u32,
    ) -> Self {
        Self {
            hero_seed,
            rng: Rng::from_state(rng_state),
            character: Character::generate(hero_seed),
            depot,
            runs,
            victories,
        }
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

    pub fn runs(&self) -> u32 {
        self.runs
    }

    pub fn victories(&self) -> u32 {
        self.victories
    }

    pub fn battle_stats(&self) -> Stats {
        self.character.stats.plus(self.depot.total_stats())
    }

    /// Finish a Delve run: roll loot into empty Depot cubbies and count the run.
    pub fn finish_run(&mut self, victory: bool, kills: u32, elapsed: f64) -> Vec<Item> {
        let mut loot = Vec::new();
        let count = if victory {
            2
        } else if kills >= 5 && elapsed >= 8.0 {
            1
        } else {
            0
        };
        let luck_bonus = (kills / 8).min(22) + if victory { 12 } else { 0 };
        for index in 0..count {
            let rarity = items::roll_rarity(&mut self.rng, luck_bonus);
            let kind = if victory && index % 2 == 1 {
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
        self.runs = self.runs.saturating_add(1);
        if victory {
            self.victories = self.victories.saturating_add(1);
        }
        loot
    }

    pub fn sanitize(&mut self) {
        self.runs = self.runs.min(1_000_000);
        self.victories = self.victories.min(self.runs);
        self.character = Character::generate(self.hero_seed);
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
    fn a_victory_awards_two_items_and_counts_the_run() {
        let mut game = Game::new(7);
        let before = game.depot().item_count();
        let loot = game.finish_run(true, 40, 45.0);
        assert_eq!(loot.len(), 2);
        assert_eq!(game.depot().item_count(), before + 2);
        assert_eq!((game.runs(), game.victories()), (1, 1));
    }

    #[test]
    fn a_short_defeat_awards_nothing() {
        let mut game = Game::new(7);
        let loot = game.finish_run(false, 2, 5.0);
        assert!(loot.is_empty());
        assert_eq!((game.runs(), game.victories()), (1, 0));
    }
}
