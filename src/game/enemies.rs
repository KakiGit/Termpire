//! Enemy archetypes, wave schedule, and spawning roster for the Delve.

pub const WAVE_COUNT: usize = 10;
pub const WAVE_SECONDS: f64 = 180.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EnemyKind {
    Slime,
    Bat,
    Beetle,
    Wisp,
    Skeleton,
    Goblin,
    Wraith,
    Myconid,
    Imp,
    Golem,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyBehavior {
    Chase,
    Weave,
    Orbit,
}

#[derive(Debug, Clone, Copy)]
pub struct EnemyProfile {
    pub name: &'static str,
    pub hp: f64,
    pub speed: f64,
    pub damage: f64,
    pub radius: f64,
    pub armor: f64,
    pub xp: u16,
    pub behavior: EnemyBehavior,
}

const PROFILES: [EnemyProfile; 10] = [
    EnemyProfile {
        name: "Slime",
        hp: 8.0,
        speed: 5.6,
        damage: 1.8,
        radius: 2.4,
        armor: 0.0,
        xp: 1,
        behavior: EnemyBehavior::Chase,
    },
    EnemyProfile {
        name: "Bat",
        hp: 6.0,
        speed: 11.5,
        damage: 1.5,
        radius: 2.2,
        armor: 0.0,
        xp: 1,
        behavior: EnemyBehavior::Weave,
    },
    EnemyProfile {
        name: "Beetle",
        hp: 18.0,
        speed: 4.4,
        damage: 2.6,
        radius: 2.9,
        armor: 0.18,
        xp: 2,
        behavior: EnemyBehavior::Chase,
    },
    EnemyProfile {
        name: "Wisp",
        hp: 12.0,
        speed: 8.6,
        damage: 2.1,
        radius: 2.3,
        armor: 0.0,
        xp: 3,
        behavior: EnemyBehavior::Orbit,
    },
    EnemyProfile {
        name: "Skeleton",
        hp: 24.0,
        speed: 6.8,
        damage: 3.0,
        radius: 2.6,
        armor: 0.05,
        xp: 4,
        behavior: EnemyBehavior::Chase,
    },
    EnemyProfile {
        name: "Goblin",
        hp: 14.0,
        speed: 9.8,
        damage: 2.4,
        radius: 2.3,
        armor: 0.0,
        xp: 3,
        behavior: EnemyBehavior::Weave,
    },
    EnemyProfile {
        name: "Wraith",
        hp: 20.0,
        speed: 7.8,
        damage: 2.8,
        radius: 2.5,
        armor: 0.0,
        xp: 4,
        behavior: EnemyBehavior::Orbit,
    },
    EnemyProfile {
        name: "Myconid",
        hp: 30.0,
        speed: 3.8,
        damage: 3.2,
        radius: 3.0,
        armor: 0.15,
        xp: 5,
        behavior: EnemyBehavior::Chase,
    },
    EnemyProfile {
        name: "Imp",
        hp: 16.0,
        speed: 10.8,
        damage: 2.2,
        radius: 2.3,
        armor: 0.0,
        xp: 4,
        behavior: EnemyBehavior::Weave,
    },
    EnemyProfile {
        name: "Golem",
        hp: 52.0,
        speed: 3.5,
        damage: 5.0,
        radius: 3.6,
        armor: 0.22,
        xp: 8,
        behavior: EnemyBehavior::Chase,
    },
];

impl EnemyKind {
    pub const ALL: [Self; 10] = [
        Self::Slime,
        Self::Bat,
        Self::Beetle,
        Self::Wisp,
        Self::Skeleton,
        Self::Goblin,
        Self::Wraith,
        Self::Myconid,
        Self::Imp,
        Self::Golem,
    ];

    pub fn index(self) -> usize {
        match self {
            Self::Slime => 0,
            Self::Bat => 1,
            Self::Beetle => 2,
            Self::Wisp => 3,
            Self::Skeleton => 4,
            Self::Goblin => 5,
            Self::Wraith => 6,
            Self::Myconid => 7,
            Self::Imp => 8,
            Self::Golem => 9,
        }
    }

    pub fn profile(self) -> EnemyProfile {
        PROFILES[self.index()]
    }

    pub fn name(self) -> &'static str {
        self.profile().name
    }

    pub fn role(self) -> &'static str {
        match self {
            Self::Slime => "Swarm ooze",
            Self::Bat => "Swift flyer",
            Self::Beetle => "Armoured crawler",
            Self::Wisp => "Arcane orbiter",
            Self::Skeleton => "Undead sentinel",
            Self::Goblin => "Cunning skirmisher",
            Self::Wraith => "Restless spirit",
            Self::Myconid => "Fungal brute",
            Self::Imp => "Infernal trickster",
            Self::Golem => "Heavy juggernaut",
        }
    }

    pub fn lore(self) -> &'static str {
        match self {
            Self::Slime => "A wobbling ooze that arrives in numbers and never stops bouncing.",
            Self::Bat => "A fluttering night hunter that weaves past your guard.",
            Self::Beetle => "A plated burrower whose shell shrugs off glancing blows.",
            Self::Wisp => "A restless lantern spirit that circles just out of reach.",
            Self::Skeleton => "Old bones held together by moonlit spite.",
            Self::Goblin => "A cackling scavenger that darts in for a quick cut.",
            Self::Wraith => "A drifting shade that phases around the living.",
            Self::Myconid => "A walking toadstool that soaks up blows and spits spores.",
            Self::Imp => "A horned mischief-maker that flits through the dark.",
            Self::Golem => "A stone guardian that hits like a falling tower.",
        }
    }

    pub fn behavior_label(self) -> &'static str {
        match self.profile().behavior {
            EnemyBehavior::Chase => "Relentless",
            EnemyBehavior::Weave => "Evasive",
            EnemyBehavior::Orbit => "Orbiting",
        }
    }
}

