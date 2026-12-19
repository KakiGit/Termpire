use crossterm::style::Color as C;

use crate::app::App;
use crate::game::battle::{
    Battle, BattleState, Boon, Enemy, Particle, ParticleKind, Pickup, PickupKind, Projectile,
    WAVE_COUNT,
};
use crate::game::biome::{Biome, BiomeMap};
use crate::game::enemies::boss_title;
use crate::game::items::{Appearance, DEPOT_SLOTS, ItemKind, Rarity};
use crate::game::progression::format_duration;
use termforge::{EngineGraphics, PixelMode, SceneImage};

use super::enemy_art::{self, EnemyRank, SpriteSurface};
use super::hero_art::{HeroLook, hero_look};
use super::item_art;
use super::pixel::{PixelCanvas, Rgb, hash2};
use super::{
    BAR_BG, BAR_BG_ALT, BAR_GOLD, BAR_INK, BAR_MUTED, Canvas, INK, PAPER, clipped, colors_enabled,
    draw_footer_line, draw_panel,
};

const WHITE: Rgb = Rgb::hex(0xFFFDF8);
const GOLD: Rgb = Rgb::hex(0xFFD86B);
const PINK: Rgb = Rgb::hex(0xFF7FA8);
const MINT: Rgb = Rgb::hex(0x9BE8B8);
const fn rgb(hex: u32) -> C {
    C::Rgb {
        r: ((hex >> 16) & 0xff) as u8,
        g: ((hex >> 8) & 0xff) as u8,
        b: (hex & 0xff) as u8,
    }
}

pub(crate) fn draw_battle(
    canvas: &mut Canvas,
    app: &App,
    color: bool,
    graphics: &mut EngineGraphics,
) {
    let Some(battle) = app.battle() else {
        super::camp::draw_camp(canvas, app, graphics.mode());
        return;
    };
    let w = canvas.width();
    let h = canvas.height();
    let scene_top = 1;
    let scene_rows = (h - 2).max(1);
    let color_enabled = colors_enabled();
    let mode = graphics.mode();
    let use_color = color && color_enabled;
    // Kitty layers sit over cell backgrounds, so modal cell overlays (boon
    // cards) temporarily fall back to cell-rendered scenes for an opaque UI.
    let modal = battle.choices_open();
    let native_scene = use_color && !modal;
    let (out_w, out_h) = if native_scene {
        graphics
            .scene_image_pixels(w, scene_rows)
            .unwrap_or_else(|| graphics.pixel_size(w, scene_rows))
    } else {
        graphics.pixel_size(w, scene_rows)
    };

    if native_scene && graphics.layered_scene_supported() {
        draw_battle_layered(battle, w, scene_rows, scene_top, out_w, out_h, graphics);
    } else {
        let mut pixels = BattlePixels::new(w, scene_rows, out_w, out_h, Rgb::hex(0x241B38));
        let camera = BattleCamera::new(
            battle,
            pixels.world_w,
            pixels.world_h,
            pixels.scale_x,
            pixels.scale_y,
        );
        let (grid_w, grid_h) = terrain_grid_size(w, scene_rows, out_w, out_h);
        draw_terrain_blocks(&mut pixels, &battle.map, &camera, grid_w, grid_h);
        draw_battle_layers(&mut pixels, battle, &camera);
        if use_color {
            if native_scene && graphics.image_presentation_enabled() {
                graphics.queue_scene_image(SceneImage {
                    x: 0,
                    y: scene_top,
                    cols: w,
                    rows: scene_rows,
                    width: out_w,
                    height: out_h,
                    pixels: pixels.to_rgb(),
                    has_alpha: false,
                    upscale: false,
                });
            } else {
                graphics.render_2d_sized(w, scene_rows, out_w, out_h, pixels.as_rgba());
                if modal {
                    graphics.blit(canvas, 0, scene_top);
                } else {
                    graphics.blit_scene_image(canvas, 0, scene_top);
                }
            }
        } else {
            pixels.blit_mono(canvas, 0, scene_top, mode);
        }
    }

    draw_hud(canvas, battle);
    if battle.finished() {
        draw_result(canvas, app, battle, graphics);
        draw_footer_line(
            canvas,
            h - 1,
            "Enter / Esc return to camp",
            BAR_MUTED,
            false,
        );
    } else {
        if battle.choices_open() {
            draw_boon_overlay(canvas, battle);
        }
        draw_battle_footer(canvas, battle);
    }
}

/// Render the live battle scene at an explicit pixel size without the HUD or
/// result overlay. Used by the deterministic recorder so captures show the
/// same native-resolution scene that Kitty presentation shows in Ghostty.
#[cfg(feature = "demo-recorder")]
pub(crate) fn render_scene_pixels(
    app: &App,
    cells_w: i32,
    cells_h: i32,
    out_w: i32,
    out_h: i32,
) -> Option<Vec<u8>> {
    let battle = app.battle()?;
    let mut pixels = BattlePixels::new(cells_w, cells_h, out_w, out_h, Rgb::hex(0x241B38));
    let camera = BattleCamera::new(
        battle,
        pixels.world_w,
        pixels.world_h,
        pixels.scale_x,
        pixels.scale_y,
    );
    // Sample the terrain at full output resolution so captures have the
    // smooth native background shown by Kitty presentation, not chunky
    // cell-grid terrain blocks.
    let grid_w = out_w.max(1) as usize;
    let grid_h = out_h.max(1) as usize;
    draw_terrain_blocks(&mut pixels, &battle.map, &camera, grid_w, grid_h);
    draw_battle_layers(&mut pixels, battle, &camera);
    Some(pixels.to_rgb())
}

fn draw_battle_layered(
    battle: &Battle,
    cells_w: i32,
    cells_h: i32,
    scene_top: i32,
    out_w: i32,
    out_h: i32,
    graphics: &mut EngineGraphics,
) {
    let world_w = f64::from(cells_w.max(1));
    let world_h = f64::from((cells_h.max(1) * 2).max(2));
    let scale_x = f64::from(out_w.max(1)) / world_w;
    let scale_y = f64::from(out_h.max(1)) / world_h;
    let camera = BattleCamera::new(battle, world_w, world_h, scale_x, scale_y);
    let (grid_w, grid_h) = terrain_grid_size(cells_w, cells_h, out_w, out_h);
    let background_pixels =
        sample_terrain_rgb(&battle.map, &camera, world_w, world_h, grid_w, grid_h);
    let mut foreground = BattlePixels::new_transparent(cells_w, cells_h, out_w, out_h);
    draw_battle_layers(&mut foreground, battle, &camera);
    let background = SceneImage {
        x: 0,
        y: scene_top,
        cols: cells_w,
        rows: cells_h,
        width: grid_w as i32,
        height: grid_h as i32,
        pixels: background_pixels,
        has_alpha: false,
        upscale: false,
    };
    let overlay = SceneImage {
        x: 0,
        y: scene_top,
        cols: cells_w,
        rows: cells_h,
        width: out_w,
        height: out_h,
        pixels: foreground.into_rgba(),
        has_alpha: true,
        upscale: false,
    };
    graphics.queue_scene_layers(background, overlay);
}

fn draw_battle_layers(pixels: &mut BattlePixels, battle: &Battle, camera: &BattleCamera) {
    draw_biome_decor(pixels, &battle.map, camera);
    draw_move_target(pixels, battle, camera);
    for pickup in &battle.pickups {
        draw_pickup(pixels, pickup, camera);
    }
    for enemy in &battle.enemies {
        draw_enemy(pixels, enemy, camera, battle.time);
    }
    for projectile in &battle.projectiles {
        draw_projectile(pixels, projectile, camera);
    }
    draw_player(pixels, battle, camera);
    for particle in &battle.particles {
        draw_particle(pixels, particle, camera);
    }
}

/// A battle surface that stores RGBA output pixels while drawing in square
/// world units. Solid pixels are written opaque; translucent effects composite
/// with source-over alpha for layered transparent foregrounds.
struct BattlePixels {
    width: i32,
    height: i32,
    world_w: f64,
    world_h: f64,
    scale_x: f64,
    scale_y: f64,
    pixels: Vec<u8>,
}

