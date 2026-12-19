//! Truecolor shape-based enemy and hunter art shared by the Delve and Codex.
//!
//! Art is authored in a canonical ~30×32 pixel grid centered on (0, 0) and
//! rendered through a small surface trait so the same drawings appear in
//! native-resolution battle scenes and compact Bestiary portraits.

use crate::game::enemies::EnemyKind;

use super::hero_art::{HeroLook, OUTLINE, WHITE};
use super::pixel::Rgb;

const SHADOW: Rgb = Rgb::hex(0x080512);
const EYE_DARK: Rgb = Rgb::hex(0x150F24);
const MOUTH: Rgb = Rgb::hex(0x3A1324);
const BONE: Rgb = Rgb::hex(0xF4F0E0);
const STEEL: Rgb = Rgb::hex(0xD7DCEF);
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
            EnemyRank::Elite => 0.12,
            EnemyRank::Boss => 0.22,
        };
        let outline = match rank {
            EnemyRank::Normal => self.outline,
            EnemyRank::Elite => Rgb::hex(0x9C6A12),
            EnemyRank::Boss => Rgb::hex(0xFFD166),
        };
        Self {
            body: self.body.lerp(GOLD, tint).lerp(WHITE, flash),
            dark: self.dark.lerp(GOLD, tint * 0.6).lerp(WHITE, flash),
            light: self.light.lerp(WHITE, flash * 0.8),
            accent: self.accent.lerp(WHITE, flash * 0.4),
            outline: outline.lerp(WHITE, flash * 0.5),
        }
    }
}

fn palette(kind: EnemyKind) -> Palette {
    let (body, dark, light, accent, outline) = match kind {
        EnemyKind::Slime => (0x4FCC6A, 0x1B5E3F, 0xBDFF7B, 0xFFE05A, 0x11231B),
        EnemyKind::Bat => (0x6F4BD8, 0x281856, 0xA68BFF, 0xFF4D6D, 0x100A22),
        EnemyKind::Beetle => (0xD07A30, 0x66301C, 0xFFB85A, 0xFFD84A, 0x1A0E14),
        EnemyKind::Wisp => (0x7455E8, 0x2A1A68, 0xE9E1FF, 0x66FFE0, 0x0D081E),
        EnemyKind::Skeleton => (0xE6DDC4, 0x81738F, 0xFFF7E4, 0xFF4D6D, 0x160F22),
        EnemyKind::Goblin => (0x65A846, 0x2C5526, 0xB7E57A, 0xFFD24A, 0x0F1A12),
        EnemyKind::Wraith => (0x473BA4, 0x1E174F, 0x8C7EF2, 0x66FFE8, 0x0A0718),
        EnemyKind::Myconid => (0xBE3558, 0x631A36, 0xFFD0A6, 0xC9FF5A, 0x190A14),
        EnemyKind::Imp => (0xD93A4C, 0x74192F, 0xFF8068, 0xFFD24A, 0x17090F),
        EnemyKind::Golem => (0x777096, 0x383251, 0xB9B0D8, 0xFFA93D, 0x13101E),
    };
    Palette {
        body: Rgb::hex(body),
        dark: Rgb::hex(dark),
        light: Rgb::hex(light),
        accent: Rgb::hex(accent),
        outline: Rgb::hex(outline),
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
        surface.blend_ellipse(0.0, 1.0, 15.0, 13.0, colors.outline, 0.12);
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
        draw_crown(surface, -12.5, colors.outline, GOLD, GOLD_LIGHT);
    } else if rank == EnemyRank::Elite {
        draw_crown(surface, -11.0, colors.outline, GOLD, GOLD_LIGHT);
    }
}

/// Rasterize a canonical-coordinate triangle into horizontal spans.
pub(crate) fn fill_tri<S: SpriteSurface>(
    surface: &mut S,
    a: (f64, f64),
    b: (f64, f64),
    c: (f64, f64),
    color: Rgb,
) {
    let min_y = a.1.min(b.1).min(c.1).floor() as i32;
    let max_y = a.1.max(b.1).max(c.1).ceil() as i32;
    for yi in min_y..=max_y {
        let y = yi as f64 + 0.5;
        let mut xs = [0.0_f64; 2];
        let mut found = 0usize;
        for (p, q) in [(a, b), (b, c), (c, a)] {
            if (p.1 <= y && q.1 > y) || (q.1 <= y && p.1 > y) {
                let t = (y - p.1) / (q.1 - p.1);
                xs[found] = p.0 + (q.0 - p.0) * t;
                found += 1;
                if found == 2 {
                    break;
                }
            }
        }
        if found == 2 {
            let left = xs[0].min(xs[1]).floor();
            let right = xs[0].max(xs[1]).ceil();
            surface.fill_rect(left, yi as f64, (right - left).max(1.0), 1.0, color);
        }
    }
}

fn fill_quad<S: SpriteSurface>(
    surface: &mut S,
    a: (f64, f64),
    b: (f64, f64),
    c: (f64, f64),
    d: (f64, f64),
    color: Rgb,
) {
    fill_tri(surface, a, b, c, color);
    fill_tri(surface, a, c, d, color);
}

fn outline_tri<S: SpriteSurface>(
    surface: &mut S,
    a: (f64, f64),
    b: (f64, f64),
    c: (f64, f64),
    outline: Rgb,
    fill: Rgb,
) {
    let cx = (a.0 + b.0 + c.0) / 3.0;
    let cy = (a.1 + b.1 + c.1) / 3.0;
    let grow = |p: (f64, f64)| -> (f64, f64) {
        let dx = p.0 - cx;
        let dy = p.1 - cy;
        let len = (dx * dx + dy * dy).sqrt().max(0.001);
        (p.0 + dx / len * 1.1, p.1 + dy / len * 1.1)
    };
    fill_tri(surface, grow(a), grow(b), grow(c), outline);
    fill_tri(surface, a, b, c, fill);
}

fn glow_slit<S: SpriteSurface>(
    surface: &mut S,
    x: f64,
    y: f64,
    length: f64,
    tilt: f64,
    color: Rgb,
) {
    let steps = 4;
    for step in 0..=steps {
        let t = step as f64 / steps as f64 - 0.5;
        let px = x + t * length;
        let py = y + tilt * t * length * 0.5;
        surface.blend_ellipse(px, py, 1.9, 1.3, color, 0.28);
        surface.fill_rect(px - 0.75, py - 0.45, 1.5, 0.9, color);
    }
    surface.point(x, y, 0.75, WHITE);
}