pub const WAVE_NAMES: [&str; WAVE_COUNT] = [
    "Duskfall",
    "Moonrise",
    "Silver Mist",
    "Howling Dark",
    "Blood Moon",
    "Witchlight",
    "Starfall",
    "The Long Night",
    "Wraithtide",
    "Nightfall",
];

const ROSTER_DUSKFALL: &[(EnemyKind, u8)] = &[(EnemyKind::Slime, 75), (EnemyKind::Bat, 25)];
const ROSTER_MOONRISE: &[(EnemyKind, u8)] = &[
    (EnemyKind::Slime, 45),
    (EnemyKind::Bat, 30),
    (EnemyKind::Goblin, 15),
    (EnemyKind::Beetle, 10),
];
const ROSTER_SILVER_MIST: &[(EnemyKind, u8)] = &[
    (EnemyKind::Slime, 30),
    (EnemyKind::Bat, 22),
    (EnemyKind::Beetle, 16),
    (EnemyKind::Wisp, 16),
    (EnemyKind::Myconid, 8),
    (EnemyKind::Goblin, 8),
];
const ROSTER_HOWLING_DARK: &[(EnemyKind, u8)] = &[
    (EnemyKind::Slime, 20),
    (EnemyKind::Bat, 20),
    (EnemyKind::Beetle, 15),
    (EnemyKind::Wisp, 15),
    (EnemyKind::Skeleton, 15),
    (EnemyKind::Goblin, 10),
    (EnemyKind::Myconid, 5),
];
const ROSTER_BLOOD_MOON: &[(EnemyKind, u8)] = &[
    (EnemyKind::Beetle, 10),
    (EnemyKind::Bat, 18),
    (EnemyKind::Wisp, 16),
    (EnemyKind::Skeleton, 16),
    (EnemyKind::Goblin, 18),
    (EnemyKind::Myconid, 10),
    (EnemyKind::Imp, 12),
];
const ROSTER_WITCHLIGHT: &[(EnemyKind, u8)] = &[
    (EnemyKind::Bat, 12),
    (EnemyKind::Wisp, 18),
    (EnemyKind::Skeleton, 15),
    (EnemyKind::Goblin, 8),
    (EnemyKind::Wraith, 15),
    (EnemyKind::Myconid, 12),
    (EnemyKind::Imp, 15),
    (EnemyKind::Golem, 5),
];
const ROSTER_STARFALL: &[(EnemyKind, u8)] = &[
    (EnemyKind::Slime, 6),
    (EnemyKind::Bat, 10),
    (EnemyKind::Wisp, 15),
    (EnemyKind::Skeleton, 18),
    (EnemyKind::Wraith, 16),
    (EnemyKind::Myconid, 10),
    (EnemyKind::Imp, 15),
    (EnemyKind::Golem, 10),
];
const ROSTER_LONG_NIGHT: &[(EnemyKind, u8)] = &[
    (EnemyKind::Bat, 8),
    (EnemyKind::Wisp, 12),
    (EnemyKind::Skeleton, 18),
    (EnemyKind::Wraith, 18),
    (EnemyKind::Myconid, 12),
    (EnemyKind::Imp, 14),
    (EnemyKind::Golem, 18),
];
const ROSTER_WRAITHTIDE: &[(EnemyKind, u8)] = &[
    (EnemyKind::Bat, 8),
    (EnemyKind::Wisp, 14),
    (EnemyKind::Skeleton, 14),
    (EnemyKind::Wraith, 24),
    (EnemyKind::Myconid, 10),
    (EnemyKind::Imp, 14),
    (EnemyKind::Golem, 16),
];
const ROSTER_NIGHTFALL: &[(EnemyKind, u8)] = &[
    (EnemyKind::Bat, 8),
    (EnemyKind::Wisp, 10),
    (EnemyKind::Skeleton, 16),
    (EnemyKind::Wraith, 22),
    (EnemyKind::Myconid, 12),
    (EnemyKind::Imp, 14),
    (EnemyKind::Golem, 18),
];