impl BattlePixels {
    fn new(cells_w: i32, cells_h: i32, out_w: i32, out_h: i32, fill: Rgb) -> Self {
        let mut pixels = Self::surface(cells_w, cells_h, out_w, out_h);
        let rgba = [fill.r, fill.g, fill.b, 255];
        for pixel in pixels.pixels.as_chunks_mut::<4>().0 {
            pixel.copy_from_slice(&rgba);
        }
        pixels
    }

    fn new_transparent(cells_w: i32, cells_h: i32, out_w: i32, out_h: i32) -> Self {
        Self::surface(cells_w, cells_h, out_w, out_h)
    }

    fn surface(cells_w: i32, cells_h: i32, out_w: i32, out_h: i32) -> Self {
        let world_w = f64::from(cells_w.max(1));
        let world_h = f64::from((cells_h.max(1) * 2).max(2));
        let width = out_w.max(1);
        let height = out_h.max(1);
        Self {
            width,
            height,
            world_w,
            world_h,
            scale_x: f64::from(width) / world_w,
            scale_y: f64::from(height) / world_h,
            pixels: vec![0u8; (width as usize) * (height as usize) * 4],
        }
    }

    fn to_rgb(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity((self.width as usize) * (self.height as usize) * 3);
        for pixel in self.pixels.as_chunks::<4>().0 {
            out.extend_from_slice(&pixel[..3]);
        }
        out
    }

    fn into_rgba(self) -> Vec<u8> {
        self.pixels
    }

    fn as_rgba(&self) -> &[u8] {
        &self.pixels
    }

    fn get(&self, x: i32, y: i32) -> Option<Rgb> {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return None;
        }
        let index = ((y * self.width + x) as usize) * 4;
        Some(Rgb::new(
            self.pixels[index],
            self.pixels[index + 1],
            self.pixels[index + 2],
        ))
    }

    fn bounds(&self, x: f64, y: f64, w: f64, h: f64) -> (i32, i32, i32, i32) {
        (
            (x * self.scale_x).round() as i32,
            (y * self.scale_y).round() as i32,
            ((x + w) * self.scale_x).round() as i32,
            ((y + h) * self.scale_y).round() as i32,
        )
    }

    fn fill_block(&mut self, x: f64, y: f64, color: Rgb) {
        self.fill_blocks(x, y, 1.0, 1.0, color);
    }

    fn fill_blocks(&mut self, x: f64, y: f64, w: f64, h: f64, color: Rgb) {
        let (x0, y0, x1, y1) = self.bounds(x, y, w, h);
        self.fill_pixels(x0, y0, x1, y1, color);
    }

    fn blend_blocks(&mut self, x: f64, y: f64, w: f64, h: f64, color: Rgb, amount: f64) {
        let (x0, y0, x1, y1) = self.bounds(x, y, w, h);
        self.blend_pixels(x0, y0, x1, y1, color, amount);
    }

    fn blend_block(&mut self, x: f64, y: f64, color: Rgb, amount: f64) {
        let (x0, y0, x1, y1) = self.bounds(x, y, 1.0, 1.0);
        self.blend_pixels(x0, y0, x1, y1, color, amount);
    }

    fn fill_pixels(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, color: Rgb) {
        let x0 = x0.clamp(0, self.width);
        let y0 = y0.clamp(0, self.height);
        let x1 = x1.clamp(0, self.width);
        let y1 = y1.clamp(0, self.height);
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let rgba = [color.r, color.g, color.b, 255];
        let width = self.width as usize;
        let span = (x1 - x0) as usize * 4;
        for y in y0..y1 {
            let start = (y as usize * width + x0 as usize) * 4;
            for pixel in self.pixels[start..start + span].as_chunks_mut::<4>().0 {
                pixel.copy_from_slice(&rgba);
            }
        }
    }

    fn blend_pixels(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, color: Rgb, amount: f64) {
        let x0 = x0.clamp(0, self.width);
        let y0 = y0.clamp(0, self.height);
        let x1 = x1.clamp(0, self.width);
        let y1 = y1.clamp(0, self.height);
        for y in y0..y1 {
            for x in x0..x1 {
                self.blend_pixel(x, y, color, amount);
            }
        }
    }

    fn blend_pixel(&mut self, x: i32, y: i32, color: Rgb, amount: f64) {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return;
        }
        let amount = amount.clamp(0.0, 1.0);
        if amount <= 0.0 {
            return;
        }
        let index = ((y * self.width + x) as usize) * 4;
        let dst = [
            self.pixels[index],
            self.pixels[index + 1],
            self.pixels[index + 2],
            self.pixels[index + 3],
        ];
        let da = f64::from(dst[3]) / 255.0;
        let out_a = amount + da * (1.0 - amount);
        if out_a <= 0.0 {
            return;
        }
        let inv = 1.0 / out_a;
        let mix = |src: u8, dst: u8| -> u8 {
            ((f64::from(src) * amount + f64::from(dst) * da * (1.0 - amount)) * inv)
                .round()
                .clamp(0.0, 255.0) as u8
        };
        self.pixels[index] = mix(color.r, dst[0]);
        self.pixels[index + 1] = mix(color.g, dst[1]);
        self.pixels[index + 2] = mix(color.b, dst[2]);
        self.pixels[index + 3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
    }

    fn ellipse_blend(&mut self, cx: f64, cy: f64, rx: f64, ry: f64, color: Rgb, amount: f64) {
        let rx = rx * self.scale_x;
        let ry = ry * self.scale_y;
        if rx <= 0.0 || ry <= 0.0 {
            return;
        }
        let cx = (cx * self.scale_x).round() as i32;
        let cy = (cy * self.scale_y).round() as i32;
        let rx_i = rx.ceil() as i32;
        let ry_i = ry.ceil() as i32;
        for dy in -ry_i..=ry_i {
            let ny = f64::from(dy) / ry;
            for dx in -rx_i..=rx_i {
                let nx = f64::from(dx) / rx;
                if nx * nx + ny * ny <= 1.0 {
                    self.blend_pixel(cx + dx, cy + dy, color, amount);
                }
            }
        }
    }

    fn sparkle(&mut self, cx: f64, cy: f64, color: Rgb, size: i32, amount: f64) {
        let cx_px = (cx * self.scale_x).round() as i32;
        let cy_px = (cy * self.scale_y).round() as i32;
        let rx = (f64::from(size) * self.scale_x).round() as i32;
        let ry = (f64::from(size) * self.scale_y).round() as i32;
        for offset in -rx..=rx {
            let falloff = 1.0 - f64::from(offset.abs()) / f64::from(rx + 1);
            self.blend_pixel(cx_px + offset, cy_px, color, amount * falloff);
        }
        for offset in -ry..=ry {
            let falloff = 1.0 - f64::from(offset.abs()) / f64::from(ry + 1);
            self.blend_pixel(cx_px, cy_px + offset, color, amount * falloff);
        }
    }

    fn blit_mono(&self, canvas: &mut Canvas, ox: i32, oy: i32, mode: PixelMode) {
        const RAMP: [char; 8] = [' ', ' ', '.', ':', '+', '*', '#', '@'];
        let scale = mode.horizontal_scale();
        let cols = self.width / scale;
        let rows = (self.height + 1) / 2;
        for cell_y in 0..rows {
            for x in 0..cols {
                let mut total = 0.0;
                for sy in 0..2 {
                    for sx in 0..scale {
                        let pixel = self
                            .get(x * scale + sx, cell_y * 2 + sy)
                            .unwrap_or(Rgb::new(0, 0, 0));
                        total += pixel.luminance();
                    }
                }
                let brightness = total / (2.0 * f64::from(scale));
                let index = ((brightness - 0.2).max(0.0) / 0.8 * 7.0).round() as usize;
                canvas.put(
                    ox + x,
                    oy + cell_y,
                    RAMP[index.min(RAMP.len() - 1)],
                    C::Reset,
                );
            }
        }
    }
}

