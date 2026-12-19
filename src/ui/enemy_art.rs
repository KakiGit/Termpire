//! Truecolor shape-based enemy and hunter art shared by the Delve and Codex.
//!
//! Art is authored in a canonical ~28×28 pixel grid centered on (0, 0) and
//! rendered through a small surface trait so the same drawings appear in
//! native-resolution battle scenes and compact Bestiary portraits.

use crate::game::enemies::EnemyKind;

use super::hero_art::{HeroLook, OUTLINE, WHITE};
use super::pixel::Rgb;

const SHADOW: Rgb = Rgb::hex(0x0B0718);
const EYE_DARK: Rgb = Rgb::hex(0x221733);
const BLUSH: Rgb = Rgb::hex(0xFF8FA8);
const MOUTH: Rgb = Rgb::hex(0x9E4058);
const GOLD: Rgb = Rgb::hex(0xFFD166);
const GOLD_LIGHT: Rgb = Rgb::hex(0xFFF0B8);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EnemyRank {
    Normal,
    Elite,
    Boss,
}

impl EnemyRank {
    pub(crate) fn new(elite: bool, boss: bool) -> Self {
        if boss {
            Self::Boss
        } else if elite {
            Self::Elite
        } else {
            Self::Normal
        }
    }
}

pub(crate) trait SpriteSurface {
    fn fill_rect(&mut self, x: f64, y: f64, w: f64, h: f64, color: Rgb);
    fn blend_rect(&mut self, x: f64, y: f64, w: f64, h: f64, color: Rgb, alpha: f64);
    fn fill_ellipse(&mut self, cx: f64, cy: f64, rx: f64, ry: f64, color: Rgb);
    fn blend_ellipse(&mut self, cx: f64, cy: f64, rx: f64, ry: f64, color: Rgb, alpha: f64);
    fn point(&mut self, x: f64, y: f64, size: f64, color: Rgb);
}

#[derive(Debug, Clone, Copy)]
struct Palette {
    body: Rgb,
    dark: Rgb,
    light: Rgb,
    accent: Rgb,
    outline: Rgb,
}

impl Palette {
    fn shaded(self, rank: EnemyRank, flash: f64) -> Self {
        let tint = match rank {
            EnemyRank::Normal => 0.0,
            EnemyRank::Elite => 0.16,
            EnemyRank::Boss => 0.26,
        };
        let outline = match rank {
            EnemyRank::Normal => self.outline,
            EnemyRank::Elite => Rgb::hex(0xB8860B),
            EnemyRank::Boss => Rgb::hex(0xFFE08A),
        };
        let body = self.body.lerp(GOLD, tint).lerp(WHITE, flash);
        let dark = self.dark.lerp(GOLD, tint * 0.6).lerp(WHITE, flash);
        let light = self.light.lerp(WHITE, flash * 0.8);
        let accent = self.accent.lerp(WHITE, flash * 0.4);
        let outline = outline.lerp(WHITE, flash * 0.5);
        Self {
            body,
            dark,
            light,
            accent,
            outline,
        }
    }
}

fn palette(kind: EnemyKind) -> Palette {
    let (body, dark, light, accent) = match kind {
        EnemyKind::Slime => (0x7BE495, 0x2F9E6B, 0xC8FFD9, 0xFF9EC4),
        EnemyKind::Bat => (0x9B7CF8, 0x49358F, 0xC3B5FF, 0xFFD166),
        EnemyKind::Beetle => (0xF2A65A, 0xA85F38, 0xFFD79A, 0xFFE27A),
        EnemyKind::Wisp => (0xB69CFF, 0x7B62D8, 0xFFF4C7, 0xFF9EC4),
        EnemyKind::Skeleton => (0xF4EAD8, 0xB9ACC6, 0xFFFDF4, 0xFF8FA8),
        EnemyKind::Goblin => (0x7FCB6E, 0x4C8A4A, 0xB9F0A0, 0xFFE27A),
        EnemyKind::Wraith => (0x6E5BC9, 0x3F3380, 0xA99BFF, 0x8FE3D1),
        EnemyKind::Myconid => (0xE87586, 0x9A4057, 0xFFE9D6, 0xFFD166),
        EnemyKind::Imp => (0xE85D75, 0x9C3550, 0xFF9EB0, 0xFFD166),
        EnemyKind::Golem => (0x9F98B5, 0x625A7A, 0xCBC4E0, 0xFFD166),
    };
    Palette {
        body: Rgb::hex(body),
        dark: Rgb::hex(dark),
        light: Rgb::hex(light),
        accent: Rgb::hex(accent),
        outline: Rgb::hex(0x24163F),
    }
}

