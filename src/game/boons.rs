//! Level-up boons chosen during a Delve run.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Boon {
    Edge,
    Fury,
    Vitality,
    Swiftness,
    Keen,
    Aegis,
    Regen,
    Greed,
    Multishot,
}

impl Boon {
    pub const ALL: [Self; 9] = [
        Self::Edge,
        Self::Fury,
        Self::Vitality,
        Self::Swiftness,
        Self::Keen,
        Self::Aegis,
        Self::Regen,
        Self::Greed,
        Self::Multishot,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Edge => "Sharpened Edge",
            Self::Fury => "Frenzied Hands",
            Self::Vitality => "Hunter's Vigor",
            Self::Swiftness => "Fleet Boots",
            Self::Keen => "Keen Eye",
            Self::Aegis => "Iron Hide",
            Self::Regen => "Moonlit Salve",
            Self::Greed => "Night Greed",
            Self::Multishot => "Split Shot",
        }
    }

    pub fn tag(self) -> &'static str {
        match self {
            Self::Edge => "DMG",
            Self::Fury => "SPD",
            Self::Vitality => "HP",
            Self::Swiftness => "MOV",
            Self::Keen => "CRT",
            Self::Aegis => "DEF",
            Self::Regen => "REG",
            Self::Greed => "XP",
            Self::Multishot => "MULTI",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Edge => "+12% weapon damage",
            Self::Fury => "+10% attack speed",
            Self::Vitality => "+18 max HP, heal 18",
            Self::Swiftness => "+8% move speed",
            Self::Keen => "+7% crit chance",
            Self::Aegis => "+3 defense",
            Self::Regen => "+0.35 HP/sec",
            Self::Greed => "+15% XP, +25% pickup reach",
            Self::Multishot => "+1 ranged shot, +10% area",
        }
    }
}