/// Fractional camera shared by every Battle layer. The scroll offset is
/// quantized to the output pixel grid, so sprites and background stay in
/// lockstep while opaque sprites move smoothly at native image resolution.
struct BattleCamera {
    left: f64,
    top: f64,
}

impl BattleCamera {
    fn new(battle: &Battle, world_w: f64, world_h: f64, scale_x: f64, scale_y: f64) -> Self {
        let left = (battle.player_x - world_w / 2.0) * scale_x;
        let top = (battle.player_y - world_h / 2.0) * scale_y;
        Self {
            left: left.round() / scale_x,
            top: top.round() / scale_y,
        }
    }

    fn screen(&self, world_x: f64, world_y: f64) -> (f64, f64) {
        (world_x - self.left, world_y - self.top)
    }

    fn left(&self) -> f64 {
        self.left
    }

    fn top(&self) -> f64 {
        self.top
    }
}

fn blend_px(pixels: &mut PixelCanvas, x: i32, y: i32, color: Rgb, amount: f64) {
    let hx = pixels.horizontal_scale();
    pixels.blend_rect(x, y, hx, 1, color, amount);
}

fn draw_move_target(pixels: &mut BattlePixels, battle: &Battle, camera: &BattleCamera) {
    let Some((target_x, target_y)) = battle.move_target else {
        return;
    };
    if battle.finished() {
        return;
    }
    let (px, py) = camera.screen(target_x, target_y);
    let pulse = 0.5 + 0.5 * (battle.time * 7.0).sin();
    let radius = 3.0 + pulse * 1.5;
    let alpha = 0.45 + 0.4 * pulse;
    for step in 0..16 {
        let angle = f64::from(step) / 16.0 * std::f64::consts::TAU;
        let x = px + angle.cos() * radius;
        let y = py + angle.sin() * radius;
        pixels.blend_block(x, y, GOLD, alpha);
    }
    pixels.fill_block(px - 1.0, py, GOLD);
    pixels.fill_block(px + 1.0, py, GOLD);
    pixels.fill_block(px, py - 1.0, GOLD);
    pixels.fill_block(px, py + 1.0, GOLD);
    pixels.blend_block(px, py, WHITE, 0.7 + 0.3 * pulse);
}

const TERRAIN_MAX_SAMPLES_X: i32 = 192;
const TERRAIN_MAX_SAMPLES_Y: i32 = 96;

fn terrain_grid_size(cells_w: i32, cells_h: i32, out_w: i32, out_h: i32) -> (usize, usize) {
    let grid_w = out_w
        .min(cells_w.max(1) * 2)
        .clamp(1, TERRAIN_MAX_SAMPLES_X) as usize;
    let grid_h = out_h
        .min(cells_h.max(1) * 2)
        .clamp(1, TERRAIN_MAX_SAMPLES_Y) as usize;
    (grid_w, grid_h)
}

fn sample_terrain_rgb(
    map: &BiomeMap,
    camera: &BattleCamera,
    world_w: f64,
    world_h: f64,
    grid_w: usize,
    grid_h: usize,
) -> Vec<u8> {
    let sample_w = world_w / grid_w as f64;
    let sample_h = world_h / grid_h as f64;
    let mut out = Vec::with_capacity(grid_w * grid_h * 3);
    for gy in 0..grid_h {
        let world_y = camera.top() + (gy as f64 + 0.5) * sample_h;
        for gx in 0..grid_w {
            let world_x = camera.left() + (gx as f64 + 0.5) * sample_w;
            let color = map.color_at_f64(world_x, world_y);
            out.extend_from_slice(&color);
        }
    }
    out
}

fn draw_terrain_blocks(
    pixels: &mut BattlePixels,
    map: &BiomeMap,
    camera: &BattleCamera,
    grid_w: usize,
    grid_h: usize,
) {
    let colors = sample_terrain_rgb(map, camera, pixels.world_w, pixels.world_h, grid_w, grid_h);
    let width = pixels.width;
    let height = pixels.height;
    for gy in 0..grid_h {
        let y0 = gy * height as usize / grid_h;
        let y1 = (gy + 1) * height as usize / grid_h;
        for gx in 0..grid_w {
            let x0 = gx * width as usize / grid_w;
            let x1 = (gx + 1) * width as usize / grid_w;
            let index = (gy * grid_w + gx) * 3;
            let color = Rgb::new(colors[index], colors[index + 1], colors[index + 2]);
            pixels.fill_pixels(x0 as i32, y0 as i32, x1 as i32, y1 as i32, color);
        }
    }
}

fn draw_biome_decor(pixels: &mut BattlePixels, map: &BiomeMap, camera: &BattleCamera) {
    const GRID_X: f64 = 11.0;
    const GRID_Y: f64 = 9.0;
    const MARGIN: f64 = 4.0;
    let world_w = pixels.world_w;
    let world_h = pixels.world_h;
    let left = camera.left();
    let top = camera.top();
    let gx0 = ((left / GRID_X).floor() as i32) - 1;
    let gy0 = ((top / GRID_Y).floor() as i32) - 1;
    let gx1 = (((left + world_w) / GRID_X).ceil() as i32) + 1;
    let gy1 = (((top + world_h) / GRID_Y).ceil() as i32) + 1;
    for gy in gy0..=gy1 {
        for gx in gx0..=gx1 {
            let h = hash2(gx, gy);
            if h.is_multiple_of(5) {
                continue;
            }
            let jx = f64::from(h & 7) / 7.0;
            let jy = f64::from((h >> 3) & 7) / 7.0;
            let wx = (f64::from(gx) + jx) * GRID_X;
            let wy = (f64::from(gy) + jy) * GRID_Y;
            let (sx, sy) = camera.screen(wx, wy);
            if sx < -MARGIN || sy < -MARGIN || sx > world_w + MARGIN {
                continue;
            }
            if sy > world_h + MARGIN {
                continue;
            }
            let biome = map.biome_at(wx, wy);
            let (_, shade, accent) = biome.palette();
            let accent = Rgb::new(accent[0], accent[1], accent[2]);
            let shade = Rgb::new(shade[0], shade[1], shade[2]);
            match biome {
                Biome::Meadow | Biome::Forest | Biome::Autumn => {
                    if h.is_multiple_of(3) {
                        pixels.fill_block(sx, sy, Rgb::hex(0xFFF6D8));
                        pixels.fill_block(sx + 1.0, sy, accent);
                        pixels.fill_block(sx - 1.0, sy, accent);
                        pixels.fill_block(sx, sy + 1.0, accent);
                        pixels.fill_block(sx, sy - 1.0, accent);
                    } else {
                        pixels.fill_block(sx, sy, shade);
                        pixels.fill_block(sx + 1.0, sy - 1.0, shade);
                        pixels.fill_block(sx - 1.0, sy + 1.0, shade);
                    }
                }
                Biome::Beach | Biome::Desert => {
                    pixels.fill_block(sx, sy, accent);
                    pixels.fill_block(sx + 1.0, sy, Rgb::hex(0xFFFDF8));
                    pixels.fill_block(sx - 1.0, sy + 1.0, shade);
                }
                Biome::Snow => {
                    pixels.fill_block(sx, sy, Rgb::hex(0xFFFDF8));
                    pixels.fill_block(sx + 1.0, sy, accent);
                    pixels.fill_block(sx - 1.0, sy, accent);
                    pixels.fill_block(sx, sy + 1.0, accent);
                    pixels.fill_block(sx, sy - 1.0, accent);
                }
                Biome::Swamp => {
                    pixels.fill_block(sx, sy, shade.shade(0.85));
                    pixels.fill_block(sx + 1.0, sy, shade.shade(0.85));
                    pixels.fill_block(sx, sy - 1.0, accent);
                }
                Biome::Crystal => {
                    pixels.fill_block(sx, sy, accent);
                    pixels.fill_block(sx + 1.0, sy, accent);
                    pixels.fill_block(sx - 1.0, sy, accent);
                    pixels.fill_block(sx, sy - 1.0, Rgb::hex(0xFFFDF8));
                    pixels.fill_block(sx, sy + 1.0, accent);
                }
            }
        }
    }
}