pub(crate) fn draw_enemy<S: SpriteSurface>(
    surface: &mut S,
    kind: EnemyKind,
    rank: EnemyRank,
    time: f64,
    phase: f64,
    flash: f64,
) {
    let colors = palette(kind).shaded(rank, flash);
    if rank != EnemyRank::Normal {
        surface.blend_ellipse(0.0, 1.0, 14.0, 12.0, colors.outline, 0.10);
    }
    match kind {
        EnemyKind::Slime => draw_slime(surface, colors, time, phase),
        EnemyKind::Bat => draw_bat(surface, colors, time, phase),
        EnemyKind::Beetle => draw_beetle(surface, colors, time, phase),
        EnemyKind::Wisp => draw_wisp(surface, colors, time, phase),
        EnemyKind::Skeleton => draw_skeleton(surface, colors, time, phase),
        EnemyKind::Goblin => draw_goblin(surface, colors, time, phase),
        EnemyKind::Wraith => draw_wraith(surface, colors, time, phase),
        EnemyKind::Myconid => draw_myconid(surface, colors, time, phase),
        EnemyKind::Imp => draw_imp(surface, colors, time, phase),
        EnemyKind::Golem => draw_golem(surface, colors, time, phase),
    }
    if rank == EnemyRank::Boss {
        draw_crown(surface, -10.5, colors.outline, GOLD, GOLD_LIGHT);
    } else if rank == EnemyRank::Elite {
        draw_crown(surface, -9.5, colors.outline, GOLD, GOLD_LIGHT);
    }
}

fn eye<S: SpriteSurface>(surface: &mut S, x: f64, y: f64, size: f64, color: Rgb, glint: bool) {
    surface.fill_ellipse(x, y, size * 0.8, size, EYE_DARK);
    if glint {
        surface.point(x - size * 0.28, y - size * 0.35, size * 0.52, WHITE);
    } else {
        surface.fill_ellipse(x, y, size * 0.55, size * 0.65, color);
        surface.point(x - size * 0.2, y - size * 0.3, size * 0.35, WHITE);
    }
}

fn blob_body<S: SpriteSurface>(
    surface: &mut S,
    colors: Palette,
    cx: f64,
    cy: f64,
    rx: f64,
    ry: f64,
) {
    surface.fill_ellipse(cx, cy, rx + 1.1, ry + 1.2, colors.outline);
    surface.fill_ellipse(cx, cy + 0.3, rx, ry, colors.dark);
    surface.fill_ellipse(
        cx,
        cy - 0.6,
        (rx - 1.0).max(1.0),
        (ry - 1.0).max(1.0),
        colors.body,
    );
    surface.blend_ellipse(
        cx - rx * 0.35,
        cy - ry * 0.45,
        rx * 0.36,
        ry * 0.3,
        colors.light,
        0.72,
    );
}

fn draw_crown<S: SpriteSurface>(surface: &mut S, y: f64, outline: Rgb, gold: Rgb, light: Rgb) {
    surface.fill_rect(-5.0, y, 10.0, 1.8, outline);
    surface.fill_rect(-4.0, y - 1.4, 2.2, 2.0, gold);
    surface.fill_rect(-1.1, y - 2.4, 2.2, 3.0, light);
    surface.fill_rect(1.8, y - 1.4, 2.2, 2.0, gold);
}

fn draw_slime<S: SpriteSurface>(surface: &mut S, c: Palette, time: f64, phase: f64) {
    let wobble = ((time * 8.0 + phase).sin() * 1.0).round();
    let rx = 8.0 + wobble;
    let ry = 5.2;
    surface.blend_ellipse(wobble * 0.4, 8.2, rx + 2.0, 1.5, SHADOW, 0.35);
    blob_body(surface, c, 0.0, 0.0, rx, ry);
    eye(surface, -3.2, -1.0, 1.4, c.accent, false);
    eye(surface, 3.2, -1.0, 1.4, c.accent, false);
    surface.blend_ellipse(-5.4, 1.4, 1.8, 0.9, BLUSH, 0.75);
    surface.blend_ellipse(5.4, 1.4, 1.8, 0.9, BLUSH, 0.75);
    surface.fill_rect(-1.0, 2.0, 2.0, 1.0, MOUTH);
    // Bouncing slime droplet crown.
    let drip = (time * 4.0 + phase).sin().abs() * 1.2;
    surface.fill_ellipse(-rx * 0.45, -ry - drip, 1.1, 1.4, c.light);
}