fn draw_crown<S: SpriteSurface>(surface: &mut S, y: f64, outline: Rgb, gold: Rgb, light: Rgb) {
    surface.fill_rect(-5.5, y + 1.0, 11.0, 2.2, outline);
    outline_tri(
        surface,
        (-5.0, y + 1.0),
        (-3.2, y + 1.0),
        (-4.6, y - 2.6),
        outline,
        gold,
    );
    outline_tri(
        surface,
        (-1.4, y + 1.0),
        (1.4, y + 1.0),
        (0.0, y - 3.2),
        outline,
        light,
    );
    outline_tri(
        surface,
        (3.2, y + 1.0),
        (5.0, y + 1.0),
        (4.6, y - 2.6),
        outline,
        gold,
    );
    surface.point(0.0, y + 0.2, 1.1, WHITE);
}

fn fang<S: SpriteSurface>(surface: &mut S, x: f64, y: f64, w: f64, len: f64, down: bool) {
    if down {
        outline_tri(surface, (x - w, y), (x + w, y), (x, y + len), OUTLINE, BONE);
    } else {
        outline_tri(surface, (x - w, y), (x + w, y), (x, y - len), OUTLINE, BONE);
    }
}

fn draw_slime<S: SpriteSurface>(surface: &mut S, c: Palette, time: f64, phase: f64) {
    let wobble = ((time * 7.0 + phase).sin() * 0.8).round();
    let rx = 8.4 + wobble;
    let ry = 5.5;
    surface.blend_ellipse(0.0, 9.2, rx + 2.0, 1.5, SHADOW, 0.40);
    // Dripping acid tendrils.
    for index in -2..=2 {
        let x = index as f64 * 3.1;
        let drip = 1.6 + (time * 4.2 + phase + index as f64 * 1.3).sin().abs() * 2.2;
        surface.fill_ellipse(x, 5.0 + drip * 0.5, 1.7, drip * 0.62, c.outline);
        surface.fill_ellipse(x, 4.9 + drip * 0.5, 1.0, drip * 0.40, c.dark);
    }
    // Predatory ooze body.
    surface.fill_ellipse(0.0, 0.4, rx + 1.2, ry + 1.3, c.outline);
    surface.fill_ellipse(0.0, 0.6, rx, ry, c.dark);
    surface.fill_ellipse(0.0, -0.4, rx - 0.9, ry - 1.1, c.body);
    surface.blend_ellipse(-3.4, -3.2, 4.0, 1.5, c.light, 0.62);
    surface.blend_ellipse(3.6, -2.4, 2.2, 0.9, c.light, 0.32);
    // Acid burns and bubbles.
    for (x, y, r) in [(-5.2, 0.6, 0.8), (-1.6, -2.8, 0.55), (4.8, 0.8, 0.9)] {
        surface.blend_ellipse(x, y + (time * 2.0 + x).sin() * 0.3, r, r, c.accent, 0.65);
    }
    // Angry brow ridges and glowing eyes.
    fill_tri(surface, (-6.2, -3.9), (-0.5, -2.6), (-0.6, -1.5), c.outline);
    fill_tri(surface, (6.2, -3.9), (0.5, -2.6), (0.6, -1.5), c.outline);
    glow_slit(surface, -3.2, -1.7, 3.2, 0.85, c.accent);
    glow_slit(surface, 3.2, -1.7, 3.2, -0.85, c.accent);
    // Jagged fanged maw.
    surface.fill_ellipse(0.2, 2.2, 4.5, 2.0, c.outline);
    surface.fill_ellipse(0.2, 2.2, 3.5, 1.35, Rgb::hex(0x13291D));
    surface.blend_ellipse(0.2, 2.6, 2.4, 0.8, c.accent, 0.30);
    for (x, down, len) in [
        (-2.6, true, 1.1),
        (-0.9, true, 0.9),
        (0.9, true, 0.9),
        (2.6, true, 1.1),
        (-1.7, false, 0.8),
        (0.1, false, 0.9),
        (1.8, false, 0.8),
    ] {
        let y = if down { 1.15 } else { 3.05 };
        fang(surface, x, y, 0.5, len, down);
    }
}

fn draw_bat<S: SpriteSurface>(surface: &mut S, c: Palette, time: f64, phase: f64) {
    let flap = ((time * 15.0 + phase).sin() * 2.2).round();
    surface.blend_ellipse(0.0, 9.5, 9.0, 1.6, SHADOW, 0.36);
    for side in [-1.0_f64, 1.0] {
        let wy = side * flap;
        // Swept, angular membrane wings with hooked tips.
        outline_tri(
            surface,
            (side * 2.2, -1.2),
            (side * 12.6, -4.4 + wy),
            (side * 10.0, 2.0 + wy * 0.6),
            c.outline,
            c.dark,
        );
        outline_tri(
            surface,
            (side * 2.4, -0.2),
            (side * 9.6, 1.4 + wy * 0.6),
            (side * 5.0, 4.0 + wy * 0.35),
            c.outline,
            c.dark,
        );
        fill_tri(
            surface,
            (side * 2.9, -1.0),
            (side * 11.5, -3.7 + wy),
            (side * 10.8, -2.6 + wy),
            c.body,
        );
        fill_tri(
            surface,
            (side * 3.2, 0.0),
            (side * 8.6, 1.1 + wy * 0.6),
            (side * 8.0, 0.2 + wy * 0.6),
            c.body,
        );
        fill_tri(
            surface,
            (side * 12.0, -4.3 + wy),
            (side * 13.4, -5.4 + wy),
            (side * 12.8, -3.0 + wy),
            c.light,
        );
    }
    // Long swept ears.
    for side in [-1.0_f64, 1.0] {
        outline_tri(
            surface,
            (side * 1.6, -3.4),
            (side * 4.2, -3.0),
            (side * 5.4, -9.6),
            c.outline,
            c.body,
        );
        fill_tri(
            surface,
            (side * 2.4, -3.5),
            (side * 3.6, -3.3),
            (side * 4.5, -7.2),
            c.dark,
        );
    }
    // Angular torso and narrow head.
    surface.fill_ellipse(0.0, 0.4, 4.0, 4.5, c.outline);
    surface.fill_ellipse(0.0, 0.4, 3.1, 3.5, c.dark);
    fill_tri(surface, (-2.6, -0.2), (2.6, -0.2), (0.0, 4.6), c.body);
    surface.blend_ellipse(-1.0, -0.8, 1.5, 1.8, c.light, 0.35);
    // Burning eyes and fangs.
    glow_slit(surface, -1.7, -1.0, 2.0, 0.55, c.accent);
    glow_slit(surface, 1.7, -1.0, 2.0, -0.55, c.accent);
    fang(surface, -1.2, 1.8, 0.5, 1.5, true);
    fang(surface, 1.2, 1.8, 0.5, 1.5, true);
    fang(surface, 0.0, 2.3, 0.4, 1.0, true);
}

