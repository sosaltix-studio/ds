use crate::display::{Display, WORLD_VIEW};
use crate::effects::TimeSlowEffect;
use crate::time::TimeManager;
use macroquad::prelude::*;

pub const MAX_LOOK_OFFSET: f32 = 300.0;
pub const CAMERA_SMOOTH_SPEED: f32 = 4.0;

pub struct CameraManager {
    pub camera: Camera2D,

    target_pos: Vec2,
    bounds: Option<Rect>,

    shake_timer: f32,
    shake_duration: f32,
    shake_intensity: f32,

    pub time_slow: TimeSlowEffect,

    scene_target: RenderTarget,
}

impl CameraManager {
    pub fn new(display: &Display) -> Self {
        let camera = Camera2D::default();

        let scene_target = render_target(screen_width() as u32, screen_height() as u32);
        scene_target.texture.set_filter(FilterMode::Nearest);

        let mut manager = Self {
            camera,
            target_pos: Vec2::ZERO,
            bounds: None,
            shake_timer: 0.0,
            shake_duration: 0.0,
            shake_intensity: 0.0,
            time_slow: TimeSlowEffect::new(),
            scene_target,
        };
        manager.sync_display(display);
        manager
    }

    /// Задаёт прямоугольник локации, за границы которого камера не должна выходить.
    pub fn set_bounds(&mut self, bounds: Rect) {
        self.bounds = Some(bounds);
    }

    /// Мгновенно ставит камеру в точку (используется при смене локации).
    pub fn snap_to(&mut self, pos: Vec2, display: &Display) {
        self.sync_display(display);
        self.target_pos = self.clamp_to_bounds(pos);
        self.camera.target = self.target_pos;
    }

    /// Пересчитывает зум под текущее соотношение сторон: кадр всегда
    /// занимает центральный прямоугольник 16:9, а не весь экран.
    pub fn sync_display(&mut self, display: &Display) {
        self.camera.zoom = vec2(
            2.0 * display.ax / WORLD_VIEW.x,
            2.0 * display.ay / WORLD_VIEW.y,
        );
    }

    /// Не даёт камере показать пространство за пределами локации.
    fn clamp_to_bounds(&self, pos: Vec2) -> Vec2 {
        let Some(bounds) = self.bounds else {
            return pos;
        };

        // Половина видимой области в мировых координатах фиксирована:
        // зум масштабирует кадр внутри экрана, но не меняет охват мира.
        let half_view = WORLD_VIEW * 0.5;

        // Если локация меньше экрана, центрируем её.
        let x = if bounds.w <= half_view.x * 2.0 {
            bounds.x + bounds.w * 0.5
        } else {
            pos.x
                .clamp(bounds.x + half_view.x, bounds.x + bounds.w - half_view.x)
        };
        let y = if bounds.h <= half_view.y * 2.0 {
            bounds.y + bounds.h * 0.5
        } else {
            pos.y
                .clamp(bounds.y + half_view.y, bounds.y + bounds.h - half_view.y)
        };

        vec2(x, y)
    }

    pub fn set_time_slow_active(&mut self, active: bool) {
        self.time_slow.set_active(active);
    }

    pub fn update_time_slow(&mut self, real_dt: f32) {
        self.time_slow.update(real_dt);
    }

    pub fn update(
        &mut self,
        player_pos: Vec2,
        aim_world_pos: Vec2,
        look_around: bool,
        time_manager: &TimeManager,
        display: &Display,
    ) {
        self.sync_display(display);

        let desired_target = if look_around {
            let offset = aim_world_pos - player_pos;
            let clamped_offset = vec2(
                offset.x.clamp(-MAX_LOOK_OFFSET, MAX_LOOK_OFFSET),
                offset.y.clamp(-MAX_LOOK_OFFSET, MAX_LOOK_OFFSET),
            );
            player_pos + clamped_offset
        } else {
            player_pos
        };
        let desired_target = self.clamp_to_bounds(desired_target);

        let factor = 1.0 - (-CAMERA_SMOOTH_SPEED * time_manager.game_dt).exp();
        self.target_pos = self.clamp_to_bounds(self.target_pos.lerp(desired_target, factor));

        let mut shake_offset = Vec2::ZERO;
        if self.shake_timer > 0.0 {
            self.shake_timer -= time_manager.game_dt;
            let progress = (self.shake_timer / self.shake_duration).max(0.0);
            let current_intensity = self.shake_intensity * progress;

            shake_offset = vec2(
                rand::gen_range(-1.0, 1.0) * current_intensity,
                rand::gen_range(-1.0, 1.0) * current_intensity,
            );
        }

        self.time_slow.update(time_manager.real_dt);
        self.sync_scene_target();

        // Тряска тоже не должна выводить камеру за пределы локации.
        self.camera.target = self.clamp_to_bounds(self.target_pos + shake_offset);
    }

    fn sync_scene_target(&mut self) {
        let w = screen_width() as u32;
        let h = screen_height() as u32;
        if self.scene_target.texture.width() as u32 != w
            || self.scene_target.texture.height() as u32 != h
        {
            self.scene_target = render_target(w, h);
            self.scene_target.texture.set_filter(FilterMode::Nearest);
        }
    }

    fn post_active(&self) -> bool {
        self.time_slow.is_active()
    }

    pub fn begin_render(&mut self) {
        self.sync_scene_target();

        if self.post_active() {
            self.camera.render_target = Some(self.scene_target.clone());
        } else {
            self.camera.render_target = None;
        }

        set_camera(&self.camera);
        clear_background(BLACK);
    }

    pub fn end_render(&mut self) {
        set_default_camera();

        if !self.post_active() {
            self.camera.render_target = None;
            return;
        }

        let scene = self.scene_target.texture.clone();
        self.time_slow.draw_to_screen(&scene);

        self.camera.render_target = None;
    }
}