fn draw_bat<S: SpriteSurface>(surface: &mut S, c: Palette, time: f64, phase: f64) {
    let flap = ((time * 16.0 + phase).sin() * 2.0).round();
    surface.blend_ellipse(0.0, 8.0, 8.0, 1.5, SHADOW, 0.32);
    // Wings.
    for side in [-1.0_f64, 1.0] {
        let wing_y = side * flap;
        let wing_x = side * 7.1;
        surface.fill_ellipse(wing_x, wing_y, 5.4, 2.4, c.outline);
        surface.fill_ellipse(wing_x, wing_y, 4.4, 1.5, c.dark);
        surface.blend_ellipse(wing_x - side * 1.6, wing_y - 0.5, 1.8, 0.7, c.body, 0.8);
    }
    // Ears.
    for side in [-1.0_f64, 1.0] {
        surface.fill_ellipse(side * 2.4, -5.4, 1.5, 2.4, c.outline);
        surface.fill_ellipse(side * 2.4, -5.2, 0.9, 1.6, c.body);
    }
    // Body.
    surface.fill_ellipse(0.0, 0.0, 4.4, 3.8, c.outline);
    surface.fill_ellipse(0.0, 0.0, 3.4, 2.8, c.body);
    surface.blend_ellipse(-1.0, -1.0, 1.8, 1.0, c.light, 0.65);
    eye(surface, -1.7, -0.8, 1.15, c.accent, false);
    eye(surface, 1.7, -0.8, 1.15, c.accent, false);
    surface.fill_rect(-1.2, 1.0, 0.8, 1.1, WHITE);
    surface.fill_rect(0.4, 1.0, 0.8, 1.1, WHITE);
}

fn draw_wisp<S: SpriteSurface>(surface: &mut S, c: Palette, time: f64, phase: f64) {
    let pulse = (time * 4.0 + phase).sin() * 0.5 + 0.5;
    surface.blend_ellipse(
        0.0,
        0.0,
        13.0 + 2.0 * pulse,
        6.5 + pulse,
        c.body,
        0.09 + 0.05 * pulse,
    );
    surface.blend_ellipse(0.0, 0.0, 7.5, 4.0, c.accent, 0.12);
    blob_body(surface, c, 0.0, 0.0, 4.2, 3.4);
    surface.fill_ellipse(0.0, -0.8, 2.2, 1.4, c.light);
    eye(surface, -1.8, 0.2, 1.0, c.accent, false);
    eye(surface, 1.8, 0.2, 1.0, c.accent, false);
    surface.blend_ellipse(-2.8, 1.2, 1.0, 0.55, BLUSH, 0.75);
    surface.blend_ellipse(2.8, 1.2, 1.0, 0.55, BLUSH, 0.75);
    for orbit in [0.0_f64, std::f64::consts::PI] {
        let angle = time * 3.0 + phase + orbit;
        let ox = (angle.cos() * 10.0).round();
        let oy = (angle.sin() * 5.2).round();
        surface.blend_ellipse(ox, oy, 2.6, 1.1, c.accent, 0.35);
        surface.point(ox, oy, 1.3, WHITE);
    }
}

fn draw_beetle<S: SpriteSurface>(surface: &mut S, c: Palette, time: f64, phase: f64) {
    let bob = (time * 6.0 + phase).sin() * 0.5;
    surface.blend_ellipse(0.0, 8.4, 8.2, 1.4, SHADOW, 0.34);
    // Legs.
    for side in [-1.0_f64, 1.0] {
        for (index, y) in [-2.6_f64, 0.4, 3.4].into_iter().enumerate() {
            let wiggle = (time * 12.0 + phase + index as f64 * 1.3).sin() * 0.8;
            let x = if side < 0.0 { -9.6 } else { 6.6 };
            surface.fill_rect(x, y + wiggle + bob, 3.2, 1.3, c.outline);
            surface.fill_rect(x + 0.4, y + wiggle + bob + 0.35, 2.4, 0.6, c.dark);
        }
    }
    // Shell.
    surface.fill_ellipse(0.0, 1.2 + bob, 7.2, 6.4, c.outline);
    surface.fill_ellipse(0.0, 1.2 + bob, 6.2, 5.4, c.dark);
    surface.fill_ellipse(0.0, 0.2 + bob, 5.7, 4.8, c.body);
    surface.blend_ellipse(-2.3, -1.6 + bob, 3.2, 1.6, c.light, 0.65);
    surface.fill_rect(-0.5, -4.2 + bob, 1.0, 9.8, c.outline);
    for (x, y, r) in [(-3.0, 2.6, 1.1), (3.0, 2.6, 1.1), (0.0, -2.0, 0.9)] {
        surface.blend_ellipse(x, y + bob, r, r, c.dark, 0.7);
    }
    // Head, eyes and mandibles.
    surface.fill_ellipse(0.0, -6.0 + bob, 4.2, 3.1, c.outline);
    surface.fill_ellipse(0.0, -6.0 + bob, 3.3, 2.3, c.dark);
    eye(surface, -1.9, -6.0 + bob, 0.95, c.accent, false);
    eye(surface, 1.9, -6.0 + bob, 0.95, c.accent, false);
    for side in [-1.0_f64, 1.0] {
        surface.fill_ellipse(side * 2.2, -9.0 + bob, 1.3, 2.2, c.outline);
        surface.fill_ellipse(side * 2.2, -9.0 + bob, 0.7, 1.5, c.body);
    }
}