fn draw_wisp<S: SpriteSurface>(surface: &mut S, c: Palette, time: f64, phase: f64) {
    let pulse = (time * 4.0 + phase).sin() * 0.5 + 0.5;
    surface.blend_ellipse(
        0.0,
        0.0,
        14.0 + 2.0 * pulse,
        7.0 + pulse,
        c.body,
        0.10 + 0.05 * pulse,
    );
    surface.blend_ellipse(0.0, 0.0, 8.0, 4.5, c.accent, 0.11);
    // Trailing spirit flames beneath.
    for index in -1..=1 {
        let i = index as f64;
        let sway = (time * 5.0 + phase + i * 1.4).sin() * 1.8;
        let len = 6.0 + (time * 3.5 + phase + i).sin() * 1.4;
        outline_tri(
            surface,
            (i * 2.6 - 1.3, 2.4),
            (i * 2.6 + 1.3, 2.4),
            (i * 2.6 + sway, 2.4 + len),
            c.outline,
            if index == 0 { c.body } else { c.dark },
        );
    }
    // Jagged flame crown.
    for (x, height, tint) in [
        (-4.2, 6.0, c.body),
        (0.0, 8.8, c.body),
        (4.2, 6.0, c.body),
        (-2.1, 4.5, c.light),
        (2.1, 4.5, c.light),
    ] {
        let sway = (time * 6.0 + phase + x).sin() * 0.9;
        outline_tri(
            surface,
            (x - 1.9, -2.6),
            (x + 1.9, -2.6),
            (x + sway, -2.6 - height),
            c.outline,
            tint,
        );
    }
    // Hollow spirit face.
    surface.fill_ellipse(0.0, -0.4, 5.0, 4.4, c.outline);
    surface.fill_ellipse(0.0, -0.4, 4.0, 3.4, c.dark);
    surface.fill_ellipse(0.0, -0.2, 3.1, 2.5, Rgb::hex(0x100A26));
    surface.blend_ellipse(0.0, 0.0, 2.2, 1.5, c.accent, 0.35);
    glow_slit(surface, -1.7, -0.8, 2.1, 0.55, c.accent);
    glow_slit(surface, 1.7, -0.8, 2.1, -0.55, c.accent);
    fill_tri(
        surface,
        (-1.3, 1.0),
        (1.3, 1.0),
        (0.0, 2.0),
        Rgb::hex(0x0B0618),
    );
    // Orbiting embers.
    for orbit in [0.0_f64, 2.1, 4.2] {
        let angle = time * 2.8 + phase + orbit;
        let ox = (angle.cos() * 10.5).round();
        let oy = (angle.sin() * 5.8).round();
        surface.blend_ellipse(ox, oy, 2.2, 1.0, c.accent, 0.35);
        surface.point(ox, oy, 1.2, WHITE);
    }
}

fn draw_beetle<S: SpriteSurface>(surface: &mut S, c: Palette, time: f64, phase: f64) {
    let bob = (time * 6.0 + phase).sin() * 0.45;
    surface.blend_ellipse(0.0, 9.2, 8.6, 1.5, SHADOW, 0.38);
    // Spined legs.
    for side in [-1.0_f64, 1.0] {
        for (index, y) in [-3.0_f64, 0.2, 3.2].into_iter().enumerate() {
            let wiggle = (time * 11.0 + phase + index as f64 * 1.3).sin() * 0.8;
            outline_tri(
                surface,
                (side * 5.4, y + bob),
                (side * 6.6, y + 1.2 + bob),
                (side * 12.2, y - 1.4 + wiggle + bob),
                c.outline,
                c.dark,
            );
            fill_tri(
                surface,
                (side * 6.6, y + 0.3 + bob),
                (side * 7.4, y + 0.8 + bob),
                (side * 11.4, y - 1.1 + wiggle + bob),
                c.body,
            );
        }
    }
    // Angular carapace plates.
    outline_tri(
        surface,
        (-7.8, -0.2),
        (0.0, -6.4),
        (-1.6, 7.2),
        c.outline,
        c.body,
    );
    outline_tri(
        surface,
        (7.8, -0.2),
        (0.0, -6.4),
        (1.6, 7.2),
        c.outline,
        c.dark,
    );
    fill_tri(surface, (-5.8, -0.3), (-0.8, -4.6), (-1.2, 5.2), c.body);
    surface.fill_rect(-0.6, -4.8, 1.2, 11.2, c.outline);
    fill_tri(surface, (-5.4, -0.8), (-1.4, -4.4), (-2.8, -1.8), c.light);
    for (x, y) in [(-3.4, 2.6), (3.2, 2.2), (-2.2, -0.8)] {
        surface.fill_ellipse(x, y + bob, 0.8, 0.8, c.dark);
    }
    // Horned head with serrated mandibles.
    surface.fill_ellipse(0.0, -5.8 + bob, 4.4, 3.2, c.outline);
    surface.fill_ellipse(0.0, -5.8 + bob, 3.4, 2.3, c.dark);
    for side in [-1.0_f64, 1.0] {
        outline_tri(
            surface,
            (side * 1.6, -7.0 + bob),
            (side * 4.4, -7.2 + bob),
            (side * 4.2, -12.6 + bob),
            c.outline,
            c.body,
        );
        outline_tri(
            surface,
            (side * 0.7, -7.4 + bob),
            (side * 2.2, -7.4 + bob),
            (side * 2.0, -10.6 + bob),
            c.outline,
            c.dark,
        );
        glow_slit(surface, side * 1.9, -6.0 + bob, 1.6, -side * 0.4, c.accent);
    }
}