fn draw_item_icon(
    pixels: &mut BattlePixels,
    appearance: &Appearance,
    kind: ItemKind,
    cx: f64,
    cy: f64,
    size: i32,
    scale: i32,
) {
    let size = size.clamp(3, 9);
    let block = f64::from(scale);
    let width = f64::from(size) * block;
    let left = cx - width / 2.0;
    let top = cy - width / 2.0;
    let art = item_art::bitmap(appearance, kind, size);
    for (index, pixel) in art.into_iter().enumerate() {
        let Some(color) = pixel else {
            continue;
        };
        let x = left + (index as i32 % size) as f64 * block;
        let y = top + (index as i32 / size) as f64 * block;
        pixels.fill_blocks(x, y, block, block, color);
    }
}

struct BattleSprite<'a> {
    pixels: &'a mut BattlePixels,
    ox: f64,
    oy: f64,
    unit: f64,
}

impl SpriteSurface for BattleSprite<'_> {
    fn fill_rect(&mut self, x: f64, y: f64, w: f64, h: f64, color: Rgb) {
        self.pixels.fill_blocks(
            self.ox + x * self.unit,
            self.oy + y * self.unit,
            w * self.unit,
            h * self.unit,
            color,
        );
    }

    fn blend_rect(&mut self, x: f64, y: f64, w: f64, h: f64, color: Rgb, alpha: f64) {
        self.pixels.blend_blocks(
            self.ox + x * self.unit,
            self.oy + y * self.unit,
            w * self.unit,
            h * self.unit,
            color,
            alpha,
        );
    }

    fn fill_ellipse(&mut self, cx: f64, cy: f64, rx: f64, ry: f64, color: Rgb) {
        self.blend_ellipse(cx, cy, rx, ry, color, 1.0);
    }

    fn blend_ellipse(&mut self, cx: f64, cy: f64, rx: f64, ry: f64, color: Rgb, alpha: f64) {
        self.pixels.ellipse_blend(
            self.ox + cx * self.unit,
            self.oy + cy * self.unit,
            rx * self.unit,
            ry * self.unit,
            color,
            alpha,
        );
    }

    fn point(&mut self, x: f64, y: f64, size: f64, color: Rgb) {
        self.fill_rect(x - size * 0.5, y - size * 0.5, size, size, color);
    }
}

fn draw_player(pixels: &mut BattlePixels, battle: &Battle, camera: &BattleCamera) {
    if battle.player_invuln > 0.0 && (battle.time * 20.0).fract() < 0.5 {
        return;
    }
    let (px, py) = camera.screen(battle.player_x, battle.player_y);
    let look = hero_look(battle.character_palette);
    let flash = if battle.player_hit_flash > 0.0 {
        0.65
    } else {
        0.0
    };
    if pixels.scale_x >= 4.0 && pixels.scale_y >= 4.0 {
        let mut sprite = BattleSprite {
            pixels,
            ox: px,
            oy: py - 0.4,
            unit: 0.31,
        };
        enemy_art::draw_hero(&mut sprite, look, battle.time, flash);
    } else {
        draw_compact_hero(pixels, px, py, look, flash);
    }
    for (slot, worn) in battle.worn.iter().enumerate() {
        let Some((appearance, kind)) = worn else {
            continue;
        };
        match slot {
            1 => draw_item_icon(pixels, appearance, *kind, px, py - 8.2, 5, 1),
            2 => draw_item_icon(pixels, appearance, *kind, px + 8.0, py - 1.0, 5, 1),
            _ => {}
        }
    }
    let equipped: Vec<_> = battle
        .weapons
        .iter()
        .filter(|weapon| weapon.slot != usize::MAX)
        .collect();
    for (index, weapon) in equipped.iter().enumerate() {
        let angle = battle.time * 1.35
            + index as f64 * std::f64::consts::TAU / equipped.len().max(1) as f64;
        let wx = px + angle.cos() * 9.5;
        let wy = py + angle.sin() * 7.5;
        draw_item_icon(pixels, &weapon.appearance, ItemKind::Weapon, wx, wy, 5, 1);
    }
    if battle.swing_timer > 0.0 {
        let fade = (battle.swing_timer / 0.16).clamp(0.0, 1.0);
        for step in 0..10 {
            let angle = std::f64::consts::TAU * step as f64 / 10.0 + battle.time * 9.0;
            let x = px + angle.cos() * 7.0;
            let y = py + angle.sin() * 7.0;
            pixels.blend_block(x, y, GOLD, fade * 0.9);
        }
    }
}

fn draw_compact_hero(pixels: &mut BattlePixels, px: f64, py: f64, look: HeroLook, flash: f64) {
    const MASK: [&str; 7] = [
        "..a.a..", ".obbbbo", "obbbbbo", "obebebo", "ocbbbco", ".obbbbo", "..oooo.",
    ];
    let left = px - 3.0;
    let top = py - 3.0;
    for (row, line) in MASK.iter().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            let color = match ch {
                'o' | 'e' => super::hero_art::OUTLINE,
                'a' => look.hair,
                'b' => look.body,
                'c' => look.accent,
                _ => continue,
            };
            pixels.fill_blocks(
                left + col as f64,
                top + row as f64,
                1.0,
                1.0,
                color.lerp(WHITE, flash),
            );
        }
    }
}

fn draw_enemy(pixels: &mut BattlePixels, enemy: &Enemy, camera: &BattleCamera, time: f64) {
    let (px, py) = camera.screen(enemy.x, enemy.y);
    let rank = EnemyRank::new(enemy.elite, enemy.boss);
    let scale = match rank {
        EnemyRank::Normal => 1.0,
        EnemyRank::Elite => 1.18,
        EnemyRank::Boss => 1.58,
    };
    let flash = if enemy.hit_flash > 0.0 { 0.7 } else { 0.0 };
    let mut sprite = BattleSprite {
        pixels,
        ox: px,
        oy: py,
        unit: 0.27 * scale,
    };
    enemy_art::draw_enemy(&mut sprite, enemy.kind, rank, time, enemy.phase, flash);
    if enemy.hp < enemy.max_hp || enemy.boss || enemy.elite {
        let total = if enemy.boss {
            9
        } else if enemy.elite {
            7
        } else {
            5
        };
        let filled = ((enemy.hp / enemy.max_hp).clamp(0.0, 1.0) * f64::from(total)).ceil() as i32;
        let bar_w = 0.62;
        let start_x = px - total as f64 * bar_w / 2.0;
        let bar_y = py
            - match rank {
                EnemyRank::Normal => 3.4,
                EnemyRank::Elite => 4.0,
                EnemyRank::Boss => 5.6,
            };
        for index in 0..total {
            let color = if index < filled {
                if rank != EnemyRank::Normal {
                    Rgb::hex(0xFFC857)
                } else {
                    Rgb::hex(0xFF8FA8)
                }
            } else {
                Rgb::hex(0x4A3B5C)
            };
            pixels.fill_blocks(
                start_x + index as f64 * bar_w,
                bar_y,
                bar_w * 0.86,
                0.55,
                color,
            );
        }
    }
}

fn draw_projectile(pixels: &mut BattlePixels, projectile: &Projectile, camera: &BattleCamera) {
    let (px, py) = camera.screen(projectile.x, projectile.y);
    let color = if projectile.crit {
        Rgb::hex(0xFFF1A8)
    } else {
        item_art::color(projectile.color_seed)
    };
    pixels.fill_block(px, py, color);
    pixels.blend_block(px + 1.0, py, color, 0.7);
    pixels.blend_block(px, py + 1.0, color, 0.6);
    pixels.blend_block(px - 1.0, py, color, 0.35);
    pixels.sparkle(px, py, color, 1, 0.35);
}