fn draw_skeleton<S: SpriteSurface>(surface: &mut S, c: Palette, time: f64, phase: f64) {
    let bob = (time * 4.0 + phase).sin() * 0.7;
    surface.blend_ellipse(0.0, 8.8, 7.2, 1.4, SHADOW, 0.32);
    // Arms and rusty blade.
    surface.fill_rect(-9.0, 1.2 + bob, 3.2, 1.2, c.outline);
    surface.fill_rect(-8.6, 1.4 + bob, 2.4, 0.7, c.body);
    surface.fill_rect(6.0, 1.2 + bob, 3.4, 1.2, c.outline);
    surface.fill_rect(6.4, 1.4 + bob, 2.4, 0.7, c.body);
    let sway = (time * 7.0 + phase).sin() * 0.7;
    surface.fill_rect(9.0, -3.5 + sway + bob, 1.3, 6.0, c.outline);
    surface.fill_rect(9.2, -3.2 + sway + bob, 0.8, 4.8, c.accent);
    // Spine and ribs.
    surface.fill_rect(-0.7, -1.0 + bob, 1.4, 8.0, c.outline);
    for row in 0..3 {
        let y = 0.6 + row as f64 * 1.9 + bob;
        for side in [-1.0_f64, 1.0] {
            let rx = 3.2 - row as f64 * 0.35;
            surface.fill_ellipse(side * (rx - 0.4), y, rx + 0.5, 0.95, c.outline);
            surface.fill_ellipse(side * (rx - 0.4), y, rx, 0.5, c.body);
        }
    }
    // Skull.
    surface.fill_ellipse(0.0, -5.0 + bob, 5.7, 5.2, c.outline);
    surface.fill_ellipse(0.0, -5.0 + bob, 4.8, 4.3, c.body);
    surface.blend_ellipse(-2.0, -6.6 + bob, 2.2, 1.2, c.light, 0.7);
    eye(surface, -2.2, -4.7 + bob, 1.35, c.accent, false);
    eye(surface, 2.2, -4.7 + bob, 1.35, c.accent, false);
    surface.fill_rect(-0.6, -3.2 + bob, 1.2, 1.2, c.outline);
    // Jaw and teeth.
    surface.fill_ellipse(0.0, -0.7 + bob, 3.0, 1.6, c.outline);
    surface.fill_ellipse(0.0, -0.9 + bob, 2.4, 1.1, c.body);
    for x in [-1.6, -0.5, 0.5, 1.6] {
        surface.fill_rect(x - 0.22, -1.5 + bob, 0.44, 1.0, c.outline);
    }
}

fn draw_golem<S: SpriteSurface>(surface: &mut S, c: Palette, time: f64, phase: f64) {
    let bob = (time * 3.0 + phase).sin() * 0.45;
    surface.blend_ellipse(0.0, 10.2, 11.0, 2.1, SHADOW, 0.38);
    // Legs.
    for side in [-1.0_f64, 1.0] {
        surface.fill_rect(side * 4.2 - 2.6, 5.0 + bob, 5.2, 5.4, c.outline);
        surface.fill_rect(side * 4.2 - 2.0, 5.3 + bob, 4.0, 4.7, c.dark);
        surface.blend_rect(side * 4.2 - 1.5, 6.0 + bob, 2.8, 1.4, c.body, 0.65);
    }
    // Shoulders and arms.
    for side in [-1.0_f64, 1.0] {
        let punch = (time * 2.4 + phase + if side > 0.0 { 1.4 } else { 0.0 }).sin() * 0.7;
        surface.fill_ellipse(side * 9.2, -0.4 + bob + punch, 4.0, 4.2, c.outline);
        surface.fill_ellipse(side * 9.2, -0.4 + bob + punch, 3.1, 3.3, c.body);
        surface.fill_ellipse(side * 9.8, 4.2 + bob - punch, 3.0, 2.7, c.outline);
        surface.fill_ellipse(side * 9.8, 4.2 + bob - punch, 2.2, 2.0, c.dark);
        surface.blend_ellipse(
            side * 9.8 - side * 0.6,
            3.7 + bob - punch,
            1.4,
            0.9,
            c.body,
            0.7,
        );
    }
    // Torso boulder.
    surface.fill_ellipse(0.0, 1.4 + bob, 8.4, 7.2, c.outline);
    surface.fill_ellipse(0.0, 1.4 + bob, 7.3, 6.1, c.dark);
    surface.fill_ellipse(0.0, 0.4 + bob, 6.8, 5.4, c.body);
    surface.blend_ellipse(-2.6, -1.8 + bob, 3.4, 1.8, c.light, 0.6);
    surface.blend_ellipse(-3.6, 3.6 + bob, 2.4, 1.5, Rgb::hex(0x6FA67A), 0.55);
    surface.fill_rect(-2.4, -0.4 + bob, 1.0, 3.6, c.accent);
    surface.fill_rect(-2.4, 1.6 + bob, 2.4, 1.0, c.accent);
    surface.fill_rect(3.0, 2.0 + bob, 0.9, 2.4, c.accent);
    // Head.
    surface.fill_ellipse(0.0, -6.2 + bob, 4.6, 3.8, c.outline);
    surface.fill_ellipse(0.0, -6.2 + bob, 3.7, 2.9, c.body);
    surface.blend_ellipse(-1.3, -7.5 + bob, 1.8, 0.9, c.light, 0.6);
    for side in [-1.0_f64, 1.0] {
        surface.fill_rect(side * 1.7 - 0.8, -6.5 + bob, 1.7, 1.2, EYE_DARK);
        surface.fill_rect(side * 1.7 - 0.4, -6.4 + bob, 0.8, 0.8, c.accent);
    }
    surface.fill_rect(-1.2, -4.6 + bob, 2.4, 0.6, EYE_DARK);
}