fn draw_skeleton<S: SpriteSurface>(surface: &mut S, c: Palette, time: f64, phase: f64) {
    let bob = (time * 3.6 + phase).sin() * 0.55;
    surface.blend_ellipse(0.0, 9.4, 8.0, 1.5, SHADOW, 0.35);
    // Tattered burial shroud.
    outline_tri(
        surface,
        (-5.0, -1.6 + bob),
        (5.0, -1.6 + bob),
        (0.8, 9.4 + bob),
        c.outline,
        c.dark,
    );
    fill_tri(
        surface,
        (-3.6, -0.6 + bob),
        (3.6, -0.6 + bob),
        (0.4, 8.0 + bob),
        Rgb::hex(0x2E2344),
    );
    // Bone scythe / cleaver arm.
    let slash = (time * 6.0 + phase).sin() * 0.7;
    surface.fill_rect(7.2, -5.6 + slash + bob, 1.3, 12.6, c.outline);
    surface.fill_rect(7.5, -5.2 + slash + bob, 0.7, 11.6, Rgb::hex(0x6B5A45));
    outline_tri(
        surface,
        (8.2, -6.0 + slash + bob),
        (13.6, -3.8 + slash + bob),
        (8.0, 0.4 + slash + bob),
        c.outline,
        Rgb::hex(0xC9CEDF),
    );
    fill_tri(
        surface,
        (8.6, -4.8 + slash + bob),
        (12.0, -3.5 + slash + bob),
        (8.4, -0.6 + slash + bob),
        c.light,
    );
    // Spine and ribs.
    surface.fill_rect(-0.8, -1.2 + bob, 1.6, 9.8, c.outline);
    surface.fill_rect(-0.35, -0.8 + bob, 0.7, 9.0, c.body);
    for row in 0..4 {
        let y = 0.4 + row as f64 * 1.75 + bob;
        for side in [-1.0_f64, 1.0] {
            let rx = 3.6 - row as f64 * 0.35;
            surface.fill_ellipse(side * (rx - 0.2), y + 0.45, rx + 0.7, 0.9, c.outline);
            surface.fill_ellipse(side * (rx - 0.2), y, rx, 0.45, c.body);
        }
    }
    // Shoulder bone spikes.
    for side in [-1.0_f64, 1.0] {
        outline_tri(
            surface,
            (side * 3.8, -1.2 + bob),
            (side * 6.6, -0.4 + bob),
            (side * 8.4, -3.6 + bob),
            c.outline,
            c.body,
        );
    }
    // Cracked skull with blazing sockets.
    surface.fill_ellipse(0.0, -5.4 + bob, 5.9, 5.0, c.outline);
    surface.fill_ellipse(0.0, -5.6 + bob, 5.0, 4.1, c.body);
    fill_tri(
        surface,
        (-5.8, -7.2 + bob),
        (-1.4, -8.0 + bob),
        (-1.0, -6.9 + bob),
        c.outline,
    );
    fill_tri(
        surface,
        (5.8, -7.2 + bob),
        (1.4, -8.0 + bob),
        (1.0, -6.9 + bob),
        c.outline,
    );
    for side in [-1.0_f64, 1.0] {
        let ex = side * 2.25;
        let ey = -5.4 + bob;
        surface.blend_ellipse(ex, ey, 2.4, 2.3, c.accent, 0.25);
        surface.fill_ellipse(ex, ey, 1.65, 1.85, EYE_DARK);
        surface.fill_ellipse(ex, ey + 0.1, 0.9, 1.05, c.accent);
        surface.point(ex - 0.25, ey - 0.3, 0.55, WHITE);
    }
    fill_tri(
        surface,
        (-0.7, -3.5 + bob),
        (0.7, -3.5 + bob),
        (0.0, -2.2 + bob),
        EYE_DARK,
    );
    surface.fill_rect(-3.4, -1.8 + bob, 6.8, 2.6, c.outline);
    surface.fill_rect(-2.8, -1.6 + bob, 5.6, 1.9, c.body);
    for x in [-2.0, -0.8, 0.4, 1.6] {
        surface.fill_rect(x, -1.6 + bob, 0.35, 1.9, c.outline);
        outline_tri(
            surface,
            (x - 0.3, -0.1 + bob),
            (x + 0.5, -0.1 + bob),
            (x + 0.1, 0.7 + bob),
            c.outline,
            c.body,
        );
    }
}

fn draw_goblin<S: SpriteSurface>(surface: &mut S, c: Palette, time: f64, phase: f64) {
    let hop = ((time * 9.0 + phase).sin() * 0.8).round();
    surface.blend_ellipse(0.0, 9.4, 7.0, 1.5, SHADOW, 0.36);
    // Boots.
    for side in [-1.0_f64, 1.0] {
        surface.fill_rect(side * 3.4 - 2.2, 6.2 + hop, 4.4, 3.2, c.outline);
        surface.fill_rect(side * 3.4 - 1.6, 6.5 + hop, 3.2, 2.5, Rgb::hex(0x2A2030));
    }
    // Jagged rusty dagger.
    let slash = (time * 7.0 + phase).sin() * 0.9;
    surface.fill_rect(6.8, 1.0 + hop + slash, 1.2, 4.2, c.outline);
    surface.fill_rect(7.0, 1.2 + hop + slash, 0.7, 3.8, Rgb::hex(0x5B4030));
    outline_tri(
        surface,
        (6.6, 0.8 + hop + slash),
        (9.6, -4.8 + hop + slash),
        (8.4, 0.4 + hop + slash),
        c.outline,
        STEEL,
    );
    fill_tri(
        surface,
        (7.2, 0.0 + hop + slash),
        (9.1, -3.4 + hop + slash),
        (8.2, -0.2 + hop + slash),
        c.light,
    );
    // Hunched leather-armoured torso.
    surface.fill_ellipse(0.0, 3.8 + hop, 5.4, 4.6, c.outline);
    surface.fill_ellipse(0.0, 3.8 + hop, 4.4, 3.7, Rgb::hex(0x5B3A2C));
    surface.blend_ellipse(-1.6, 2.4 + hop, 2.4, 2.0, Rgb::hex(0x8A6040), 0.55);
    surface.fill_rect(-4.4, 4.1 + hop, 8.8, 1.1, c.outline);
    surface.fill_rect(-1.0, 3.9 + hop, 2.0, 1.5, GOLD);
    // Clawed arms.
    for side in [-1.0_f64, 1.0] {
        surface.fill_ellipse(side * 6.4, 2.8 + hop, 2.1, 2.9, c.outline);
        surface.fill_ellipse(side * 6.4, 2.8 + hop, 1.4, 2.2, c.body);
        for claw in -1..=1 {
            outline_tri(
                surface,
                (side * 6.8 + claw as f64 * 0.8, 5.4 + hop),
                (side * 7.5 + claw as f64 * 0.8, 5.4 + hop),
                (side * 7.2 + claw as f64 * 0.9, 7.8 + hop),
                c.outline,
                c.light,
            );
        }
    }
    // Long pointed ears.
    for side in [-1.0_f64, 1.0] {
        outline_tri(
            surface,
            (side * 4.0, -4.8 + hop),
            (side * 5.2, -2.6 + hop),
            (side * 11.2, -6.0 + hop),
            c.outline,
            c.body,
        );
        fill_tri(
            surface,
            (side * 4.8, -4.2 + hop),
            (side * 5.4, -3.4 + hop),
            (side * 9.4, -5.3 + hop),
            c.dark,
        );
    }
    // Skull-like face with underbite fangs.
    surface.fill_ellipse(0.0, -3.6 + hop, 5.8, 4.9, c.outline);
    surface.fill_ellipse(0.0, -3.6 + hop, 4.8, 4.0, c.body);
    fill_tri(
        surface,
        (-5.0, -5.6 + hop),
        (-0.6, -6.7 + hop),
        (-0.8, -5.0 + hop),
        c.outline,
    );
    fill_tri(
        surface,
        (5.0, -5.6 + hop),
        (0.6, -6.7 + hop),
        (0.8, -5.0 + hop),
        c.outline,
    );
    glow_slit(surface, -2.2, -4.3 + hop, 2.3, 0.75, c.accent);
    glow_slit(surface, 2.2, -4.3 + hop, 2.3, -0.75, c.accent);
    // War-paint slash.
    surface.fill_rect(-4.2, -1.8 + hop, 2.0, 0.65, Rgb::hex(0xA62A3A));
    surface.fill_ellipse(0.0, -2.6 + hop, 0.8, 0.6, c.dark);
    surface.fill_rect(-2.8, -1.2 + hop, 5.6, 1.4, c.outline);
    surface.fill_rect(-2.2, -1.1 + hop, 4.4, 0.8, MOUTH);
    fang(surface, -1.9, -0.8 + hop, 0.45, 0.9, false);
    fang(surface, -0.6, -0.8 + hop, 0.45, 1.0, false);
    fang(surface, 0.9, -0.8 + hop, 0.45, 0.9, false);
    fang(surface, 2.1, -0.8 + hop, 0.45, 0.8, false);
}

