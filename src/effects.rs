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
            self.intensity = (self.intensity + real_dt * INTENSITY_SPEED).min(self.target_intensity);
        } else if self.intensity > self.target_intensity {
            self.intensity = (self.intensity - real_dt * INTENSITY_SPEED).max(self.target_intensity);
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