fn draw_pickup(pixels: &mut BattlePixels, pickup: &Pickup, camera: &BattleCamera) {
    let (px, py) = camera.screen(pickup.x, pickup.y);
    match pickup.kind {
        PickupKind::Heart => {
            const HEART: [&str; 4] = [".o.o.", "opppo", ".opo.", "..o.."];
            let outline = Rgb::hex(0x7A2D4A);
            for (row, line) in HEART.iter().enumerate() {
                for (col, ch) in line.chars().enumerate() {
                    let color = match ch {
                        'o' => outline,
                        'p' => PINK,
                        _ => continue,
                    };
                    pixels.fill_blocks(
                        px - 2.0 + col as f64,
                        py - 2.0 + row as f64,
                        1.0,
                        1.0,
                        color,
                    );
                }
            }
        }
        PickupKind::Xp(value) => {
            let color = match value {
                0..=1 => Rgb::hex(0x8FE3D1),
                2..=3 => Rgb::hex(0x8FD8FF),
                4..=8 => Rgb::hex(0xC7B0FF),
                _ => Rgb::hex(0xFFD86B),
            };
            let big = value >= 8;
            pixels.sparkle(px, py, color, if big { 2 } else { 1 }, 0.55);
            pixels.fill_block(px, py, color);
            pixels.blend_block(px, py - 1.0, WHITE, 0.8);
            if big {
                pixels.fill_block(px - 1.0, py, color);
                pixels.fill_block(px + 1.0, py, color);
                pixels.fill_block(px, py + 1.0, color);
            }
        }
    }
}

fn draw_particle(pixels: &mut BattlePixels, particle: &Particle, camera: &BattleCamera) {
    if particle.max_life <= 0.0 {
        return;
    }
    let alpha = (particle.life / particle.max_life).clamp(0.0, 1.0);
    let color = match particle.kind {
        ParticleKind::Hit => WHITE,
        ParticleKind::Crit => GOLD,
        ParticleKind::Death => PINK,
        ParticleKind::Heal => MINT,
        ParticleKind::Slash => GOLD,
    };
    let (px, py) = camera.screen(particle.x, particle.y);
    pixels.blend_block(px, py, color, alpha);
}

fn draw_hud(canvas: &mut Canvas, battle: &Battle) {
    let w = canvas.width();
    canvas.fill_rect(0, 0, w, 1, ' ', BAR_INK, BAR_BG);
    let clock = format_duration(battle.time);
    let right = if w >= 88 {
        format!(
            "♥{:.0}/{:.0}  Lv{}  {}  Kills {}",
            battle.hp, battle.max_hp, battle.level, clock, battle.kills
        )
    } else if w >= 64 {
        format!(
            "♥{:.0}/{:.0} Lv{} {} K{}",
            battle.hp, battle.max_hp, battle.level, clock, battle.kills
        )
    } else {
        format!(
            "♥{:.0}/{:.0} L{} {} K{}",
            battle.hp, battle.max_hp, battle.level, clock, battle.kills
        )
    };
    if let Some(boss) = battle.boss() {
        let title = boss_title(battle.wave);
        let label = if w >= 84 {
            format!("☠ {title} ")
        } else {
            "☠ Warden ".to_string()
        };
        let bar_w = if w >= 84 { 12 } else { 7 };
        let ratio = (boss.hp / boss.max_hp.max(1.0)).clamp(0.0, 1.0);
        let filled = ((ratio * f64::from(bar_w)).round() as i32).clamp(0, bar_w);
        canvas.text_on(1, 0, &label, BAR_GOLD, BAR_BG, true);
        let bar_x = 1 + label.chars().count() as i32;
        for offset in 0..bar_w {
            let (ch, color) = if offset < filled {
                ('█', BAR_GOLD)
            } else {
                ('░', BAR_MUTED)
            };
            canvas.paint(bar_x + offset, 0, ch, color, BAR_BG, false);
        }
        let pct = format!(" {:>3.0}% ", ratio * 100.0);
        let pct_x = bar_x + bar_w;
        canvas.text_on(pct_x, 0, &pct, BAR_INK, BAR_BG, true);
        let left_w = pct_x + pct.chars().count() as i32;
        let space = (w - 2 - left_w).max(0) as usize;
        if space >= 8 {
            let right = clipped(&right, space);
            let sx = (w - 1 - right.chars().count() as i32).max(left_w + 1);
            canvas.text_on(sx, 0, &right, BAR_INK, BAR_BG, true);
        }
        return;
    }
    let wave = format!("{}/{}", battle.wave_number(), WAVE_COUNT);
    let left = if w >= 92 {
        format!(
            "✦ DELVE {wave} · {} · {}",
            battle.wave_name(),
            battle.biome_name()
        )
    } else if w >= 72 {
        format!("✦ WAVE {wave} · {}", battle.wave_name())
    } else {
        format!("✦ DELVE {wave}")
    };
    canvas.text_on(1, 0, &left, BAR_GOLD, BAR_BG, true);
    let right = clipped(
        &right,
        (w - left.chars().count() as i32 - 4).max(8) as usize,
    );
    let sx = (w - 1 - right.chars().count() as i32).max(1);
    canvas.text_on(sx, 0, &right, BAR_INK, BAR_BG, true);
}

fn draw_battle_footer(canvas: &mut Canvas, battle: &Battle) {
    let w = canvas.width();
    let y = canvas.height() - 1;
    if battle.choices_open() {
        draw_footer_line(
            canvas,
            y,
            "Delve paused · choose a boon to continue",
            BAR_MUTED,
            false,
        );
        return;
    }
    if battle.banner_timer > 0.0 && !battle.banner_text.is_empty() {
        let text = format!("✦ {} ✦", battle.banner_text);
        let text = clipped(&text, (w - 2).max(1) as usize);
        canvas.fill_rect(0, y, w, 1, ' ', BAR_GOLD, BAR_BG_ALT);
        canvas.center_on(0, w, y, &text, BAR_GOLD, BAR_BG_ALT, true);
        return;
    }
    canvas.fill_rect(0, y, w, 1, ' ', BAR_MUTED, BAR_BG_ALT);
    let mut x = 1;
    let level = format!("Lv {} ", battle.level);
    canvas.text_on(x, y, &level, BAR_GOLD, BAR_BG_ALT, true);
    x += level.chars().count() as i32;
    let bar_width = if w >= 84 { 12 } else { 6 };
    let ratio = (f64::from(battle.xp) / f64::from(battle.xp_next.max(1))).clamp(0.0, 1.0);
    let filled = ((ratio * f64::from(bar_width)).round() as i32).clamp(0, bar_width);
    for offset in 0..bar_width {
        let (ch, color) = if offset < filled {
            ('█', BAR_GOLD)
        } else {
            ('░', BAR_MUTED)
        };
        canvas.paint(x + offset, y, ch, color, BAR_BG_ALT, false);
    }
    x += bar_width;
    let xp = format!(" {}/{} XP", battle.xp, battle.xp_next);
    canvas.text_on(x, y, &xp, BAR_MUTED, BAR_BG_ALT, false);
    x += xp.chars().count() as i32;
    let hint = if w >= 84 {
        "WASD / Arrows / Click move   Esc flee"
    } else if w >= 56 {
        "WASD/Click move · Esc flee"
    } else {
        "WASD/Click · Esc"
    };
    let hint_len = hint.chars().count() as i32;
    if x + 2 + hint_len < w {
        canvas.text_on(w - 1 - hint_len, y, hint, BAR_MUTED, BAR_BG_ALT, false);
    }
}

fn boon_accent(boon: Boon) -> C {
    match boon {
        Boon::Edge => rgb(0xFF8A8A),
        Boon::Fury => rgb(0xFFD166),
        Boon::Vitality => rgb(0x8FE3A8),
        Boon::Swiftness => rgb(0x7CC8FF),
        Boon::Keen => rgb(0xC4A2FF),
        Boon::Aegis => rgb(0xA9B8D8),
        Boon::Regen => rgb(0x8FE8C4),
        Boon::Greed => rgb(0xFFD166),
        Boon::Multishot => rgb(0xFF8FBF),
    }
}

fn draw_boon_overlay(canvas: &mut Canvas, battle: &Battle) {
    let w = canvas.width();
    let h = canvas.height();
    if w >= 78 && h >= 19 {
        draw_boon_wide(canvas, battle, w, h);
    } else {
        draw_boon_compact(canvas, battle, w, h);
    }
}