fn draw_wraith<S: SpriteSurface>(surface: &mut S, c: Palette, time: f64, phase: f64) {
    let float = (time * 3.0 + phase).sin() * 1.0;
    surface.blend_ellipse(0.0, 10.0, 8.5, 1.6, SHADOW, 0.22);
    surface.blend_ellipse(0.0, float, 12.0, 12.0, c.accent, 0.06);
    // Ragged spectral cloak formed from tapered shreds.
    for (index, x) in [-5.0_f64, -2.4, 0.4, 3.0, 5.8].into_iter().enumerate() {
        let sway = (time * 4.2 + phase + index as f64 * 0.9).sin() * 1.6;
        let length = 7.0 + (index % 2) as f64 * 2.6 + (time * 3.0 + index as f64).sin().abs() * 1.4;
        outline_tri(
            surface,
            (x - 2.4, -1.5 + float),
            (x + 2.4, -1.5 + float),
            (x + sway, -1.5 + float + length),
            c.outline,
            if index % 2 == 0 { c.dark } else { c.body },
        );
    }
    // Cloaked shoulders and cowl.
    surface.fill_ellipse(0.0, -3.4 + float, 7.4, 5.2, c.outline);
    surface.fill_ellipse(0.0, -3.6 + float, 6.4, 4.2, c.dark);
    surface.fill_ellipse(0.0, -4.2 + float, 5.4, 3.5, c.body);
    surface.blend_ellipse(-1.8, -6.2 + float, 2.8, 1.2, c.light, 0.35);
    // Hollow cowl face and blazing eyes.
    surface.fill_ellipse(0.0, -3.3 + float, 4.2, 3.8, c.outline);
    surface.fill_ellipse(0.0, -3.0 + float, 3.3, 2.9, Rgb::hex(0x0B0718));
    glow_slit(surface, -1.8, -3.7 + float, 2.4, 0.85, c.accent);
    glow_slit(surface, 1.8, -3.7 + float, 2.4, -0.85, c.accent);
    fill_tri(
        surface,
        (-1.6, -1.7 + float),
        (1.6, -1.7 + float),
        (0.0, -0.3 + float),
        Rgb::hex(0x07040F),
    );
    // Skeletal talon hands.
    for side in [-1.0_f64, 1.0] {
        let wave = (time * 4.2 + phase + side).sin() * 0.8;
        let hx = side * 7.6;
        let hy = 0.8 + float + wave;
        surface.fill_ellipse(hx, hy, 2.0, 1.6, c.outline);
        surface.fill_ellipse(hx, hy, 1.3, 1.0, c.dark);
        for claw in -1..=1 {
            outline_tri(
                surface,
                (hx + claw as f64 * 0.6 - 0.4, hy),
                (hx + claw as f64 * 0.6 + 0.4, hy),
                (hx + claw as f64 * 1.1, hy + 3.0),
                c.outline,
                c.accent,
            );
        }
    }
    // Wisps of drifting soul-fire.
    for index in 0..3 {
        let offset = (time * 2.4 + phase + index as f64 * 2.1).sin();
        surface.blend_ellipse(
            offset * 6.0,
            7.5 + index as f64 * 1.6 + float,
            2.4,
            1.1,
            c.accent,
            0.18,
        );
    }
}

fn draw_myconid<S: SpriteSurface>(surface: &mut S, c: Palette, time: f64, phase: f64) {
    let bob = (time * 2.6 + phase).sin() * 0.55;
    surface.blend_ellipse(0.0, 9.4, 7.4, 1.5, SHADOW, 0.38);
    // Root tendrils at base.
    for side in [-1.0_f64, 1.0] {
        for claw in 0..2 {
            let x = side * (4.2 + claw as f64 * 1.6);
            outline_tri(
                surface,
                (x - 1.0, 7.0 + bob),
                (x + 1.0, 7.0 + bob),
                (x + side * 2.0, 10.6 + bob),
                c.outline,
                c.dark,
            );
        }
    }
    // Gnarled stalk body.
    surface.fill_ellipse(0.0, 4.0 + bob, 4.5, 5.4, c.outline);
    surface.fill_ellipse(0.0, 4.0 + bob, 3.6, 4.6, Rgb::hex(0xB8A88F));
    surface.blend_ellipse(1.5, 4.8 + bob, 2.4, 3.8, Rgb::hex(0x6B5B4E), 0.65);
    // Clawed arms.
    for side in [-1.0_f64, 1.0] {
        outline_tri(
            surface,
            (side * 3.8, 3.0 + bob),
            (side * 5.4, 4.4 + bob),
            (side * 8.8, 6.5 + bob),
            c.outline,
            c.dark,
        );
        outline_tri(
            surface,
            (side * 7.8, 5.6 + bob),
            (side * 9.0, 6.2 + bob),
            (side * 9.2, 9.0 + bob),
            c.outline,
            c.light,
        );
    }
    // Sunken toxic eyes and jagged maw.
    for side in [-1.0_f64, 1.0] {
        let ex = side * 1.9;
        let ey = 3.1 + bob;
        surface.blend_ellipse(ex, ey, 2.1, 1.9, c.accent, 0.28);
        surface.fill_ellipse(ex, ey, 1.4, 1.5, EYE_DARK);
        glow_slit(surface, ex, ey, 1.5, side * 0.5, c.accent);
    }
    surface.fill_rect(-2.0, 4.8 + bob, 4.0, 1.2, EYE_DARK);
    fang(surface, -1.2, 4.8 + bob, 0.4, 0.9, false);
    fang(surface, 0.0, 4.8 + bob, 0.4, 1.1, false);
    fang(surface, 1.2, 4.8 + bob, 0.4, 0.9, false);
    // Jagged blood-red cap with dripping rim.
    fill_ellipse_with_rim(surface, 0.0, -4.4 + bob, 9.6, 5.4, c.outline, c.dark);
    surface.fill_ellipse(0.0, -5.0 + bob, 8.5, 4.4, c.body);
    for index in -2..=2 {
        let x = index as f64 * 3.6;
        let length = 2.4 + if index % 2 == 0 { 1.2 } else { 0.2 };
        outline_tri(
            surface,
            (x - 1.7, -1.6 + bob),
            (x + 1.7, -1.6 + bob),
            (x + index as f64 * 0.5, -1.6 + bob + length),
            c.outline,
            c.dark,
        );
    }
    surface.blend_ellipse(-3.0, -6.8 + bob, 3.6, 1.5, c.light, 0.22);
    for (x, y, rx, ry) in [
        (-4.6, -5.0, 1.5, 1.1),
        (-0.4, -7.1, 1.2, 0.9),
        (3.8, -5.6, 1.4, 1.0),
        (1.8, -3.4, 0.9, 0.7),
    ] {
        surface.fill_ellipse(x, y + bob, rx, ry, c.light);
    }
    // Toxic spores drifting off the cap.
    let pulse = (time * 3.0 + phase).sin() * 0.5 + 0.5;
    for index in 0..4 {
        let angle = time * 1.9 + phase + index as f64 * 1.6;
        let x = angle.cos() * 10.5;
        let y = -8.5 + angle.sin() * 3.4 + bob;
        surface.blend_ellipse(x, y, 1.4, 1.4, c.accent, 0.18 + pulse * 0.25);
        surface.point(x, y, 0.9, c.accent);
    }
}

