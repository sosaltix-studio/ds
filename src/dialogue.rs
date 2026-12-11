use crate::assets::Assets;
use crate::display::{DESIGN_H, DESIGN_W};
use crate::input::GameInput;
use macroquad::prelude::*;

const BAR_HEIGHT: f32 = 180.0;
const SPEAKER_FONT_SIZE: u16 = 20;
const LINE_FONT_SIZE: u16 = 30;
const HINT_FONT_SIZE: u16 = 18;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Speaker {
    Mechanic,
    Player,
}

impl Speaker {
    fn name(self) -> &'static str {
        match self {
            Speaker::Mechanic => "MECHANIC",
            Speaker::Player => "YOU",
        }
    }

    fn color(self) -> Color {
        match self {
            Speaker::Mechanic => Color::new(1.0, 0.62, 0.25, 1.0),
            Speaker::Player => Color::new(0.55, 0.9, 1.0, 1.0),
        }
    }
}

pub struct DialogueLine {
    pub speaker: Speaker,
    pub text: &'static str,
}

pub struct ActiveDialogue {
    pub script: &'static [DialogueLine],
    pub index: usize,
}

impl ActiveDialogue {
    pub fn new(script: &'static [DialogueLine]) -> Self {
        Self { script, index: 0 }
    }

    pub fn current(&self) -> &DialogueLine {
        &self.script[self.index]
    }

    fn is_last(&self) -> bool {
        self.index + 1 >= self.script.len()
    }

    // Возвращает true, когда сцена закончилась.
    pub fn advance(&mut self) -> bool {
        self.index += 1;
        self.index >= self.script.len()
    }
}

pub fn confirm_pressed(input: &GameInput) -> bool {
    input.menu_ent || input.execute_pressed || input.attack_pressed
}

// Временный тестовый диалог: показывается при входе на уровень 1.
pub const TEST_INTRO: &[DialogueLine] = &[
    DialogueLine {
        speaker: Speaker::Mechanic,
        text: "пошёл нахуй",
    },
    DialogueLine {
        speaker: Speaker::Player,
        text: "ладно",
    },
];

pub fn draw(assets: &Assets, dialogue: &ActiveDialogue) {
    let bar_y = DESIGN_H - BAR_HEIGHT;
    let line = dialogue.current();
    let accent = line.speaker.color();

    draw_rectangle(0.0, bar_y, DESIGN_W, BAR_HEIGHT, BLACK);
    draw_rectangle(0.0, bar_y, DESIGN_W, 2.0, accent);

    draw_centered_text(
        &assets.font,
        line.speaker.name(),
        bar_y + 48.0,
        SPEAKER_FONT_SIZE,
        accent,
    );
    draw_centered_text(
        &assets.font,
        line.text,
        bar_y + 108.0,
        LINE_FONT_SIZE,
        WHITE,
    );

    let hint = if dialogue.is_last() {
        "[E] START"
    } else {
        "[E] CONTINUE"
    };
    let hint_size = measure_text(hint, Some(&assets.font), HINT_FONT_SIZE, 1.0);
    draw_text_ex(
        hint,
        DESIGN_W - hint_size.width - 24.0,
        bar_y + BAR_HEIGHT - 18.0,
        TextParams {
            font: Some(&assets.font),
            font_size: HINT_FONT_SIZE,
            color: LIGHTGRAY,
            ..Default::default()
        },
    );
}

fn draw_centered_text(font: &Font, text: &str, y: f32, font_size: u16, color: Color) {
    let size = measure_text(text, Some(font), font_size, 1.0);
    draw_text_ex(
        text,
        (DESIGN_W - size.width) * 0.5,
        y,
        TextParams {
            font: Some(font),
            font_size,
            color,
            ..Default::default()
        },
    );
}