fn draw_boon_wide(canvas: &mut Canvas, battle: &Battle, w: i32, h: i32) {
    let box_w = (w - 8).clamp(72, 92);
    let box_h = 13.min(h - 2);
    let x = (w - box_w) / 2;
    let y = ((h - box_h) / 2).max(0);
    let panel_bg = rgb(0x120E26);
    draw_panel(canvas, x, y, box_w, box_h, panel_bg, BAR_GOLD);
    canvas.center_on(
        x + 1,
        box_w - 2,
        y + 1,
        &format!("✦  L E V E L   U P  ·  LEVEL {}  ✦", battle.level),
        BAR_GOLD,
        panel_bg,
        true,
    );
    canvas.center_on(
        x + 1,
        box_w - 2,
        y + 2,
        "Choose a Nightfall Boon",
        BAR_MUTED,
        panel_bg,
        false,
    );
    let inner_w = box_w - 4;
    let card_w = (inner_w - 2) / 3;
    let card_h = 7;
    let card_y = y + 4;
    for (index, boon) in battle.choices.iter().enumerate().take(3) {
        let cx = x + 2 + index as i32 * (card_w + 1);
        let selected = index == battle.choice_cursor;
        let accent = boon_accent(*boon);
        let bg = if selected {
            rgb(0x251C49)
        } else {
            rgb(0x17122E)
        };
        let edge = if selected { BAR_GOLD } else { rgb(0x3B306E) };
        draw_panel(canvas, cx, card_y, card_w, card_h, bg, edge);
        let key = format!(" {} ", index + 1);
        canvas.text_on(cx + 2, card_y + 1, "▸", accent, bg, true);
        canvas.fill_rect(
            cx + 4,
            card_y + 1,
            key.chars().count() as i32,
            1,
            ' ',
            BAR_BG,
            accent,
        );
        canvas.text_on(cx + 4, card_y + 1, &key, BAR_BG, accent, true);
        let tag = format!(" {} ", boon.tag());
        let tag_x = cx + card_w - 2 - tag.chars().count() as i32;
        canvas.fill_rect(
            tag_x,
            card_y + 1,
            tag.chars().count() as i32,
            1,
            ' ',
            BAR_BG,
            accent,
        );
        canvas.text_on(tag_x, card_y + 1, &tag, BAR_BG, accent, true);
        let title = clipped(boon.title(), (card_w - 4).max(1) as usize);
        canvas.text_on(
            cx + 2,
            card_y + 2,
            &title,
            if selected { BAR_GOLD } else { BAR_INK },
            bg,
            true,
        );
        let lines = wrap_words(boon.description(), (card_w - 4).max(1) as usize);
        for (line_index, line) in lines.iter().take(2).enumerate() {
            canvas.text_on(
                cx + 2,
                card_y + 4 + line_index as i32,
                line,
                if selected { BAR_INK } else { BAR_MUTED },
                bg,
                selected,
            );
        }
    }
    canvas.center_on(
        x + 1,
        box_w - 2,
        y + box_h - 2,
        "←/→ or 1-3 select   ·   Enter confirm",
        BAR_MUTED,
        panel_bg,
        false,
    );
}

fn draw_boon_compact(canvas: &mut Canvas, battle: &Battle, w: i32, h: i32) {
    let box_w = (w - 4).max(20);
    let box_h = 11.min(h - 2);
    if box_h < 8 {
        return;
    }
    let x = (w - box_w) / 2;
    let y = ((h - box_h) / 2).max(0);
    let panel_bg = rgb(0x120E26);
    draw_panel(canvas, x, y, box_w, box_h, panel_bg, BAR_GOLD);
    canvas.center_on(
        x + 1,
        box_w - 2,
        y + 1,
        &format!("✦ LEVEL UP · LEVEL {} ✦", battle.level),
        BAR_GOLD,
        panel_bg,
        true,
    );
    let inner_x = x + 2;
    let inner_w = box_w - 4;
    for (index, boon) in battle.choices.iter().enumerate().take(3) {
        let row_y = y + 3 + index as i32 * 2;
        let selected = index == battle.choice_cursor;
        let accent = boon_accent(*boon);
        let bg = if selected {
            rgb(0x251C49)
        } else {
            rgb(0x17122E)
        };
        canvas.fill_rect(inner_x, row_y, inner_w, 2, ' ', BAR_INK, bg);
        canvas.paint(
            inner_x,
            row_y,
            '▌',
            if selected { BAR_GOLD } else { accent },
            bg,
            true,
        );
        canvas.paint(
            inner_x,
            row_y + 1,
            '▌',
            if selected { BAR_GOLD } else { accent },
            bg,
            true,
        );
        let key = format!("{}.", index + 1);
        canvas.text_on(inner_x + 2, row_y, &key, accent, bg, true);
        let title = format!("{}  [{}]", boon.title(), boon.tag());
        canvas.text_on(
            inner_x + 5,
            row_y,
            &clipped(&title, (inner_w - 6).max(1) as usize),
            if selected { BAR_GOLD } else { BAR_INK },
            bg,
            true,
        );
        let desc = clipped(boon.description(), (inner_w - 6).max(1) as usize);
        canvas.text_on(inner_x + 5, row_y + 1, &desc, BAR_MUTED, bg, false);
    }
    if y + 9 < y + box_h - 1 {
        canvas.center_on(
            x + 1,
            box_w - 2,
            y + box_h - 2,
            "1-3 choose · Enter confirm",
            BAR_MUTED,
            panel_bg,
            false,
        );
    }
}