fn fill_ellipse_with_rim<S: SpriteSurface>(
    surface: &mut S,
    cx: f64,
    cy: f64,
    rx: f64,
    ry: f64,
    outline: Rgb,
    fill: Rgb,
) {
    surface.fill_ellipse(cx, cy, rx + 1.0, ry + 1.0, outline);
    surface.fill_ellipse(cx, cy, rx - 0.8, ry - 0.9, fill);
}

fn draw_imp<S: SpriteSurface>(surface: &mut S, c: Palette, time: f64, phase: f64) {
    let bob = (time * 5.0 + phase).sin() * 0.75;
    let flap = ((time * 15.0 + phase).sin() * 1.8).round();
    surface.blend_ellipse(0.0, 9.0, 7.2, 1.5, SHADOW, 0.35);
    // Barbed tail.
    let tail = (time * 4.0 + phase).sin() * 1.3;
    outline_tri(
        surface,
        (4.0, 5.4 + bob),
        (5.4, 6.0 + bob),
        (8.2, 1.4 + tail + bob),
        c.outline,
        c.dark,
    );
    outline_tri(
        surface,
        (7.4, 1.6 + tail + bob),
        (9.8, 0.4 + tail + bob),
        (8.6, 3.8 + tail + bob),
        c.outline,
        c.body,
    );
    // Sharp torn wings.
    for side in [-1.0_f64, 1.0] {
        let wy = side * flap * 0.7;
        outline_tri(
            surface,
            (side * 2.8, -2.2 + bob),
            (side * 11.8, -5.2 + wy + bob),
            (side * 9.4, 2.6 + wy + bob),
            c.outline,
            c.dark,
        );
        outline_tri(
            surface,
            (side * 3.0, -0.8 + bob),
            (side * 8.6, 1.8 + wy + bob),
            (side * 5.2, 4.4 + wy * 0.5 + bob),
            c.outline,
            Rgb::hex(0x4A1638),
        );
        fill_tri(
            surface,
            (side * 3.4, -2.0 + bob),
            (side * 10.8, -4.4 + wy + bob),
            (side * 10.0, -3.2 + wy + bob),
            c.body,
        );
    }
    // Lean crimson body.
    surface.fill_ellipse(0.0, 3.4 + bob, 4.6, 4.4, c.outline);
    surface.fill_ellipse(0.0, 3.4 + bob, 3.7, 3.5, c.dark);
    surface.fill_ellipse(0.0, 3.0 + bob, 2.8, 2.8, c.body);
    surface.blend_ellipse(-0.8, 2.2 + bob, 1.6, 1.9, c.light, 0.45);
    // Clawed arms.
    for side in [-1.0_f64, 1.0] {
        surface.fill_ellipse(side * 5.2, 2.8 + bob, 1.9, 2.5, c.outline);
        surface.fill_ellipse(side * 5.2, 2.8 + bob, 1.2, 1.8, c.body);
        for claw in -1..=1 {
            outline_tri(
                surface,
                (side * 5.8 + claw as f64 * 0.5, 4.8 + bob),
                (side * 6.2 + claw as f64 * 0.5, 4.8 + bob),
                (side * 6.2 + claw as f64 * 0.7, 7.0 + bob),
                c.outline,
                c.light,
            );
        }
    }
    // Head, swept horns, pointed ears.
    for side in [-1.0_f64, 1.0] {
        outline_tri(
            surface,
            (side * 2.2, -6.4 + bob),
            (side * 4.6, -5.4 + bob),
            (side * 6.8, -11.8 + bob),
            c.outline,
            c.light,
        );
        fill_tri(
            surface,
            (side * 2.8, -5.8 + bob),
            (side * 4.0, -5.4 + bob),
            (side * 5.8, -10.0 + bob),
            c.dark,
        );
        outline_tri(
            surface,
            (side * 4.2, -4.0 + bob),
            (side * 5.0, -2.8 + bob),
            (side * 9.0, -5.0 + bob),
            c.outline,
            c.body,
        );
    }
    surface.fill_ellipse(0.0, -4.0 + bob, 5.2, 4.4, c.outline);
    surface.fill_ellipse(0.0, -4.0 + bob, 4.2, 3.5, c.body);
    fill_tri(
        surface,
        (-4.6, -5.6 + bob),
        (-0.4, -6.8 + bob),
        (-0.6, -5.0 + bob),
        c.outline,
    );
    fill_tri(
        surface,
        (4.6, -5.6 + bob),
        (0.4, -6.8 + bob),
        (0.6, -5.0 + bob),
        c.outline,
    );
    glow_slit(surface, -2.0, -4.3 + bob, 2.3, 0.85, c.accent);
    glow_slit(surface, 2.0, -4.3 + bob, 2.3, -0.85, c.accent);
    surface.fill_rect(-2.4, -1.9 + bob, 4.8, 1.2, c.outline);
    surface.fill_rect(-1.8, -1.7 + bob, 3.6, 0.7, MOUTH);
    fang(surface, -1.3, -1.7 + bob, 0.4, 0.8, true);
    fang(surface, 0.2, -1.7 + bob, 0.4, 0.9, true);
    fang(surface, 1.4, -1.7 + bob, 0.35, 0.7, true);
}