fn draw_goblin<S: SpriteSurface>(surface: &mut S, c: Palette, time: f64, phase: f64) {
    let hop = ((time * 9.0 + phase).sin() * 1.0).round();
    surface.blend_ellipse(0.0, 9.0, 6.5, 1.4, SHADOW, 0.33);
    // Feet.
    surface.fill_rect(-4.2, 6.2 + hop, 3.4, 2.8, c.outline);
    surface.fill_rect(0.8, 6.2 + hop, 3.4, 2.8, c.outline);
    // Raised dagger.
    let slash = (time * 7.0 + phase).sin() * 0.8;
    surface.fill_rect(8.2, 1.6 + hop + slash, 1.1, 4.0, Rgb::hex(0x4A3B5C));
    surface.fill_rect(8.4, -2.0 + hop + slash, 0.7, 4.0, c.light);
    // Tunic and arms.
    surface.fill_ellipse(0.0, 3.6 + hop, 5.2, 4.4, c.outline);
    surface.fill_ellipse(0.0, 3.6 + hop, 4.3, 3.6, Rgb::hex(0x8B5E3C));
    surface.fill_rect(-4.0, 4.2 + hop, 8.0, 1.1, EYE_DARK);
    surface.fill_rect(-0.9, 4.0 + hop, 1.8, 1.5, GOLD);
    for side in [-1.0_f64, 1.0] {
        surface.fill_ellipse(side * 6.2, 2.6 + hop, 2.0, 2.8, c.outline);
        surface.fill_ellipse(side * 6.2, 2.6 + hop, 1.3, 2.1, c.body);
        surface.fill_ellipse(side * 6.6, 5.4 + hop, 1.4, 1.4, c.outline);
        surface.fill_ellipse(side * 6.6, 5.4 + hop, 0.9, 0.9, c.light);
    }
    // Head and long ears.
    for side in [-1.0_f64, 1.0] {
        surface.fill_ellipse(side * 8.2, -3.4 + hop, 3.8, 2.0, c.outline);
        surface.fill_ellipse(side * 8.2, -3.4 + hop, 3.0, 1.2, c.body);
        surface.blend_ellipse(side * 8.6, -3.4 + hop, 1.6, 0.5, c.accent, 0.6);
    }
    surface.fill_ellipse(0.0, -3.6 + hop, 5.6, 4.8, c.outline);
    surface.fill_ellipse(0.0, -3.6 + hop, 4.7, 4.0, c.body);
    surface.blend_ellipse(-1.8, -6.0 + hop, 2.4, 1.2, c.light, 0.65);
    eye(surface, -2.1, -3.8 + hop, 1.15, c.accent, false);
    eye(surface, 2.1, -3.8 + hop, 1.15, c.accent, false);
    surface.fill_ellipse(0.0, -2.2 + hop, 0.9, 0.7, c.light);
    surface.fill_rect(-2.4, -1.2 + hop, 4.8, 0.9, MOUTH);
    for x in [-1.7, -0.4, 0.9] {
        surface.fill_rect(x, -1.2 + hop, 0.6, 0.5, WHITE);
    }
}