const ROSTERS: [&[(EnemyKind, u8)]; WAVE_COUNT] = [
    ROSTER_DUSKFALL,
    ROSTER_MOONRISE,
    ROSTER_SILVER_MIST,
    ROSTER_HOWLING_DARK,
    ROSTER_BLOOD_MOON,
    ROSTER_WITCHLIGHT,
    ROSTER_STARFALL,
    ROSTER_LONG_NIGHT,
    ROSTER_WRAITHTIDE,
    ROSTER_NIGHTFALL,
];

pub fn wave_for_time(time: f64) -> usize {
    ((time.max(0.0) / WAVE_SECONDS).floor() as usize).min(WAVE_COUNT - 1)
}

pub fn roster_for_wave(wave: usize) -> &'static [(EnemyKind, u8)] {
    ROSTERS[wave.min(WAVE_COUNT - 1)]
}

pub fn boss_for_wave(wave: usize) -> Option<EnemyKind> {
    matches!(wave, 3 | 6 | 9).then_some(EnemyKind::Golem)
}

pub fn boss_title(wave: usize) -> &'static str {
    match wave {
        3 => "Dusk Warden",
        6 => "Blood Warden",
        _ => "Nightfall Warden",
    }
}

/// First wave in which an enemy archetype can appear.
pub fn first_wave(kind: EnemyKind) -> usize {
    (0..WAVE_COUNT)
        .find(|wave| {
            roster_for_wave(*wave)
                .iter()
                .any(|(candidate, _)| *candidate == kind)
        })
        .unwrap_or(0)
        + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enemy_profiles_are_distinct() {
        let mut names = std::collections::HashSet::new();
        let mut stats = std::collections::HashSet::new();
        for kind in EnemyKind::ALL {
            let profile = kind.profile();
            names.insert(profile.name);
            stats.insert((profile.hp as i32, profile.speed as i32, profile.xp));
        }
        assert_eq!(names.len(), EnemyKind::ALL.len());
        assert_eq!(stats.len(), EnemyKind::ALL.len());
        assert_eq!(EnemyKind::ALL.len(), 10);
        assert!(EnemyKind::Golem.profile().armor > 0.0);
        assert!(EnemyKind::Bat.profile().behavior == EnemyBehavior::Weave);
    }

    #[test]
    fn waves_and_bosses_cover_the_full_night() {
        assert_eq!(wave_for_time(0.0), 0);
        assert_eq!(wave_for_time(179.9), 0);
        assert_eq!(wave_for_time(180.0), 1);
        assert_eq!(wave_for_time(1800.0), WAVE_COUNT - 1);
        let bosses: Vec<usize> = (0..WAVE_COUNT)
            .filter(|wave| boss_for_wave(*wave).is_some())
            .collect();
        assert_eq!(bosses, vec![3, 6, 9]);
        for wave in 0..WAVE_COUNT {
            assert!(
                roster_for_wave(wave)
                    .iter()
                    .map(|(_, w)| *w as u32)
                    .sum::<u32>()
                    > 0
            );
        }
        for kind in EnemyKind::ALL {
            let wave = first_wave(kind);
            assert!((1..=WAVE_COUNT).contains(&wave));
        }
    }
}
