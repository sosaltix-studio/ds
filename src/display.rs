use macroquad::prelude::*;

// Эталонное разрешение, под которое сверстана игра.
pub const DESIGN_W: f32 = 1366.0;
pub const DESIGN_H: f32 = 768.0;

// Сколько пикселей эталонного экрана приходится на одну мировую единицу.
pub const DESIGN_PPU: f32 = 1.2;

// Фиксированная область мира, которая всегда попадает в кадр.
// Совпадает с тем, что было видно в окне 1366×768 при старом зуме 2.4 / размер.
pub const WORLD_VIEW: Vec2 = vec2(DESIGN_W / DESIGN_PPU, DESIGN_H / DESIGN_PPU);

// Пересчёт реального экрана в эталонную систему координат. Кадр 16:9
// вписывается целиком, остальное занимают чёрные полосы (letterbox/pillarbox).
#[derive(Clone, Copy)]
pub struct Display {
    pub scale: f32,
    pub viewport: Rect,
    /// Доля экрана по осям, которую занимает кадр.
    pub ax: f32,
    pub ay: f32,
}

impl Default for Display {
    fn default() -> Self {
        let mut display = Self {
            scale: 1.0,
            viewport: Rect::new(0.0, 0.0, DESIGN_W, DESIGN_H),
            ax: 1.0,
            ay: 1.0,
        };
        display.refresh();
        display
    }
}

impl Display {
    pub fn refresh(&mut self) {
        let sw = screen_width().max(1.0);
        let sh = screen_height().max(1.0);

        self.scale = (sw / DESIGN_W).min(sh / DESIGN_H);
        let w = DESIGN_W * self.scale;
        let h = DESIGN_H * self.scale;

        self.viewport = Rect::new((sw - w) * 0.5, (sh - h) * 0.5, w, h);
        self.ax = w / sw;
        self.ay = h / sh;
    }

    /// Закрашивает чёрным всё, что осталось за пределами кадра 16:9.
    /// Вызывать в экранных координатах (`set_default_camera`) после мира,
    /// света и UI: зум камеры лишь вписывает кадр в центр экрана, но не
    /// обрезает мир, который рисуется и под полосами.
    pub fn draw_bars(&self) {
        let sw = screen_width();
        let sh = screen_height();
        let vp = self.viewport;

        if vp.x > 0.0 {
            draw_rectangle(0.0, 0.0, vp.x, sh, BLACK);
            draw_rectangle(vp.x + vp.w, 0.0, sw - (vp.x + vp.w), sh, BLACK);
        }
        if vp.y > 0.0 {
            draw_rectangle(vp.x, 0.0, vp.w, vp.y, BLACK);
            draw_rectangle(vp.x, vp.y + vp.h, vp.w, sh - (vp.y + vp.h), BLACK);
        }
    }

    /// Ограничивает экранную точку центральным кадром, отступая от его
    /// краёв на `margin` (например, половину курсора).
    pub fn clamp_screen(&self, pos: Vec2, margin: f32) -> Vec2 {
        let vp = self.viewport;
        let margin = margin.min(vp.w * 0.5).min(vp.h * 0.5);

        let min = vp.point() + vec2(margin, margin);
        let max = vp.point() + vp.size() - vec2(margin, margin);

        vec2(pos.x.clamp(min.x, max.x), pos.y.clamp(min.y, max.y))
    }

    /// Камера для UI: координаты 0..DESIGN_W / 0..DESIGN_H, вписанные
    /// в центральный кадр. Y направлен вниз, как у экранных координат.
    pub fn ui_camera(&self) -> Camera2D {
        Camera2D {
            target: vec2(DESIGN_W * 0.5, DESIGN_H * 0.5),
            zoom: vec2(2.0 * self.ax / DESIGN_W, 2.0 * self.ay / DESIGN_H),
            ..Default::default()
        }
    }
}