fn draw_wraith<S: SpriteSurface>(surface: &mut S, c: Palette, time: f64, phase: f64) {
    let float = (time * 3.2 + phase).sin() * 1.0;
    surface.blend_ellipse(0.0, 9.5, 7.5, 1.4, SHADOW, 0.24);
    surface.blend_ellipse(0.0, float, 12.0, 10.0, c.body, 0.10);
    // Tattered cloak tail.
    for index in 0..4 {
        let y = 2.0 + index as f64 * 2.0 + float;
        let sway = (time * 4.5 + phase + index as f64 * 0.9).sin() * 1.4;
        let rx = 6.0 - index as f64 * 1.1;
        surface.fill_ellipse(sway, y, rx + 0.9, 2.3, c.outline);
        surface.fill_ellipse(
            sway,
            y - 0.3,
            rx,
            1.6,
            if index % 2 == 0 { c.dark } else { c.body },
        );
    }
    // Hooded cowl and void face.
    surface.fill_ellipse(0.0, -4.0 + float, 6.6, 5.8, c.outline);
    surface.fill_ellipse(0.0, -4.0 + float, 5.6, 4.8, c.dark);
    surface.fill_ellipse(0.0, -3.4 + float, 3.8, 3.5, Rgb::hex(0x120E26));
    eye(surface, -1.8, -3.6 + float, 1.25, c.accent, false);
    eye(surface, 1.8, -3.6 + float, 1.25, c.accent, false);
    // Spectral hands.
    for side in [-1.0_f64, 1.0] {
        let wave = (time * 4.0 + phase + side).sin() * 0.8;
        surface.blend_ellipse(side * 7.2, 1.4 + float + wave, 1.8, 1.4, c.accent, 0.75);
        surface.point(side * 7.2, 1.0 + float + wave, 1.1, WHITE);
    }
}

fn draw_myconid<S: SpriteSurface>(surface: &mut S, c: Palette, time: f64, phase: f64) {
    let bob = (time * 2.8 + phase).sin() * 0.6;
    surface.blend_ellipse(0.0, 9.2, 6.8, 1.4, SHADOW, 0.34);
    // Stem body and feet.
    surface.fill_ellipse(0.0, 4.2 + bob, 4.6, 5.4, c.outline);
    surface.fill_ellipse(0.0, 4.2 + bob, 3.7, 4.6, c.light);
    surface.blend_ellipse(1.4, 4.8 + bob, 2.2, 3.6, Rgb::hex(0xD8BFA8), 0.55);
    for side in [-1.0_f64, 1.0] {
        surface.fill_ellipse(side * 5.2, 3.6 + bob, 1.8, 2.2, c.outline);
        surface.fill_ellipse(side * 5.2, 3.6 + bob, 1.1, 1.5, c.light);
    }
    surface.fill_ellipse(-1.8, 3.2 + bob, 1.3, 1.5, EYE_DARK);
    surface.fill_ellipse(1.8, 3.2 + bob, 1.3, 1.5, EYE_DARK);
    surface.point(-2.1, 2.8 + bob, 0.7, WHITE);
    surface.point(1.5, 2.8 + bob, 0.7, WHITE);
    surface.blend_ellipse(-3.0, 4.8 + bob, 1.1, 0.6, BLUSH, 0.6);
    surface.blend_ellipse(3.0, 4.8 + bob, 1.1, 0.6, BLUSH, 0.6);
    surface.fill_rect(-0.8, 4.6 + bob, 1.6, 0.8, MOUTH);
    // Cap.
    surface.fill_ellipse(0.0, -4.2 + bob, 8.8, 5.8, c.outline);
    surface.fill_ellipse(0.0, -4.2 + bob, 7.8, 4.8, c.body);
    surface.blend_ellipse(0.0, -1.4 + bob, 8.2, 2.2, c.dark, 0.55);
    surface.blend_ellipse(-2.8, -6.2 + bob, 3.2, 1.5, c.light, 0.35);
    for (x, y, rx, ry) in [
        (-3.6, -4.8, 1.6, 1.2),
        (2.2, -6.0, 1.3, 1.0),
        (3.4, -2.8, 1.2, 0.9),
    ] {
        surface.fill_ellipse(x, y + bob, rx, ry, c.light);
    }
    // Drifting spores.
    let pulse = (time * 3.0 + phase).sin() * 0.5 + 0.5;
    for index in 0..3 {
        let angle = time * 1.7 + phase + index as f64 * 2.1;
        let x = angle.cos() * 10.0;
        let y = -8.0 + angle.sin() * 3.0 + bob;
        surface.blend_ellipse(x, y, 1.2, 1.2, c.accent, 0.25 + pulse * 0.35);
        surface.point(x, y, 0.9, c.accent);
    }
}

