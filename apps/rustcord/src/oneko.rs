//! Rencord's oneko overlay: exact port of adryd325/oneko.js (used by Vencord)
//! using the authentic 256×128 (`8×4` grid of 32×32) sprite sheet.

use eframe::egui::{self, pos2, vec2, Color32, ColorImage, Order, Pos2, Rect, TextureHandle, TextureOptions};
use std::time::{Duration, Instant};

const STEP_MS: u64 = 100;
const SPRITE_PX: f32 = 32.0;
const COLS: f32 = 8.0;
const ROWS: f32 = 4.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum IdleAnim {
    Sleeping,
    ScratchSelf,
    ScratchWallN,
    ScratchWallS,
    ScratchWallE,
    ScratchWallW,
}

pub struct OnekoState {
    pos: Option<Pos2>,
    mouse: Option<Pos2>,
    frame_count: u64,
    idle_time: u32,
    idle_anim: Option<IdleAnim>,
    idle_anim_frame: u32,
    sprite: (u8, u8),
    last_step: Instant,
    sheet: Option<TextureHandle>,
}

impl Default for OnekoState {
    fn default() -> Self {
        Self {
            pos: None,
            mouse: None,
            frame_count: 0,
            idle_time: 0,
            idle_anim: None,
            idle_anim_frame: 0,
            sprite: (3, 3), // idle
            last_step: Instant::now(),
            sheet: None,
        }
    }
}

impl OnekoState {
    pub fn draw(&mut self, ctx: &egui::Context, speed: f32) {
        let screen = ctx.screen_rect();
        if !screen.is_positive() {
            return;
        }
        let pos = *self
            .pos
            .get_or_insert_with(|| pos2(screen.left() + 32.0, screen.top() + 32.0));
        if let Some(hover) = ctx.input(|i| i.pointer.hover_pos()) {
            self.mouse = Some(hover);
        }
        let target = self.mouse.unwrap_or(pos);

        if self.last_step.elapsed() >= Duration::from_millis(STEP_MS) {
            self.last_step = Instant::now();
            self.step(screen, target, speed.clamp(4.0, 28.0));
        }

        let draw_pos = self.pos.unwrap_or(pos);
        let (col, row) = self.sprite;
        let Some(sheet_id) = self.ensure_sheet(ctx).map(|s| s.id()) else {
            return;
        };
        let rect = Rect::from_center_size(draw_pos, vec2(SPRITE_PX, SPRITE_PX));
        let uv = Rect::from_min_max(
            pos2(col as f32 / COLS, row as f32 / ROWS),
            pos2((col + 1) as f32 / COLS, (row + 1) as f32 / ROWS),
        );
        let painter = ctx.layer_painter(egui::LayerId::new(Order::Tooltip, egui::Id::new("rencord_oneko")));
        painter.image(sheet_id, rect, uv, Color32::WHITE);

        ctx.request_repaint_after(Duration::from_millis(STEP_MS));
    }

    fn step(&mut self, screen: Rect, target: Pos2, speed: f32) {
        self.frame_count = self.frame_count.wrapping_add(1);
        let mut pos = self.pos.unwrap_or(target);
        let diff = pos - target;
        let distance = diff.length();

        if distance < speed || distance < 48.0 {
            self.idle(screen, pos);
            return;
        }

        self.idle_anim = None;
        self.idle_anim_frame = 0;

        if self.idle_time > 1 {
            self.sprite = (7, 3); // alert
            self.idle_time = self.idle_time.min(7) - 1;
            return;
        }

        // Pick one of 8 compass directions matching oneko.js thresholds.
        let nx = diff.x / distance;
        let ny = diff.y / distance;
        let north = ny > 0.5;
        let south = ny < -0.5;
        let west = nx > 0.5;
        let east = nx < -0.5;

        let frames: &[(u8, u8)] = match (north, south, east, west) {
            (true, false, true, false) => &[(0, 2), (0, 3)],  // NE
            (true, false, false, true) => &[(1, 0), (1, 1)],  // NW
            (true, false, false, false) => &[(1, 2), (1, 3)], // N
            (false, true, true, false) => &[(5, 1), (5, 2)],  // SE
            (false, true, false, true) => &[(5, 3), (6, 1)],  // SW
            (false, true, false, false) => &[(6, 3), (7, 2)], // S
            (false, false, true, false) => &[(3, 0), (3, 1)], // E
            (false, false, false, true) => &[(4, 2), (4, 3)], // W
            _ => &[(3, 3)],
        };
        self.sprite = frames[(self.frame_count as usize) % frames.len()];

        pos -= (diff / distance) * speed;
        let half = SPRITE_PX * 0.5;
        pos.x = pos.x.clamp(screen.left() + half, (screen.right() - half).max(screen.left() + half));
        pos.y = pos.y.clamp(screen.top() + half, (screen.bottom() - half).max(screen.top() + half));
        self.pos = Some(pos);
    }