fn draw_result(canvas: &mut Canvas, app: &App, battle: &Battle, graphics: &mut EngineGraphics) {
    let w = canvas.width();
    let h = canvas.height();
    let scene_top = 1;
    let scene_rows = (h - 2).max(1);
    let victory = battle.state == BattleState::Victory;
    let loot = &app.battle_loot;
    let max_rarity = loot
        .iter()
        .map(|item| item.rarity)
        .max()
        .unwrap_or(Rarity::Common);
    let accent_rgb = item_art::rarity_color(max_rarity);
    let accent = accent_rgb.color();

    let box_width = (w - 4).clamp(44, 72);
    let inner_w = (box_width - 4).max(1) as usize;
    let compact = w < 64;
    let mut rows: Vec<(String, bool, C)> = Vec::new();
    let mut title = if victory {
        "DELVE VICTORY!".to_string()
    } else {
        "DELVE FAILED".to_string()
    };
    if !loot.is_empty() && max_rarity >= Rarity::Epic {
        let star = if max_rarity == Rarity::Legendary {
            "✦"
        } else {
            "★"
        };
        title = format!("{star} {title} {star}");
    }
    rows.push((title, true, if victory { rgb_green() } else { rgb_pink() }));
    rows.push((
        format!(
            "Wave {}/{} · {} · Lv {} · {} Kills · {} dmg",
            battle.wave_number(),
            WAVE_COUNT,
            format_duration(battle.time),
            battle.level,
            battle.kills,
            battle.damage_dealt.round()
        ),
        false,
        INK,
    ));
    if loot.is_empty() {
        let text = if victory && app.game().depot().item_count() >= DEPOT_SLOTS {
            "Depot is full! Discard gear to make room."
        } else if victory {
            "No loot found this time."
        } else {
            "No loot this run. Rest and try again."
        };
        rows.push((text.to_string(), false, INK));
    } else {
        if !compact {
            rows.push(("Found in the Delve:".to_string(), true, INK));
        }
        for item in loot {
            rows.push((
                format!(
                    "{} — {} {}",
                    item.name,
                    item.rarity.label(),
                    item.kind.label()
                ),
                false,
                rarity_text(item.rarity),
            ));
        }
    }
    if !app.battle_achievements.is_empty() {
        let names: Vec<&str> = app
            .battle_achievements
            .iter()
            .map(|achievement| achievement.title())
            .collect();
        rows.push((
            format!("Achievements: {}", names.join(", ")),
            true,
            rgb_gold(),
        ));
    }
    if !app.battle_unlocks.is_empty() {
        let names: Vec<&str> = app
            .battle_unlocks
            .iter()
            .map(|unlock| unlock.title())
            .collect();
        rows.push((format!("Unlocked: {}", names.join(", ")), true, rgb_green()));
    }
    if !compact {
        rows.push((
            "Gear added to your Depot. Press Enter/Esc.".to_string(),
            false,
            rgb_pink(),
        ));
    }
    let wrapped: Vec<(String, bool, C)> = rows
        .into_iter()
        .flat_map(|(text, bold, color)| {
            wrap_words(&text, inner_w)
                .into_iter()
                .map(move |line| (line, bold, color))
        })
        .collect();
    let panel_height = (wrapped.len() as i32 + 2).min((h - 4).max(5));
    let panel_x = (w - box_width) / 2;
    let panel_y = h - 1 - panel_height;
    let avail_px = ((panel_y - scene_top) * 2).max(0);
    let age = app.battle_result_age;

    let mode = graphics.mode();
    let mut pixels = PixelCanvas::for_cells(mode, w, scene_rows, Rgb::hex(0x130F26));
    let pixel_w = pixels.width();
    let pixel_h = pixels.height();
    let hscale = pixels.horizontal_scale();
    draw_celebration_background(&mut pixels, pixel_w, pixel_h, age, accent_rgb);
    if !loot.is_empty() && avail_px >= 8 {
        let icon_scale = if avail_px >= 20 && panel_height <= 9 {
            2
        } else {
            1
        };
        let count = loot.len() as f64;
        let spacing = if loot.len() <= 1 {
            0
        } else {
            ((w as f64).min(96.0) * 0.34).round() as i32 * hscale
        };
        let base_cx = pixel_w / 2;
        let icon_px = 9 * icon_scale;
        let rest_cy = (avail_px / 2)
            .max(icon_px / 2 + 1)
            .min((avail_px - icon_px / 2 - 1).max(icon_px / 2 + 1));
        for (index, item) in loot.iter().enumerate() {
            let cx = base_cx
                + ((index as f64 - (count - 1.0) * 0.5) * f64::from(spacing)).round() as i32;
            let delay = index as f64 * 0.18;
            let drop_time = 0.65;
            let t = ((age - delay) / drop_time).clamp(0.0, 1.0);
            let eased = 1.0 - (1.0 - t).powi(3);
            let mut cy_f = -(icon_px as f64) + (rest_cy as f64 + icon_px as f64) * eased;
            if t >= 1.0 {
                let since = (age - delay - drop_time).max(0.0);
                cy_f = rest_cy as f64 - (since * 9.0).sin() * 2.4 * (-since * 5.0).exp();
            }
            let cy = cy_f.round() as i32;
            draw_loot_beam(&mut pixels, &item.rarity, cx, cy, icon_px, age, index);
            if t >= 1.0 {
                draw_landing_shockwave(
                    &mut pixels,
                    cx,
                    rest_cy,
                    icon_px,
                    item.rarity,
                    age - delay - drop_time,
                );
            }
            item_art::draw_icon_centered(
                &mut pixels,
                &item.appearance,
                item.kind,
                cx,
                cy,
                9,
                icon_scale,
            );
            draw_item_sparkles(&mut pixels, cx, cy, icon_px, item.rarity, age, index);
        }
    }
    draw_celebration_particles(&mut pixels, pixel_w, pixel_h, age, max_rarity, loot.len());
    graphics.render_2d(w, scene_rows, &pixels.to_rgba());
    graphics.blit(canvas, 0, scene_top);

    draw_panel(
        canvas,
        panel_x,
        panel_y,
        box_width,
        panel_height,
        PAPER,
        accent,
    );
    for (row, (text, bold, fg)) in (panel_y + 1..).zip(wrapped) {
        if row >= panel_y + panel_height - 1 {
            break;
        }
        let clipped_text = clipped(&text, inner_w);
        canvas.text_on(panel_x + 2, row, &clipped_text, fg, PAPER, bold);
    }
}

fn draw_celebration_background(
    pixels: &mut PixelCanvas,
    width: i32,
    height: i32,
    age: f64,
    accent: Rgb,
) {
    let hx = pixels.horizontal_scale();
    let top = Rgb::hex(0x130F26);
    let bottom = Rgb::hex(0x251A3F);
    for y in 0..height {
        let t = f64::from(y) / f64::from(height.max(1) - 1);
        pixels.fill_rect(0, y, width, 1, top.lerp(bottom, t));
    }
    pixels.ellipse_blend(
        width / 2,
        height / 2,
        (width / 3).max(10),
        (height / 2).max(6),
        accent,
        0.07,
    );
    let stars = (width / (3 * hx)).max(10);
    for index in 0..stars {
        let x = (hash2(index, 801) % width.max(1) as u32) as i32;
        let y = (hash2(index, 809) % height.max(1) as u32) as i32;
        let phase = f64::from(hash2(index, 811) % 1000) / 1000.0 * std::f64::consts::TAU;
        let twinkle = 0.5 + 0.5 * (age * 2.4 + phase).sin();
        blend_px(pixels, x, y, Rgb::hex(0xFFF6D8), 0.12 + 0.30 * twinkle);
    }
}

fn draw_loot_beam(
    pixels: &mut PixelCanvas,
    rarity: &Rarity,
    cx: i32,
    cy: i32,
    icon_px: i32,
    age: f64,
    index: usize,
) {
    let hx = pixels.horizontal_scale();
    let hxf = f64::from(hx);
    let color = item_art::rarity_color(*rarity);
    let width = match rarity {
        Rarity::Common => 3,
        Rarity::Rare => 5,
        Rarity::Epic => 8,
        Rarity::Legendary => 11,
    } * hx;
    let pulse = 0.5 + 0.5 * (age * 4.2 + index as f64 * 1.7).sin();
    let height = pixels.height();
    pixels.blend_rect(cx - width / 2, 0, width, height, color, 0.10 + 0.14 * pulse);
    pixels.blend_rect(cx - hx, 0, 2 * hx, height, WHITE, 0.05 + 0.08 * pulse);
    pixels.circle_blend(cx, cy, icon_px / 2 + 4, color, 0.16 + 0.10 * pulse);
    if matches!(rarity, Rarity::Epic | Rarity::Legendary) {
        let rays = if *rarity == Rarity::Legendary { 12 } else { 8 };
        let ray_len = if *rarity == Rarity::Legendary { 16 } else { 11 };
        for ray in 0..rays {
            let angle = age * 1.5 + ray as f64 * std::f64::consts::TAU / rays as f64;
            let ray_color = if *rarity == Rarity::Legendary && ray % 2 == 0 {
                item_art::color((ray as u8 + (age * 4.0) as u8) % 16)
            } else {
                color
            };
            for step in 0..ray_len {
                let dist = icon_px as f64 * 0.55 + f64::from(step);
                let x = cx + (angle.cos() * dist * hxf).round() as i32;
                let y = cy + (angle.sin() * dist * 0.72).round() as i32;
                let alpha = (1.0 - f64::from(step) / f64::from(ray_len)) * (0.45 + 0.35 * pulse);
                blend_px(pixels, x, y, ray_color, alpha);
            }
        }
    }
}

fn draw_landing_shockwave(
    pixels: &mut PixelCanvas,
    cx: i32,
    cy: i32,
    icon_px: i32,
    rarity: Rarity,
    since: f64,
) {
    if !(0.0..0.65).contains(&since) {
        return;
    }
    let hx = pixels.horizontal_scale();
    let hxf = f64::from(hx);
    let progress = since / 0.65;
    let radius = icon_px / 2 + 3 + (progress * 20.0) as i32;
    let color = if rarity == Rarity::Legendary {
        Rgb::hex(0xFFF1A8)
    } else {
        item_art::rarity_color(rarity)
    };
    let alpha = (1.0 - progress) * 0.9;
    let steps = 28;
    for step in 0..steps {
        let angle = f64::from(step) / f64::from(steps) * std::f64::consts::TAU;
        let x = cx + (angle.cos() * f64::from(radius) * hxf).round() as i32;
        let y = cy + (angle.sin() * f64::from(radius) * 0.72).round() as i32;
        blend_px(pixels, x, y, color, alpha);
        if matches!(rarity, Rarity::Epic | Rarity::Legendary) {
            blend_px(pixels, x + hx, y, color, alpha * 0.5);
        }
    }
    if since < 0.12 {
        pixels.blend_rect(
            cx - icon_px * hx,
            cy - icon_px / 2,
            icon_px * 2 * hx,
            icon_px,
            WHITE,
            0.22 * (1.0 - since / 0.12),
        );
    }
}

