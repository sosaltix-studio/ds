#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimationState {
    pub current_frame: usize,
    frame_timer: f32,
    frame_delay: f32,
    pub num_frames: usize,
    pub row_index: f32,
}

impl AnimationState {
    pub fn new(num_frames: usize, fps: f32, row_index: usize) -> Self {
        Self {
            current_frame: 0,
            frame_timer: 0.0,
            frame_delay: 1.0 / fps,
            num_frames,
            row_index: row_index as f32,
        }
    }

    pub fn update(&mut self, game_dt: f32) -> bool {
        if self.num_frames <= 1 {
            return false;
        }

        self.frame_timer += game_dt;
        if self.frame_timer >= self.frame_delay {
            self.frame_timer -= self.frame_delay;
            let next_frame = self.current_frame + 1;

            if next_frame >= self.num_frames {
                self.current_frame = 0;
                return true;
            } else {
                self.current_frame = next_frame;
            }
        }
        false
    }

    pub fn set_state(&mut self, row: usize, num_frames: usize, fps: f32) {
        self.row_index = row as f32;
        self.num_frames = num_frames;
        self.frame_delay = 1.0 / fps;
        self.current_frame = 0;
        self.frame_timer = 0.0;
    }

    pub fn reset(&mut self) {
        self.current_frame = 0;
        self.frame_timer = 0.0;
    }
}