    fn idle(&mut self, screen: Rect, pos: Pos2) {
        self.idle_time = self.idle_time.saturating_add(1);

        if self.idle_time > 10 && self.idle_anim.is_none() && (self.pseudo_rand() % 200) == 0 {
            let mut choices = vec![IdleAnim::Sleeping, IdleAnim::ScratchSelf];
            if pos.x - screen.left() < 32.0 {
                choices.push(IdleAnim::ScratchWallW);
            }
            if pos.y - screen.top() < 32.0 {
                choices.push(IdleAnim::ScratchWallN);
            }
            if screen.right() - pos.x < 32.0 {
                choices.push(IdleAnim::ScratchWallE);
            }
            if screen.bottom() - pos.y < 32.0 {
                choices.push(IdleAnim::ScratchWallS);
            }
            let idx = (self.pseudo_rand() as usize) % choices.len();
            self.idle_anim = Some(choices[idx]);
        }

        match self.idle_anim {
            Some(IdleAnim::Sleeping) => {
                if self.idle_anim_frame < 8 {
                    self.sprite = (3, 2); // tired
                } else {
                    let frames = [(2, 0), (2, 1)];
                    self.sprite = frames[((self.idle_anim_frame / 4) as usize) % frames.len()];
                    if self.idle_anim_frame > 192 {
                        self.idle_anim = None;
                        self.idle_anim_frame = 0;
                        return;
                    }
                }
            }
            Some(anim) => {
                let frames: &[(u8, u8)] = match anim {
                    IdleAnim::ScratchSelf => &[(5, 0), (6, 0), (7, 0)],
                    IdleAnim::ScratchWallN => &[(0, 0), (0, 1)],
                    IdleAnim::ScratchWallS => &[(7, 1), (6, 2)],
                    IdleAnim::ScratchWallE => &[(2, 2), (2, 3)],
                    IdleAnim::ScratchWallW => &[(4, 0), (4, 1)],
                    IdleAnim::Sleeping => unreachable!(),
                };
                self.sprite = frames[(self.idle_anim_frame as usize) % frames.len()];
                if self.idle_anim_frame > 9 {
                    self.idle_anim = None;
                    self.idle_anim_frame = 0;
                    return;
                }
            }
            None => {
                self.sprite = (3, 3); // idle
                return;
            }
        }
        self.idle_anim_frame = self.idle_anim_frame.saturating_add(1);
    }

    fn pseudo_rand(&self) -> u64 {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.subsec_nanos() as u64);
        nanos ^ self.frame_count.wrapping_mul(6364136223846793005)
    }

    fn ensure_sheet(&mut self, ctx: &egui::Context) -> Option<&TextureHandle> {
        if self.sheet.is_none() {
            let bytes = include_bytes!("../assets/oneko.gif");
            if let Ok(img) = image::load_from_memory(bytes) {
                let rgba = img.to_rgba8();
                let size = [rgba.width() as usize, rgba.height() as usize];
                let ci = ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                self.sheet = Some(ctx.load_texture("rencord_oneko_sheet", ci, TextureOptions::NEAREST));
            }
        }
        self.sheet.as_ref()
    }
}
