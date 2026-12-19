//! Persistent hunter profile: lifetime stats, achievements, and unlocks.

use crate::game::enemies::EnemyKind;
use crate::game::items::Item;

pub const ACHIEVEMENT_COUNT: usize = 14;
pub const UNLOCK_COUNT: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Achievement {
    FirstSteps,
    SwarmBreaker,
    Exterminator,
    NightOwl,
    HalfMoon,
    Dawnbreaker,
    GiantSlayer,
    TitanFall,
    LevelHead,
    Ascendant,
    EpicCollector,
    LegendSeeker,
    Veteran,
    PackRat,
}

impl Achievement {
    pub const ALL: [Self; ACHIEVEMENT_COUNT] = [
        Self::FirstSteps,
        Self::SwarmBreaker,
        Self::Exterminator,
        Self::NightOwl,
        Self::HalfMoon,
        Self::Dawnbreaker,
        Self::GiantSlayer,
        Self::TitanFall,
        Self::LevelHead,
        Self::Ascendant,
        Self::EpicCollector,
        Self::LegendSeeker,
        Self::Veteran,
        Self::PackRat,
    ];

    pub fn index(self) -> u32 {
        Self::ALL
            .iter()
            .position(|candidate| *candidate == self)
            .unwrap_or(0) as u32
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::FirstSteps => "First Steps",
            Self::SwarmBreaker => "Swarm Breaker",
            Self::Exterminator => "Exterminator",
            Self::NightOwl => "Night Owl",
            Self::HalfMoon => "Half Moon",
            Self::Dawnbreaker => "Dawnbreaker",
            Self::GiantSlayer => "Giant Slayer",
            Self::TitanFall => "Titan Fall",
            Self::LevelHead => "Level Head",
            Self::Ascendant => "Ascendant",
            Self::EpicCollector => "Epic Collector",
            Self::LegendSeeker => "Legend Seeker",
            Self::Veteran => "Veteran",
            Self::PackRat => "Pack Rat",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::FirstSteps => "Complete your first Delve run",
            Self::SwarmBreaker => "Defeat 500 enemies",
            Self::Exterminator => "Defeat 2,500 enemies",
            Self::NightOwl => "Survive 5 minutes in one run",
            Self::HalfMoon => "Survive 15 minutes in one run",
            Self::Dawnbreaker => "Clear the 30-minute Nightfall Delve",
            Self::GiantSlayer => "Defeat a Delve boss",
            Self::TitanFall => "Defeat 5 Delve bosses",
            Self::LevelHead => "Reach hunter level 10",
            Self::Ascendant => "Reach hunter level 25",
            Self::EpicCollector => "Find an Epic item",
            Self::LegendSeeker => "Find a Legendary item",
            Self::Veteran => "Complete 5 Delve runs",
            Self::PackRat => "Collect 12 pieces of gear",
        }
    }

    pub fn target(self) -> u64 {
        match self {
            Self::FirstSteps => 1,
            Self::SwarmBreaker => 500,
            Self::Exterminator => 2_500,
            Self::NightOwl => 300,
            Self::HalfMoon => 900,
            Self::Dawnbreaker => 1,
            Self::GiantSlayer => 1,
            Self::TitanFall => 5,
            Self::LevelHead => 10,
            Self::Ascendant => 25,
            Self::EpicCollector => 1,
            Self::LegendSeeker => 1,
            Self::Veteran => 5,
            Self::PackRat => 12,
        }
    }

    pub fn progress(self, profile: &Profile) -> u64 {
        let value = match self {
            Self::FirstSteps | Self::Veteran => u64::from(profile.runs),
            Self::SwarmBreaker | Self::Exterminator => profile.total_kills,
            Self::NightOwl | Self::HalfMoon => u64::from(profile.best_time),
            Self::Dawnbreaker => u64::from(profile.victories),
            Self::GiantSlayer | Self::TitanFall => profile.bosses_killed,
            Self::LevelHead | Self::Ascendant => u64::from(profile.best_level),
            Self::EpicCollector => u64::from(profile.epic_items),
            Self::LegendSeeker => u64::from(profile.legendary_items),
            Self::PackRat => u64::from(profile.total_loot),
        };
        value.min(self.target())
    }

    pub fn earned(self, profile: &Profile) -> bool {
        self.progress(profile) >= self.target()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unlock {
    Trailblazer,
    NightScholar,
    BossHunter,
    TreasureSense,
    SecondWind,
    DelversOath,
}

impl Unlock {
    pub const ALL: [Self; UNLOCK_COUNT] = [
        Self::Trailblazer,
        Self::NightScholar,
        Self::BossHunter,
        Self::TreasureSense,
        Self::SecondWind,
        Self::DelversOath,
    ];

    pub fn index(self) -> u32 {
        Self::ALL
            .iter()
            .position(|candidate| *candidate == self)
            .unwrap_or(0) as u32
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Trailblazer => "Trailblazer",
            Self::NightScholar => "Night Scholar",
            Self::BossHunter => "Boss Hunter",
            Self::TreasureSense => "Treasure Sense",
            Self::SecondWind => "Second Wind",
            Self::DelversOath => "Delver's Oath",
        }
    }

    pub fn effect(self) -> &'static str {
        match self {
            Self::Trailblazer => "+8% movement speed",
            Self::NightScholar => "+10% experience gain",
            Self::BossHunter => "+15% damage to elites and bosses",
            Self::TreasureSense => "+10 loot luck",
            Self::SecondWind => "Revive once per run at 35% HP",
            Self::DelversOath => "+10% weapon damage",
        }
    }

    pub fn requirement(self) -> &'static str {
        match self {
            Self::Trailblazer => "Complete your first Delve run",
            Self::NightScholar => "Reach hunter level 5",
            Self::BossHunter => "Defeat a Delve boss",
            Self::TreasureSense => "Find 2 Epic or Legendary items",
            Self::SecondWind => "Survive 15 minutes in one run",
            Self::DelversOath => "Clear the Nightfall Delve",
        }
    }

    pub fn flavor(self) -> &'static str {
        match self {
            Self::Trailblazer => "The night roads feel shorter now.",
            Self::NightScholar => "Every gem teaches a little more.",
            Self::BossHunter => "Wardens learn to fear your name.",
            Self::TreasureSense => "Fortune favours the bold.",
            Self::SecondWind => "Death blinks first.",
            Self::DelversOath => "Your blades remember the long night.",
        }
    }

    pub fn met(self, profile: &Profile) -> bool {
        match self {
            Self::Trailblazer => profile.runs >= 1,
            Self::NightScholar => profile.best_level >= 5,
            Self::BossHunter => profile.bosses_killed >= 1,
            Self::TreasureSense => profile.epic_items + profile.legendary_items >= 2,
            Self::SecondWind => profile.best_time >= 900,
            Self::DelversOath => profile.victories >= 1,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    pub runs: u32,
    pub victories: u32,
    pub total_kills: u64,
    pub total_time: u64,
    pub best_time: u32,
    pub best_wave: u32,
    pub bosses_killed: u64,
    pub best_level: u32,
    pub epic_items: u32,
    pub legendary_items: u32,
    pub total_loot: u32,
    encountered: u16,
    achievement_bits: u32,
    unlock_bits: u32,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            runs: 0,
            victories: 0,
            total_kills: 0,
            total_time: 0,
            best_time: 0,
            best_wave: 0,
            bosses_killed: 0,
            best_level: 1,
            epic_items: 0,
            legendary_items: 0,
            total_loot: 0,
            encountered: 0,
            achievement_bits: 0,
            unlock_bits: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RunSummary {
    pub victory: bool,
    pub kills: u32,
    pub elapsed: f64,
    pub level: u32,
    pub wave: u32,
    pub bosses_killed: u32,
    pub encountered: u16,
}

#[derive(Debug, Clone)]
pub struct RunRewards {
    pub loot: Vec<Item>,
    pub achievements: Vec<Achievement>,
    pub unlocks: Vec<Unlock>,
}

impl Profile {
    pub fn from_legacy(runs: u32, victories: u32) -> Self {
        Self {
            runs,
            victories: victories.min(runs),
            ..Self::default()
        }
    }

    pub fn has_achievement(&self, achievement: Achievement) -> bool {
        self.achievement_bits & (1 << achievement.index()) != 0
    }

    pub fn has_unlock(&self, unlock: Unlock) -> bool {
        self.unlock_bits & (1 << unlock.index()) != 0
    }

    pub fn earned_achievements(&self) -> usize {
        Achievement::ALL
            .iter()
            .filter(|achievement| self.has_achievement(**achievement))
            .count()
    }

    pub fn has_encountered(&self, kind: EnemyKind) -> bool {
        self.encountered & (1 << kind.index()) != 0
    }

    pub fn encountered_count(&self) -> usize {
        EnemyKind::ALL
            .iter()
            .filter(|kind| self.has_encountered(**kind))
            .count()
    }

    pub fn unlocked_count(&self) -> usize {
        Unlock::ALL
            .iter()
            .filter(|unlock| self.has_unlock(**unlock))
            .count()
    }

    pub fn grant_achievements(&mut self) -> Vec<Achievement> {
        let mut gained = Vec::new();
        for achievement in Achievement::ALL {
            if !self.has_achievement(achievement) && achievement.earned(self) {
                self.achievement_bits |= 1 << achievement.index();
                gained.push(achievement);
            }
        }
        gained
    }

    pub fn grant_unlocks(&mut self) -> Vec<Unlock> {
        let mut gained = Vec::new();
        for unlock in Unlock::ALL {
            if !self.has_unlock(unlock) && unlock.met(self) {
                self.unlock_bits |= 1 << unlock.index();
                gained.push(unlock);
            }
        }
        gained
    }

    pub fn record_run(&mut self, summary: RunSummary) {
        let seconds = summary
            .elapsed
            .max(0.0)
            .round()
            .clamp(0.0, f64::from(u32::MAX)) as u32;
        self.runs = self.runs.saturating_add(1);
        if summary.victory {
            self.victories = self.victories.saturating_add(1);
        }
        self.total_kills = self.total_kills.saturating_add(u64::from(summary.kills));
        self.total_time = self.total_time.saturating_add(u64::from(seconds));
        self.best_time = self.best_time.max(seconds);
        self.best_wave = self.best_wave.max(summary.wave.min(10));
        self.bosses_killed = self
            .bosses_killed
            .saturating_add(u64::from(summary.bosses_killed));
        self.best_level = self.best_level.max(summary.level.max(1));
        self.encountered |= summary.encountered;
    }

    pub fn record_loot(&mut self, loot: &[Item]) {
        for item in loot {
            self.total_loot = self.total_loot.saturating_add(1);
            match item.rarity {
                crate::game::items::Rarity::Epic => {
                    self.epic_items = self.epic_items.saturating_add(1)
                }
                crate::game::items::Rarity::Legendary => {
                    self.legendary_items = self.legendary_items.saturating_add(1)
                }
                _ => {}
            }
        }
    }

    pub fn sanitize(&mut self) {
        let valid = (1u32 << ACHIEVEMENT_COUNT) - 1;
        self.achievement_bits &= valid;
        let valid = (1u32 << UNLOCK_COUNT) - 1;
        self.unlock_bits &= valid;
        self.encountered &= (1u16 << EnemyKind::ALL.len()) - 1;
        self.victories = self.victories.min(self.runs);
        self.best_level = self.best_level.max(1);
        self.best_wave = self.best_wave.min(10);
        self.grant_achievements();
        self.grant_unlocks();
    }

    pub fn encode(&self) -> String {
        format!(
            "{}:{}:{}:{}:{}:{}:{}:{}:{}:{}:{}:{}:{}:{}",
            self.runs,
            self.victories,
            self.total_kills,
            self.total_time,
            self.best_time,
            self.best_wave,
            self.bosses_killed,
            self.best_level,
            self.epic_items,
            self.legendary_items,
            self.total_loot,
            self.encountered,
            self.achievement_bits,
            self.unlock_bits
        )
    }

    pub fn decode(text: &str) -> Result<Self, String> {
        let parts: Vec<&str> = text.split(':').collect();
        if parts.len() != 14 && parts.len() != 13 {
            return Err("invalid profile field".to_string());
        }
        let parse_u32 = |index: usize, key: &str| -> Result<u32, String> {
            parts[index]
                .parse()
                .map_err(|_| format!("invalid profile {key}"))
        };
        let parse_u64 = |index: usize, key: &str| -> Result<u64, String> {
            parts[index]
                .parse()
                .map_err(|_| format!("invalid profile {key}"))
        };
        let legacy = parts.len() == 13;
        let bits_offset = usize::from(!legacy);
        let parse_bits = |index: usize, key: &str| -> Result<u32, String> {
            parts[index + bits_offset]
                .parse()
                .map_err(|_| format!("invalid profile {key}"))
        };
        let encountered = if legacy {
            0
        } else {
            parts[11]
                .parse()
                .map_err(|_| "invalid profile encounters".to_string())?
        };
        Ok(Self {
            runs: parse_u32(0, "runs")?,
            victories: parse_u32(1, "victories")?,
            total_kills: parse_u64(2, "kills")?,
            total_time: parse_u64(3, "time")?,
            best_time: parse_u32(4, "best_time")?,
            best_wave: parse_u32(5, "best_wave")?,
            bosses_killed: parse_u64(6, "bosses")?,
            best_level: parse_u32(7, "best_level")?,
            epic_items: parse_u32(8, "epic_items")?,
            legendary_items: parse_u32(9, "legendary_items")?,
            total_loot: parse_u32(10, "total_loot")?,
            encountered,
            achievement_bits: parse_bits(11, "achievements")?,
            unlock_bits: parse_bits(12, "unlocks")?,
        })
    }
}

pub fn format_duration(seconds: f64) -> String {
    let total = seconds.max(0.0).floor() as u32;
    format!("{:02}:{:02}", total / 60, total % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn achievements_and_unlocks_unlock_from_profile_milestones() {
        let mut profile = Profile::default();
        assert!(profile.grant_achievements().is_empty());
        assert!(profile.grant_unlocks().is_empty());

        profile.record_run(RunSummary {
            victory: false,
            kills: 500,
            elapsed: 300.5,
            level: 5,
            wave: 2,
            bosses_killed: 1,
            encountered: 0b101,
        });
        let achievements = profile.grant_achievements();
        assert!(achievements.contains(&Achievement::FirstSteps));
        assert!(achievements.contains(&Achievement::SwarmBreaker));
        assert!(achievements.contains(&Achievement::NightOwl));
        assert!(achievements.contains(&Achievement::GiantSlayer));
        let unlocks = profile.grant_unlocks();
        assert!(unlocks.contains(&Unlock::Trailblazer));
        assert!(unlocks.contains(&Unlock::NightScholar));
        assert!(unlocks.contains(&Unlock::BossHunter));
        assert!(profile.grant_achievements().is_empty());
    }

    #[test]
    fn profile_round_trips_and_sanitizes() {
        let mut profile = Profile::default();
        profile.record_run(RunSummary {
            victory: true,
            kills: 120,
            elapsed: 1800.0,
            level: 26,
            wave: 10,
            bosses_killed: 3,
            encountered: 0xffff,
        });
        let text = profile.encode();
        let decoded = Profile::decode(&text).expect("decode");
        assert_eq!(decoded, profile);
        assert!(Profile::decode("bad").is_err());
    }

    #[test]
    fn duration_formats_as_minutes_and_seconds() {
        assert_eq!(format_duration(0.0), "00:00");
        assert_eq!(format_duration(125.9), "02:05");
        assert_eq!(format_duration(1800.0), "30:00");
    }
}
