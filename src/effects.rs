use macroquad::prelude::*;

const VERTEX_SHADER: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;

varying lowp vec2 uv;
varying lowp vec4 color;

uniform mat4 Model;
uniform mat4 Projection;

void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    uv = texcoord;
    // Macroquad передаёт цвет вершин сырыми байтами 0..255 (как и его внутренние шейдеры)
    color = color0 / 255.0;
}
"#;

const TIME_SLOW_FRAGMENT_SHADER: &str = include_str!("../effects/time_slow.glsl");
const LOCATION_SWITCH_FRAGMENT_SHADER: &str = include_str!("../effects/location_switch.glsl");

// Скорость нарастания/затухания визуальной интенсивности (в секунду)
const INTENSITY_SPEED: f32 = 5.0;

// Длительность глитч-берста на входе/выходе из замедления
const GLITCH_DURATION: f32 = 0.18;

// Эффект замедления времени (холодный грейдинг + виньетка + глитч-берсты)
pub struct TimeSlowEffect {
    pub intensity: f32,
    pub glitch_strength: f32,
    target_intensity: f32,
    active: bool,
    glitch_timer: f32,
    material: Material,
    time: f32,
}

impl TimeSlowEffect {
    pub fn new() -> Self {
        let material = load_material(
            ShaderSource::Glsl {
                vertex: VERTEX_SHADER,
                fragment: TIME_SLOW_FRAGMENT_SHADER,
            },
            MaterialParams {
                uniforms: vec![
                    UniformDesc::new("u_time", UniformType::Float1),
                    UniformDesc::new("u_intensity", UniformType::Float1),
                    UniformDesc::new("u_glitch", UniformType::Float1),
                ],
                ..Default::default()
            },
        )
        .unwrap();

        Self {
            intensity: 0.0,
            glitch_strength: 0.0,
            target_intensity: 0.0,
            active: false,
            glitch_timer: 0.0,
            material,
            time: 0.0,
        }
    }

    // Переключение способности. Глитч-берст запускается и на входе, и на выходе
    pub fn set_active(&mut self, active: bool) {
        if self.active == active {
            return;
        }

        self.active = active;
        self.target_intensity = if active { 1.0 } else { 0.0 };
        self.glitch_timer = GLITCH_DURATION;
    }

    pub fn update(&mut self, real_dt: f32) {
        self.time += real_dt;

        if self.intensity < self.target_intensity {
            self.intensity =
                (self.intensity + real_dt * INTENSITY_SPEED).min(self.target_intensity);
        } else if self.intensity > self.target_intensity {
            self.intensity =
                (self.intensity - real_dt * INTENSITY_SPEED).max(self.target_intensity);
        }

        // Огибающая глитча: быстро разгорается и гаснет (sin по прогрессу берста)
        if self.glitch_timer > 0.0 {
            self.glitch_timer = (self.glitch_timer - real_dt).max(0.0);
            let progress = 1.0 - self.glitch_timer / GLITCH_DURATION;
            self.glitch_strength = (progress * std::f32::consts::PI).sin();
        } else {
            self.glitch_strength = 0.0;
        }
    }

    // Эффект считается активным, пока виден хотя бы глитч-берст затухания
    pub fn is_active(&self) -> bool {
        self.intensity > 0.001 || self.glitch_strength > 0.001
    }

    // Рисует вход через шейдер замедления в текущую камеру/цель.
    // Камеру и render target выбирает вызывающая сторона.
    pub fn draw_to_target(&self, input: &Texture2D, flip_y: bool) {
        self.material.set_uniform("u_time", self.time);
        self.material.set_uniform("u_intensity", self.intensity);
        self.material.set_uniform("u_glitch", self.glitch_strength);

        gl_use_material(&self.material);

        draw_texture_ex(
            input,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(screen_width(), screen_height())),
                flip_y,
                ..Default::default()
            },
        );

        gl_use_default_material();
    }

    // Шейдер замедления применяется сразу на экран.
    pub fn draw_to_screen(&self, input: &Texture2D) {
        set_default_camera();
        self.draw_to_target(input, false);
    }
}