fn draw_imp<S: SpriteSurface>(surface: &mut S, c: Palette, time: f64, phase: f64) {
    let bob = (time * 5.0 + phase).sin() * 0.8;
    let flap = ((time * 15.0 + phase).sin() * 1.6).round();
    surface.blend_ellipse(0.0, 8.4, 6.8, 1.4, SHADOW, 0.32);
    // Curled tail.
    let tail_wave = (time * 4.0 + phase).sin() * 1.2;
    surface.fill_ellipse(4.8, 5.2 + bob, 2.4, 1.0, c.outline);
    surface.fill_rect(5.8, 2.4 + tail_wave + bob, 1.2, 3.2, c.outline);
    surface.fill_ellipse(6.8, 1.8 + tail_wave + bob, 1.8, 1.4, c.dark);
    surface.point(6.8, 1.6 + tail_wave + bob, 0.9, GOLD);
    // Wings.
    for side in [-1.0_f64, 1.0] {
        let wy = side * flap * 0.7;
        surface.fill_ellipse(side * 7.2, -1.4 + wy + bob, 3.8, 2.0, c.outline);
        surface.fill_ellipse(side * 7.2, -1.4 + wy + bob, 2.9, 1.2, c.dark);
    }
    // Body and arms.
    blob_body(surface, c, 0.0, 3.6 + bob, 4.3, 3.8);
    surface.blend_ellipse(0.0, 4.4 + bob, 2.0, 2.2, c.light, 0.45);
    for side in [-1.0_f64, 1.0] {
        surface.fill_ellipse(side * 5.2, 2.8 + bob, 1.7, 2.2, c.outline);
        surface.fill_ellipse(side * 5.2, 2.8 + bob, 1.1, 1.5, c.body);
    }
    // Head, horns and ears.
    for side in [-1.0_f64, 1.0] {
        surface.fill_ellipse(side * 3.2, -6.8 + bob, 1.4, 2.2, c.outline);
        surface.fill_ellipse(side * 3.2, -6.6 + bob, 0.8, 1.6, GOLD);
        surface.fill_ellipse(side * 5.8, -4.6 + bob, 2.0, 1.3, c.outline);
        surface.fill_ellipse(side * 5.8, -4.6 + bob, 1.3, 0.8, c.body);
    }
    surface.fill_ellipse(0.0, -4.0 + bob, 5.0, 4.2, c.outline);
    surface.fill_ellipse(0.0, -4.0 + bob, 4.1, 3.4, c.body);
    surface.blend_ellipse(-1.6, -6.0 + bob, 2.0, 1.0, c.light, 0.6);
    eye(surface, -1.9, -4.2 + bob, 1.15, c.accent, false);
    eye(surface, 1.9, -4.2 + bob, 1.15, c.accent, false);
    surface.fill_rect(-1.8, -1.9 + bob, 3.6, 0.8, MOUTH);
    surface.fill_rect(-1.2, -1.9 + bob, 0.6, 0.9, WHITE);
    surface.fill_rect(0.6, -1.9 + bob, 0.6, 0.9, WHITE);
}

fn fade(color: Rgb, flash: f64) -> Rgb {
    color.lerp(WHITE, flash)
}