fn draw_golem<S: SpriteSurface>(surface: &mut S, c: Palette, time: f64, phase: f64) {
    let bob = (time * 2.6 + phase).sin() * 0.4;
    surface.blend_ellipse(0.0, 10.6, 12.0, 2.2, SHADOW, 0.42);
    // Heavy pillar legs.
    for side in [-1.0_f64, 1.0] {
        outline_tri(
            surface,
            (side * 2.4, 3.0 + bob),
            (side * 7.6, 3.6 + bob),
            (side * 6.8, 10.2 + bob),
            c.outline,
            c.dark,
        );
        surface.fill_rect(side * 4.6 - 2.4, 4.4 + bob, 4.8, 5.6, c.dark);
        surface.fill_rect(side * 4.6 - 1.8, 5.0 + bob, 3.2, 1.4, c.body);
        surface.fill_rect(side * 4.6 - 2.6, 8.8 + bob, 5.2, 2.2, c.outline);
        surface.fill_rect(side * 4.6 - 2.0, 9.0 + bob, 4.0, 1.5, c.body);
        surface.fill_rect(side * 4.6 - 0.6, 6.8 + bob, 1.0, 2.2, c.accent);
    }
    // Massive spiked shoulders and hammer fists.
    for side in [-1.0_f64, 1.0] {
        let swing = (time * 2.2 + phase + side * 1.3).sin() * 0.6;
        outline_tri(
            surface,
            (side * 5.4, -4.4 + bob),
            (side * 10.8, -3.0 + bob),
            (side * 10.4, 3.8 + bob),
            c.outline,
            c.body,
        );
        outline_tri(
            surface,
            (side * 6.0, -4.4 + bob),
            (side * 9.4, -3.4 + bob),
            (side * 11.4, -9.0 + bob),
            c.outline,
            c.dark,
        );
        fill_tri(
            surface,
            (side * 6.8, -4.2 + bob),
            (side * 8.8, -3.6 + bob),
            (side * 10.4, -7.6 + bob),
            c.light,
        );
        surface.fill_ellipse(side * 9.8, 5.0 + bob + swing, 3.6, 3.2, c.outline);
        surface.fill_ellipse(side * 9.8, 5.0 + bob + swing, 2.9, 2.5, c.dark);
        surface.fill_ellipse(side * 9.8, 4.6 + bob + swing, 2.2, 1.8, c.body);
        surface.fill_rect(side * 9.8 - 1.8, 4.0 + bob + swing, 3.6, 0.7, c.accent);
        surface.fill_rect(side * 9.8 - 0.4, 3.2 + bob + swing, 0.8, 3.0, c.accent);
    }
    // Angular armoured torso with molten core.
    outline_tri(
        surface,
        (-7.4, -2.6 + bob),
        (7.4, -2.6 + bob),
        (5.6, 7.4 + bob),
        c.outline,
        c.dark,
    );
    outline_tri(
        surface,
        (-7.4, -2.6 + bob),
        (-5.6, 7.4 + bob),
        (0.0, 8.6 + bob),
        c.outline,
        c.body,
    );
    fill_quad(
        surface,
        (-5.8, -1.6 + bob),
        (5.8, -1.6 + bob),
        (3.8, 4.8 + bob),
        (-3.8, 4.8 + bob),
        c.body,
    );
    fill_tri(
        surface,
        (-4.6, -1.2 + bob),
        (0.0, -3.4 + bob),
        (-1.0, 2.4 + bob),
        c.light,
    );
    surface.fill_rect(-3.6, 1.0 + bob, 7.2, 0.8, c.dark);
    surface.fill_rect(-0.6, -0.4 + bob, 1.2, 4.4, c.accent);
    surface.fill_rect(-2.0, 1.4 + bob, 4.0, 0.8, c.accent);
    surface.blend_ellipse(0.0, 2.08 + bob, 2.0, 2.0, c.accent, 0.30);
    // Horned helm head.
    outline_tri(
        surface,
        (-4.8, -5.2 + bob),
        (4.8, -5.2 + bob),
        (3.6, -10.6 + bob),
        c.outline,
        c.body,
    );
    outline_tri(
        surface,
        (-4.6, -7.4 + bob),
        (-3.0, -6.4 + bob),
        (-7.2, -11.6 + bob),
        c.outline,
        c.dark,
    );
    outline_tri(
        surface,
        (4.6, -7.4 + bob),
        (3.0, -6.4 + bob),
        (7.2, -11.6 + bob),
        c.outline,
        c.dark,
    );
    surface.fill_rect(-4.2, -7.2 + bob, 8.4, 1.8, c.dark);
    glow_slit(surface, -2.2, -7.4 + bob, 2.2, 0.65, c.accent);
    glow_slit(surface, 2.2, -7.4 + bob, 2.2, -0.65, c.accent);
    surface.fill_rect(-2.4, -5.2 + bob, 4.8, 1.2, c.outline);
    surface.fill_rect(-1.8, -5.0 + bob, 3.6, 0.6, c.accent);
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
    surface.blend_ellipse(0.0, 13.0, 8.4, 2.0, SHADOW, 0.46);

    // Tattered cloak behind the hunter.
    fill_tri(surface, (-5.6, -2.2), (5.6, -2.2), (8.8, 11.6), outline);
    fill_tri(surface, (-6.8, 2.0), (-1.2, 3.0), (-4.8, 12.6), outline);
    fill_quad(
        surface,
        (-5.2, -1.8),
        (5.2, -1.8),
        (7.6, 9.6),
        (-6.0, 9.6),
        body_dark,
    );
    fill_tri(surface, (-5.8, 4.0), (-2.0, 4.2), (-4.8, 11.4), body);
    fill_tri(surface, (5.6, 3.4), (2.6, 4.2), (5.4, 10.0), body_dark);

    // Armoured boots and legs.
    for side in [-1.0_f64, 1.0] {
        surface.fill_rect(side * 3.4 - 2.0, 5.4, 4.0, 7.4, outline);
        surface.fill_rect(side * 3.4 - 1.4, 5.8, 2.8, 6.4, tunic_dark);
        surface.fill_ellipse(side * 3.4, 6.4, 1.6, 1.4, tunic_light);
        outline_tri(
            surface,
            (side * 3.4 - 2.4, 12.4),
            (side * 3.4 + 2.4, 12.4),
            (side * 3.4 + 3.4, 11.0),
            outline,
            boot,
        );
    }

    // Lean armoured torso.
    fill_quad(
        surface,
        (-6.2, -1.6),
        (6.2, -1.6),
        (4.4, 6.6),
        (-4.4, 6.6),
        outline,
    );
    fill_quad(
        surface,
        (-5.2, -1.0),
        (5.2, -1.0),
        (3.6, 5.8),
        (-3.6, 5.8),
        tunic,
    );
    fill_tri(
        surface,
        (-4.4, -0.8),
        (-0.6, -1.0),
        (-2.0, 4.4),
        tunic_light,
    );
    fill_tri(surface, (4.4, -0.6), (2.2, 0.0), (3.2, 5.2), tunic_dark);
    // Gold chest trim and belt.
    outline_tri(
        surface,
        (-3.6, -0.8),
        (-2.4, -0.8),
        (0.0, 3.0),
        outline,
        gold,
    );
    outline_tri(surface, (3.6, -0.8), (2.4, -0.8), (0.0, 3.0), outline, gold);
    surface.fill_rect(-4.6, 4.6, 9.2, 1.8, outline);
    surface.fill_rect(-4.0, 4.8, 8.0, 1.2, gold);
    surface.fill_rect(-1.2, 4.4, 2.4, 2.2, outline);
    surface.fill_rect(-0.6, 4.6, 1.2, 1.7, gold_light);

    // Angular pauldrons and gauntlets.
    for side in [-1.0_f64, 1.0] {
        outline_tri(
            surface,
            (side * 4.2, -2.4),
            (side * 8.4, -1.2),
            (side * 7.4, 2.6),
            outline,
            body,
        );
        fill_tri(
            surface,
            (side * 4.8, -2.0),
            (side * 7.6, -1.2),
            (side * 7.0, 0.6),
            body_light,
        );
        surface.fill_rect(side * 7.6 - 1.4, 2.0, 2.8, 5.0, outline);
        surface.fill_rect(side * 7.6 - 0.9, 2.4, 1.8, 4.2, tunic);
        surface.fill_ellipse(side * 7.8, 7.0, 1.8, 1.6, outline);
        surface.fill_ellipse(side * 7.8, 7.0, 1.2, 1.0, boot);
    }
    // Jagged hunting dagger in the right gauntlet.
    let blade_glow = 0.5 + 0.5 * (time * 2.0).sin();
    outline_tri(
        surface,
        (8.8, 5.2),
        (10.4, 6.0),
        (12.8, 12.6),
        outline,
        STEEL,
    );
    fill_tri(
        surface,
        (9.3, 5.8),
        (10.0, 6.2),
        (12.0, 11.4),
        fade(STEEL, 0.35 * blade_glow),
    );
    surface.fill_rect(8.4, 4.6, 3.0, 1.4, outline);
    surface.fill_rect(8.7, 4.8, 2.4, 0.7, gold);

    // High leather half-mask and cowl shadow.
    surface.fill_ellipse(0.0, -6.2, 6.8, 6.6, outline);
    surface.fill_ellipse(0.0, -6.2, 5.9, 5.7, body);
    surface.blend_ellipse(1.8, -5.0, 4.0, 4.2, body_dark, 0.55);
    surface.blend_ellipse(-2.2, -9.4, 3.4, 2.0, body_light, 0.62);
    // Swept-back pointed hood tips.
    for side in [-1.0_f64, 1.0] {
        outline_tri(
            surface,
            (side * 3.4, -9.2),
            (side * 6.6, -8.4),
            (side * 8.6, -14.4),
            outline,
            body,
        );
        fill_tri(
            surface,
            (side * 4.2, -9.2),
            (side * 5.6, -8.9),
            (side * 7.5, -12.8),
            body_light,
        );
    }
    // Deep hood opening, hair and stern eyes.
    surface.fill_ellipse(0.0, -5.8, 5.0, 5.0, outline);
    surface.fill_ellipse(0.0, -5.8, 4.2, 4.2, hair);
    surface.fill_ellipse(0.0, -5.0, 3.8, 3.7, skin);
    // Jagged hair fringe.
    for (x, tip) in [(-3.2, -3.2), (-1.4, -2.4), (0.6, -2.8), (2.6, -2.2)] {
        fill_tri(surface, (x - 1.2, -7.4), (x + 1.2, -7.4), (x, tip), hair);
    }
    surface.blend_ellipse(0.0, -1.8, 3.2, 0.9, skin_shade, 0.55);
    // Narrow glowing eyes with hard brows.
    for side in [-1.0_f64, 1.0] {
        let ex = side * 2.05;
        let ey = -5.4;
        surface.blend_ellipse(ex, ey, 1.9, 1.1, gold_light, 0.30);
        surface.fill_ellipse(ex, ey, 1.25, 0.78, EYE_DARK);
        surface.fill_ellipse(ex, ey, 0.78, 0.5, gold);
        surface.point(ex - side * 0.18, ey - 0.1, 0.42, WHITE);
        fill_tri(
            surface,
            (side * 4.2, -6.6),
            (side * 0.4, -6.0),
            (side * 3.6, -5.4),
            outline,
        );
    }
    fill_tri(surface, (-0.5, -4.2), (0.5, -4.2), (0.0, -3.5), skin_shade);
    // Scarf mask across the lower face, with jagged trailing ribbons.
    surface.fill_rect(-5.8, -3.4, 11.6, 2.5, outline);
    surface.fill_rect(-5.2, -3.2, 10.4, 1.8, accent);
    surface.blend_rect(-2.2, -3.0, 5.2, 0.8, accent.shade(0.72), 0.65);
    surface.fill_rect(-1.2, -3.1, 2.4, 0.6, gold);
    for step in 0..4 {
        let wave = (time * 3.2 + step as f64 * 0.85).sin() * 1.5;
        let x = -5.8 - step as f64 * 2.5;
        let y = -1.6 + wave + step as f64 * 0.45;
        let shade = if step == 3 {
            accent.shade(0.55)
        } else if step == 1 {
            accent.shade(0.78)
        } else {
            accent
        };
        outline_tri(
            surface,
            (x, y - 0.9),
            (x, y + 1.5),
            (x - 4.4, y + (time * 2.4 + step as f64).sin() * 1.1 + 0.4),
            outline,
            shade,
        );
    }
    // Gold circlet rune on the hood.
    surface.fill_rect(-1.2, -10.6, 2.4, 1.2, outline);
    outline_tri(
        surface,
        (-0.9, -9.8),
        (0.9, -9.8),
        (0.0, -12.0),
        outline,
        gold_light,
    );
    surface.point(0.0, -10.5, 0.7, WHITE);
}