// Длительность переключения локации: рост помех, смена карты
// в пике и растворение помех.
pub(crate) const LOCATION_SWITCH_DURATION: f32 = 1.0;

// Момент смены карты (доля от длительности).
pub(crate) const LOCATION_SWITCH_AT: f32 = 0.3;

// Полуширина белой вспышки вокруг момента переключения (доля прогресса).
const LOCATION_SWITCH_FLASH_HALF_WIDTH: f32 = 0.07;

// Эффект переключения локации: экран засыпает цветными помехами,
// в пике карта меняется, затем новая локация проявляется из шума.
pub struct LocationSwitchEffect {
    material: Material,
    white: Texture2D,
    elapsed: Option<f32>,
    time: f32,
}

impl LocationSwitchEffect {
    pub fn new() -> Self {
        let material = load_material(
            ShaderSource::Glsl {
                vertex: VERTEX_SHADER,
                fragment: LOCATION_SWITCH_FRAGMENT_SHADER,
            },
            MaterialParams {
                uniforms: vec![
                    UniformDesc::new("u_time", UniformType::Float1),
                    UniformDesc::new("u_strength", UniformType::Float1),
                    UniformDesc::new("u_flash", UniformType::Float1),
                ],
                ..Default::default()
            },
        )
        .unwrap();

        // Шейдер процедурный: текстура нужна только как полноэкранный квад.
        let white = Texture2D::from_image(&Image::gen_image_color(1, 1, WHITE));
        white.set_filter(FilterMode::Nearest);

        Self {
            material,
            white,
            elapsed: None,
            time: 0.0,
        }
    }

    pub fn start(&mut self) {
        self.elapsed = Some(0.0);
        self.time = 0.0;
    }

    pub fn cancel(&mut self) {
        self.elapsed = None;
    }

    pub fn is_active(&self) -> bool {
        self.elapsed.is_some()
    }

    // Возвращает true в кадр, когда карту уже пора сменить.
    pub fn update(&mut self, real_dt: f32) -> bool {
        self.time += real_dt;

        let Some(elapsed) = self.elapsed else {
            return false;
        };

        let switch_time = LOCATION_SWITCH_DURATION * LOCATION_SWITCH_AT;
        let next = elapsed + real_dt;
        let switch_now = elapsed < switch_time && next >= switch_time;

        self.elapsed = if next >= LOCATION_SWITCH_DURATION {
            None
        } else {
            Some(next)
        };

        switch_now
    }

    fn envelope(&self) -> (f32, f32) {
        let Some(elapsed) = self.elapsed else {
            return (0.0, 0.0);
        };

        let progress = (elapsed / LOCATION_SWITCH_DURATION).clamp(0.0, 1.0);

        // Помехи появляются сразу лёгкой дымкой, быстро нарастают,
        // держатся в пике и плавно растворяются.
        let fade_in = 0.18 + 0.82 * smooth_step(0.0, 0.10, progress);
        let fade_out = 1.0 - smooth_step(0.62, 1.0, progress);
        let strength = fade_in * fade_out;

        // Короткая белая вспышка ровно в момент смены карты.
        let flash = (1.0
            - ((progress - LOCATION_SWITCH_AT) / LOCATION_SWITCH_FLASH_HALF_WIDTH).abs())
        .clamp(0.0, 1.0);

        (strength, flash)
    }

    // Рисуется поверх всего кадра, включая UI, в экранных координатах.
    pub fn draw(&self) {
        let (strength, flash) = self.envelope();
        if strength <= 0.0 && flash <= 0.0 {
            return;
        }

        self.material.set_uniform("u_time", self.time);
        self.material.set_uniform("u_strength", strength);
        self.material.set_uniform("u_flash", flash);

        set_default_camera();
        gl_use_material(&self.material);

        draw_texture_ex(
            &self.white,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(screen_width(), screen_height())),
                ..Default::default()
            },
        );

        gl_use_default_material();
    }
}

fn smooth_step(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