pub(crate) fn draw_hero<S: SpriteSurface>(surface: &mut S, look: HeroLook, time: f64, flash: f64) {
    let outline = fade(OUTLINE, flash);
    let skin = fade(super::hero_art::SKIN, flash);
    let skin_shade = fade(super::hero_art::SKIN_SHADE, flash);
    let body = fade(look.body, flash);
    let body_light = fade(look.body_light, flash);
    let body_dark = fade(look.body_dark, flash);
    let tunic = fade(look.tunic, flash);
    let tunic_light = fade(look.tunic_light, flash);
    let tunic_dark = fade(look.tunic_dark, flash);
    let hair = fade(look.hair, flash);
    let accent = fade(look.accent, flash);
    let gold = fade(GOLD, flash);
    let gold_light = fade(GOLD_LIGHT, flash);
    let boot = fade(super::hero_art::BOOT, flash);
    surface.blend_ellipse(0.0, 12.2, 8.0, 2.0, SHADOW, 0.42);
    // Scarf tail.
    for step in 0..4 {
        let wave = (time * 3.0 + step as f64 * 0.85).sin() * 1.4;
        let x = -8.8 - step as f64 * 2.4;
        let y = 0.8 + wave + step as f64 * 0.35;
        let shade = if step == 3 {
            accent.shade(0.62)
        } else if step == 1 {
            accent.shade(0.82)
        } else {
            accent
        };
        surface.fill_ellipse(x, y, 2.6, 1.25, outline);
        surface.fill_ellipse(x, y, 2.0, 0.8, shade);
    }
    // Cloak silhouette.
    surface.fill_ellipse(0.0, 4.2, 9.4, 8.2, outline);
    surface.fill_ellipse(0.0, 4.0, 8.4, 7.1, body);
    surface.blend_ellipse(2.4, 5.0, 5.4, 5.8, body_dark, 0.55);
    // Boots.
    for side in [-1.0_f64, 1.0] {
        surface.fill_rect(side * 4.6 - 2.3, 8.2, 4.6, 4.0, outline);
        surface.fill_rect(side * 4.6 - 1.8, 8.4, 3.6, 3.2, boot);
        surface.blend_rect(side * 4.6 - 1.4, 8.8, 2.4, 1.0, body_light, 0.45);
    }
    // Tunic, arms, belt.
    surface.fill_ellipse(0.0, 4.4, 6.9, 5.8, outline);
    surface.fill_ellipse(0.0, 4.4, 5.9, 4.9, tunic);
    surface.blend_ellipse(-1.8, 2.6, 3.4, 3.0, tunic_light, 0.55);
    surface.blend_ellipse(2.2, 6.2, 3.4, 2.8, tunic_dark, 0.55);
    for side in [-1.0_f64, 1.0] {
        surface.fill_ellipse(side * 7.6, 3.6, 2.2, 3.4, outline);
        surface.fill_ellipse(side * 7.6, 3.6, 1.5, 2.7, body);
        surface.fill_ellipse(side * 7.8, 6.2, 1.6, 1.6, outline);
        surface.fill_ellipse(side * 7.8, 6.2, 1.1, 1.1, skin);
    }
    surface.fill_rect(-6.0, 5.0, 12.0, 1.9, outline);
    surface.fill_rect(-5.3, 5.2, 10.6, 1.2, gold);
    surface.fill_rect(-1.2, 4.7, 2.4, 2.2, outline);
    surface.fill_rect(-0.7, 4.9, 1.4, 1.7, gold_light);
    // Scarf band and brooch.
    surface.fill_ellipse(0.0, 0.0, 6.2, 1.9, outline);
    surface.fill_ellipse(0.0, -0.1, 5.4, 1.35, accent);
    surface.fill_ellipse(0.0, 0.0, 1.2, 1.2, gold);
    surface.point(0.0, -0.1, 0.6, gold_light);
    // Hood ears / points.
    for side in [-1.0_f64, 1.0] {
        surface.fill_ellipse(side * 5.8, -9.8, 2.9, 3.8, outline);
        surface.fill_ellipse(side * 5.8, -9.6, 1.9, 2.8, body);
        surface.blend_ellipse(side * 5.4, -9.6, 0.9, 1.4, body_light, 0.7);
    }
    // Hood and face.
    surface.fill_ellipse(0.0, -5.2, 8.8, 7.8, outline);
    surface.fill_ellipse(0.0, -5.2, 7.7, 6.7, body);
    surface.blend_ellipse(-2.8, -8.2, 4.0, 2.2, body_light, 0.72);
    surface.fill_ellipse(0.0, -4.2, 6.5, 5.0, hair);
    surface.fill_ellipse(0.0, -3.2, 5.4, 4.3, outline);
    surface.fill_ellipse(0.0, -3.2, 4.6, 3.6, skin);
    // Side hair locks.
    for side in [-1.0_f64, 1.0] {
        surface.fill_ellipse(side * 4.4, -3.0, 1.6, 2.8, hair);
        surface.blend_ellipse(side * 4.0, -1.8, 1.2, 1.5, skin_shade, 0.4);
    }
    // Bangs.
    surface.fill_ellipse(-2.0, -5.7, 2.8, 1.5, hair);
    surface.fill_ellipse(2.0, -5.7, 2.8, 1.5, hair);
    surface.fill_ellipse(0.0, -6.0, 2.2, 1.2, hair);
    // Eyes, blush, mouth.
    let blink = (time % 4.2) > 4.04;
    if blink {
        for side in [-1.0_f64, 1.0] {
            surface.fill_rect(side * 2.5 - 1.4, -3.1, 2.8, 0.7, EYE_DARK);
        }
    } else {
        eye(surface, -2.5, -3.2, 1.55, accent, true);
        eye(surface, 2.5, -3.2, 1.55, accent, true);
    }
    surface.blend_ellipse(-4.0, -1.2, 1.4, 0.8, BLUSH, 0.78);
    surface.blend_ellipse(4.0, -1.2, 1.4, 0.8, BLUSH, 0.78);
    surface.fill_ellipse(0.0, -0.8, 0.9, 0.55, MOUTH);
    // Gold hood trim accent.
    surface.fill_ellipse(0.0, -11.6, 1.0, 1.0, gold);
}
