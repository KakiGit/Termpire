//! Shared hunter palette and high-resolution sprites for camp and Delve.

use super::pixel::Rgb;

pub(crate) const WHITE: Rgb = Rgb::hex(0xFFF8E8);
pub(crate) const CREAM: Rgb = Rgb::hex(0xFFF2D0);
pub(crate) const OUTLINE: Rgb = Rgb::hex(0x24163F);
pub(crate) const SKIN: Rgb = Rgb::hex(0xFFE5CC);
pub(crate) const SKIN_SHADE: Rgb = Rgb::hex(0xE6AE93);
pub(crate) const EYE: Rgb = Rgb::hex(0x241A38);
pub(crate) const BLUSH: Rgb = Rgb::hex(0xFF8FA8);
pub(crate) const MOUTH: Rgb = Rgb::hex(0xB45A70);
pub(crate) const BOOT: Rgb = Rgb::hex(0x3B2A5C);
pub(crate) const GOLD_TRIM: Rgb = Rgb::hex(0xFFD166);

pub(crate) const BIG_HERO_SPRITE: [&str; 22] = [
    ".........ooooooo.........",
    ".......oobbbbbbboo.......",
    "......obbbbbbbbbbbo......",
    ".....ollllllllbbbbdo.....",
    "....oblllllllllbbbdbo....",
    "....obhhhhhhhhhhhhhbo....",
    "....obhhhhssssshhhhdo....",
    "....obhssssssssssshdo....",
    "....obhsswessswesshdo....",
    "....obhsseessseesshdo....",
    "....obhspssssssspshdo....",
    "....obhssssmmssssshdo....",
    "....obhssssssssssshdo....",
    "....occccccvgvcccccco....",
    "...obutttttttttttttTbo...",
    "....obutttttttttttTbo....",
    "....obutttgggggtttTbo....",
    "....obutttttttttttTbo....",
    "...odbutttttttttttTbdo...",
    "......oBBo.....oBBo......",
    "......oBBo.....oBBo......",
    ".....oBBBBo...oBBBBo.....",
];

pub(crate) const SMALL_HERO_SPRITE: [&str; 11] = [
    "....ooooo....",
    "...obbbbbo...",
    "..oblllllbo..",
    ".obhssssshbo.",
    ".obhseseshbo.",
    ".obhspspshbo.",
    "..osssmssso..",
    ".cobbbbbbboc.",
    ".cobbbgggboc.",
    "..obddddddo..",
    "..oBBo.oBBo..",
];

#[derive(Debug, Clone, Copy)]
pub(crate) struct HeroLook {
    pub body: Rgb,
    pub body_light: Rgb,
    pub body_dark: Rgb,
    pub tunic: Rgb,
    pub tunic_light: Rgb,
    pub tunic_dark: Rgb,
    pub hair: Rgb,
    pub accent: Rgb,
}

pub(crate) fn hero_look(palette: u8) -> HeroLook {
    let (body, hair, accent) = match palette % 6 {
        0 => (0xF3A8C8, 0x6C4AB6, 0x8FE3D1),
        1 => (0x8FE3D1, 0x7A4E9C, 0xFF9EC4),
        2 => (0xB8A7FF, 0x9A5A2E, 0x8FD8FF),
        3 => (0x8FD8FF, 0x4A3D9E, 0xFFD86B),
        4 => (0xFFB7C8, 0x3F5B8C, 0xFFE08A),
        _ => (0xFFD08A, 0x5A3E7A, 0x8FE3D1),
    };
    let body = Rgb::hex(body);
    let tunic = body.lerp(Rgb::hex(0x241D4A), 0.62);
    HeroLook {
        body,
        body_light: body.lerp(CREAM, 0.30),
        body_dark: body.lerp(Rgb::hex(0x2B1C5A), 0.36),
        tunic,
        tunic_light: tunic.lerp(CREAM, 0.28),
        tunic_dark: tunic.lerp(Rgb::hex(0x0D0A1E), 0.35),
        hair: Rgb::hex(hair),
        accent: Rgb::hex(accent),
    }
}

/// Map one hero sprite character to its palette color, with hit-flash support.
pub(crate) fn hero_color(look: HeroLook, ch: char, flash: f64) -> Option<Rgb> {
    let color = match ch {
        'o' => OUTLINE,
        'h' => look.hair,
        'l' => look.body_light,
        's' => SKIN,
        'e' => EYE,
        'w' => WHITE,
        'p' => BLUSH,
        'm' => MOUTH,
        'c' => look.accent,
        'v' => look.accent.shade(0.72),
        'b' => look.body,
        'd' => look.body_dark,
        'g' => GOLD_TRIM,
        'B' => BOOT,
        _ => return None,
    };
    Some(color.lerp(WHITE, flash))
}