fn draw_item_sparkles(
    pixels: &mut PixelCanvas,
    cx: i32,
    cy: i32,
    icon_px: i32,
    rarity: Rarity,
    age: f64,
    index: usize,
) {
    let hx = f64::from(pixels.horizontal_scale());
    let count = match rarity {
        Rarity::Common => 2,
        Rarity::Rare => 4,
        Rarity::Epic => 7,
        Rarity::Legendary => 12,
    };
    let color = item_art::rarity_color(rarity);
    for spark in 0..count {
        let phase = age * 1.6 + spark as f64 * 1.7 + index as f64;
        let radius = f64::from(icon_px) * 0.55 + 2.0 + f64::from((spark % 3) as u8) * 2.5;
        let x = cx + (phase.cos() * radius * hx).round() as i32;
        let y = cy + (phase.sin() * radius * 0.72).round() as i32;
        let twinkle = 0.5 + 0.5 * (age * 5.0 + spark as f64 * 2.1).sin();
        let sparkle_color = if rarity == Rarity::Legendary && spark % 3 == 0 {
            Rgb::hex(0xFFFDF8)
        } else {
            color
        };
        pixels.sparkle(x, y, sparkle_color, 1 + icon_px / 18, 0.45 + 0.5 * twinkle);
    }
}

fn draw_celebration_particles(
    pixels: &mut PixelCanvas,
    width: i32,
    height: i32,
    age: f64,
    max_rarity: Rarity,
    loot_count: usize,
) {
    if loot_count == 0 {
        return;
    }
    let hx = pixels.horizontal_scale();
    let count = match max_rarity {
        Rarity::Common => 10,
        Rarity::Rare => 26,
        Rarity::Epic => 52,
        Rarity::Legendary => 96,
    };
    for index in 0..count {
        let h1 = hash2(index, 911);
        let h2 = hash2(index, 919);
        let speed = 5.0 + f64::from(h2 % 8);
        let x = (h1 % width.max(1) as u32) as i32
            + ((age * 2.2 + index as f64).sin() * 1.5 * f64::from(hx)).round() as i32;
        let y = ((age * speed + f64::from(h2 % height.max(1) as u32)) % f64::from(height.max(1)))
            as i32;
        let color = if max_rarity == Rarity::Legendary {
            item_art::color((index as u8).wrapping_add((age * 5.0) as u8) % 16)
        } else if index % 4 == 0 {
            WHITE
        } else {
            item_art::rarity_color(max_rarity)
        };
        let alpha = 0.55 + 0.35 * (age * 3.0 + index as f64).sin().abs();
        blend_px(pixels, x, y, color, alpha);
        if index % 3 == 0 {
            blend_px(pixels, x + hx, y, color, alpha * 0.6);
            blend_px(pixels, x, y + 1, color, alpha * 0.6);
        }
    }
}

fn rarity_text(rarity: Rarity) -> C {
    match rarity {
        Rarity::Common => rgb_pink(),
        Rarity::Rare => rgb_blue(),
        Rarity::Epic => rgb_purple(),
        Rarity::Legendary => rgb_gold(),
    }
}

fn wrap_words(text: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let word_len = word.chars().count();
        let current_len = current.chars().count();
        if current.is_empty() {
            current.push_str(word);
        } else if current_len + 1 + word_len <= width {
            current.push(' ');
            current.push_str(word);
        } else {
            lines.push(std::mem::take(&mut current));
            current.push_str(word);
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn rgb_green() -> C {
    C::Rgb {
        r: 0x4F,
        g: 0x9E,
        b: 0x78,
    }
}

fn rgb_pink() -> C {
    C::Rgb {
        r: 0xC8,
        g: 0x5C,
        b: 0x7A,
    }
}

fn rgb_blue() -> C {
    C::Rgb {
        r: 0x3E,
        g: 0x6F,
        b: 0xB8,
    }
}

fn rgb_purple() -> C {
    C::Rgb {
        r: 0x7A,
        g: 0x4C,
        b: 0xB8,
    }
}

fn rgb_gold() -> C {
    C::Rgb {
        r: 0xB8,
        g: 0x86,
        b: 0x20,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_scroll_quantizes_to_the_shared_output_pixel_grid() {
        let game = crate::game::Game::new(7);
        let mut battle = Battle::new(&game, 7);
        battle.player_x = 5.03;
        battle.player_y = 20.07;
        let camera = BattleCamera::new(&battle, 95.0, 90.0, 10.0, 10.5);
        assert_eq!(camera.left() * 10.0, (camera.left() * 10.0).round());
        assert_eq!(camera.top() * 10.5, (camera.top() * 10.5).round());
        let (x, y) = camera.screen(5.03, 20.07);
        assert!((x - 47.5).abs() <= 0.051);
        assert!((y - 45.0).abs() <= 0.051);
    }

    #[test]
    fn terrain_sampling_grid_stays_bounded_when_zoomed_out() {
        assert_eq!(terrain_grid_size(95, 45, 950, 945), (190, 90));
        assert_eq!(terrain_grid_size(318, 141, 954, 973), (192, 96));
        assert_eq!(terrain_grid_size(2000, 800, 1900, 1900), (192, 96));
    }

    #[test]
    fn transparent_overlay_keeps_solid_pixels_opaque_and_blends_alpha() {
        let pixels = BattlePixels::new_transparent(4, 2, 40, 42);
        let base = pixels.bounds(0.0, 0.0, 1.0, 1.0);
        let base_index = ((base.1 as usize) * pixels.width as usize + base.0 as usize) * 4;
        assert_eq!(pixels.pixels[base_index + 3], 0);

        let mut opaque = BattlePixels::new_transparent(4, 2, 40, 42);
        opaque.fill_block(1.25, 0.4, Rgb::new(10, 20, 30));
        let (x0, y0, _, _) = opaque.bounds(1.25, 0.4, 1.0, 1.0);
        let index = ((y0 as usize) * opaque.width as usize + x0 as usize) * 4;
        assert_eq!(&opaque.pixels[index..index + 4], &[10, 20, 30, 255]);

        let mut blended = BattlePixels::new_transparent(4, 2, 40, 42);
        let gold = Rgb::new(255, 216, 107);
        blended.blend_block(0.0, 0.0, gold, 0.5);
        let (bx, by, _, _) = blended.bounds(0.0, 0.0, 1.0, 1.0);
        let idx = ((by as usize) * blended.width as usize + bx as usize) * 4;
        assert_eq!(blended.pixels[idx], 255);
        assert_eq!(blended.pixels[idx + 1], 216);
        assert_eq!(blended.pixels[idx + 2], 107);
        assert!((blended.pixels[idx + 3] as i32 - 128).abs() <= 1);
    }

    #[test]
    fn native_blocks_are_opaque_and_cover_contiguous_pixels() {
        let mut pixels = BattlePixels::new(4, 2, 40, 42, Rgb::new(0, 0, 0));
        let color = Rgb::new(200, 100, 50);
        pixels.fill_block(1.25, 0.4, color);
        let (x0, y0, x1, y1) = pixels.bounds(1.25, 0.4, 1.0, 1.0);
        assert_eq!((x1 - x0, y1 - y0), (10, 11));
        for y in y0..y1 {
            for x in x0..x1 {
                assert_eq!(pixels.get(x, y), Some(color));
            }
        }
        // A neighboring block shares the exact boundary without blending.
        pixels.fill_block(2.25, 0.4, Rgb::new(255, 255, 255));
        let (nx0, _, _, _) = pixels.bounds(2.25, 0.4, 1.0, 1.0);
        assert_eq!(nx0, x1);
        assert_eq!(pixels.get(nx0 - 1, y0), Some(color));
        assert_eq!(pixels.get(nx0, y0), Some(Rgb::new(255, 255, 255)));
    }
}
