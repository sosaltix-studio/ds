use crate::assets::Assets;
use crate::audio::{AudioManager, GameSound};
use crate::camera::CameraManager;
use crate::dialogue::{ActiveDialogue, DialogueLine, confirm_pressed, draw as draw_dialogue};
use crate::display::Display;
use crate::effects::LocationSwitchEffect;
use crate::input::{GameInput, VirtualCursor, collect_input};
use crate::lighting::LightingManager;
use crate::scene::Scene;
use crate::tilemap::MapId;
use crate::time::TimeManager;
use crate::ui::{
    GameState, TERMINAL_MUSIC, UiManager, draw_cursor, draw_dead_menu, draw_time_slow_hud, draw_ui,
};
use macroquad::prelude::*;

pub struct Game {
    pub scene: Scene,
    pub time_manager: TimeManager,
    pub assets: Assets,
    pub audio_manager: AudioManager,
    pub lighting_manager: LightingManager,
    pub ui_manager: UiManager,
    pub camera_manager: CameraManager,
    pub display: Display,
    pub virtual_cursor: VirtualCursor,
    pub input: GameInput,
    pub dialogue: Option<ActiveDialogue>,
    pub seen_intro: bool,
    location_switch: LocationSwitchEffect,
    pending_map: Option<MapId>,
}

impl Game {
    pub async fn new() -> Self {
        let scene = Scene::new();
        let display = Display::default();

        let mut lighting_manager = LightingManager::new();
        lighting_manager.bake_static_lights(
            scene.world_manager.get_active().bounds(),
            &scene.world_manager.get_active().static_lights,
        );

        Self {
            scene,
            time_manager: TimeManager::new(),
            assets: Assets::load().await,
            audio_manager: AudioManager::load().await,
            lighting_manager,
            ui_manager: UiManager::new(),
            camera_manager: CameraManager::new(&display),
            display,
            virtual_cursor: VirtualCursor::new(),
            input: GameInput::default(),
            dialogue: None,
            seen_intro: false,
            location_switch: LocationSwitchEffect::new(),
            pending_map: None,
        }
    }

    pub fn restart(&mut self, raw_aim_world_pos: Vec2) {
        self.dialogue = None;
        self.location_switch.cancel();
        self.pending_map = None;
        self.scene.restart();
        self.time_manager.restart();
        self.virtual_cursor.reset(raw_aim_world_pos);
    }

    pub fn update(&mut self) {
        self.display.refresh();
        self.camera_manager.sync_display(&self.display);

        let cursor_half = self.assets.cursor.width() * 0.5;
        self.input = collect_input(&self.camera_manager.camera, &self.display, cursor_half);
        self.time_manager.update();
        self.resolve_aim();
        self.handle_restart_requests();

        match self.ui_manager.game_state {
            GameState::Terminal => self.update_terminal(),
            GameState::Playing => {
                self.update_playing();
                // Во время переключения локации ввод заблокирован:
                // нельзя поставить паузу или случайно нажать что-то ещё.
                if !self.location_switch.is_active() {
                    self.ui_manager.update(&mut self.audio_manager, &self.input);
                }
            }
            GameState::Pause => {
                self.update_paused();
                self.ui_manager.update(&mut self.audio_manager, &self.input);
            }
            GameState::Dialogue => self.update_dialogue(),
        }

        let music = self.desired_music();
        self.audio_manager.set_music(music);
    }

    fn desired_music(&self) -> Option<&'static str> {
        match self.ui_manager.game_state {
            GameState::Terminal => TERMINAL_MUSIC,
            GameState::Playing | GameState::Pause | GameState::Dialogue => {
                self.scene.current_level.music
            }
        }
    }

    fn resolve_aim(&mut self) {
        self.virtual_cursor.update(&self.scene, &self.input);

        self.input.aim_world_pos = if self.virtual_cursor.is_locked() {
            self.virtual_cursor.world_pos
        } else {
            self.input.raw_aim_world_pos
        };
    }

    fn handle_restart_requests(&mut self) {
        let entering_playing = self.ui_manager.game_state == GameState::Playing
            && self.ui_manager.previous_state == GameState::Terminal;
        if entering_playing {
            self.seen_intro = false;
            self.restart(self.input.raw_aim_world_pos);
            self.ui_manager.previous_state = GameState::Playing;
        }

        if self.ui_manager.restart_requested && self.ui_manager.game_state != GameState::Dialogue {
            self.restart(self.input.raw_aim_world_pos);
            self.ui_manager.restart_requested = false;
        }
    }

    fn update_terminal(&mut self) {
        self.time_manager.time_slowed = false;
        self.ui_manager.update(&mut self.audio_manager, &self.input);
        self.audio_manager.update(&self.time_manager);
    }

    fn update_playing(&mut self) {
        if self.location_switch.is_active() {
            self.update_location_switch();
            return;
        }

        let next_map = self
            .scene
            .update(&self.time_manager, &self.input, &mut self.audio_manager);

        let ability_active = self.scene.player.ability_active && !self.scene.player.char.is_dead;
        self.time_manager.time_slowed = ability_active;
        self.camera_manager.set_time_slow_active(ability_active);

        let camera_focus = self.input.look_around || self.virtual_cursor.is_locked();
        self.camera_manager
            .set_bounds(self.scene.world_manager.get_active().bounds());
        self.camera_manager.update(
            self.scene.player.char.pos,
            self.input.aim_world_pos,
            camera_focus,
            &self.time_manager,
            &self.display,
        );

        self.time_manager.update_effects(
            &self.scene.player.char,
            self.camera_manager.time_slow.intensity,
        );
        self.audio_manager.update(&self.time_manager);

        // Игрок вошёл в выход: включаем эффект переключения локации.
        // Карта сменится в пике помех, когда экран полностью закрыт.
        if let Some(next_map) = next_map {
            self.start_location_switch(next_map);
            return;
        }

        if self.scene.player.char.is_dead {
            if self.input.restart_pressed {
                self.restart(self.input.raw_aim_world_pos);
            }
            return;
        }

        if let Some(script) = self.scene.current_level.intro_dialogue {
            if !self.seen_intro {
                self.start_dialogue(script);
                return;
            }

            self.scene.release_waiting_enemies();
        }
    }

    fn start_location_switch(&mut self, next_map: MapId) {
        self.pending_map = Some(next_map);
        self.location_switch.start();

        self.time_manager.time_slowed = false;
        self.camera_manager.set_time_slow_active(false);
        self.camera_manager
            .update_time_slow(self.time_manager.real_dt);
        self.audio_manager.play_normal(GameSound::LocationSwitch);
    }

    fn update_location_switch(&mut self) {
        // Геймплей замирает: за помехами всё равно ничего не видно,
        // а игрок не должен получить урон в момент смены локации.
        self.time_manager.time_slowed = false;
        self.camera_manager.set_time_slow_active(false);
        self.camera_manager
            .update_time_slow(self.time_manager.real_dt);
        self.time_manager
            .update_effects(&self.scene.player.char, 0.0);
        self.audio_manager.update(&self.time_manager);

        if self.location_switch.update(self.time_manager.real_dt) {
            if let Some(next_map) = self.pending_map.take() {
                self.scene.switch_map(next_map);
                self.time_manager.clear_transients();
                self.virtual_cursor.reset(self.input.raw_aim_world_pos);
                self.apply_map_changed();
            }
        }
    }

    fn start_dialogue(&mut self, script: &'static [DialogueLine]) {
        self.dialogue = Some(ActiveDialogue::new(script));
        self.seen_intro = true;
        self.time_manager.time_slowed = false;
        self.camera_manager.set_time_slow_active(false);
        self.camera_manager
            .update_time_slow(self.time_manager.real_dt);
        self.ui_manager.change_state(GameState::Dialogue);
    }

    fn update_dialogue(&mut self) {
        self.time_manager.time_slowed = false;
        self.camera_manager.set_time_slow_active(false);
        self.camera_manager
            .update_time_slow(self.time_manager.real_dt);
        self.audio_manager.update(&self.time_manager);

        if !confirm_pressed(&self.input) {
            return;
        }

        let Some(dialogue) = &mut self.dialogue else {
            self.ui_manager.change_state(GameState::Playing);
            return;
        };

        if dialogue.advance() {
            self.dialogue = None;
            self.scene.release_waiting_enemies();
            self.ui_manager.change_state(GameState::Playing);
        }
    }

    fn update_paused(&mut self) {
        self.time_manager.time_slowed = false;
        self.camera_manager.set_time_slow_active(false);
        self.camera_manager
            .update_time_slow(self.time_manager.real_dt);
        self.audio_manager.update(&self.time_manager);
    }

    fn apply_map_changed(&mut self) {
        let bounds = self.scene.world_manager.get_active().bounds();
        self.camera_manager.set_bounds(bounds);
        self.camera_manager
            .snap_to(self.scene.player.char.pos, &self.display);

        let static_lights = &self.scene.world_manager.get_active().static_lights;
        self.lighting_manager
            .bake_static_lights(bounds, static_lights);
    }

    fn draw_world(&self) {
        self.scene.world_manager.draw();
        self.scene.blood_pools.draw();
        self.time_manager.draw_rings();
    }

    fn draw_entities(&self) {
        for enemy in self
            .scene
            .enemies
            .iter()
            .filter(|e| e.char.is_dead || e.char.knock.is_active())
        {
            enemy.draw(&self.assets);
        }

        if self.scene.player.char.is_dead || self.scene.player.char.knock.is_active() {
            self.scene.player.draw(&self.assets);
        }

        let slow_intensity = self.camera_manager.time_slow.intensity;

        for bullet in &self.scene.bullets {
            if slow_intensity > 0.001 {
                bullet.draw_traced(60.0 * slow_intensity, slow_intensity);
            } else {
                bullet.draw();
            }
        }

        for dropped in &self.scene.dropped_weapons {
            dropped.draw(&self.assets);
        }

        for enemy in self.scene.enemies.iter().filter(|e| !e.char.is_dead) {
            enemy.draw(&self.assets);
        }

        self.time_manager.draw_ghosts(&self.assets);

        if !self.scene.player.char.is_dead && !self.scene.player.char.knock.is_active() {
            self.scene.player.draw(&self.assets);
        }
    }

    fn draw_scene(&mut self) {
        self.camera_manager.begin_render();

        self.draw_world();
        self.draw_entities();

        self.camera_manager.end_render();

        self.lighting_manager.draw(
            &self.camera_manager.camera,
            self.scene.player.char.pos,
            &self.scene.bullets,
            self.camera_manager.time_slow.intensity,
        );
    }

    pub fn draw(&mut self) {
        match self.ui_manager.game_state {
            GameState::Terminal => {
                set_camera(&self.display.ui_camera());
                self.ui_manager.draw(&self.assets);
                set_default_camera();
            }
            GameState::Dialogue => {
                self.draw_scene();

                set_camera(&self.display.ui_camera());
                if let Some(dialogue) = &self.dialogue {
                    draw_dialogue(&self.assets, dialogue);
                }
                set_default_camera();
            }
            GameState::Playing | GameState::Pause => {
                self.draw_scene();

                self.ui_manager.update_hud_text(
                    self.scene.player.char.ammo,
                    self.scene.player.char.weapon.set_default_ammo(),
                    self.scene.player.ability_charge,
                );

                set_camera(&self.display.ui_camera());

                draw_ui(
                    &self.assets,
                    &self.scene.player,
                    self.ui_manager.ammo_text(),
                );

                draw_time_slow_hud(&self.assets, self.ui_manager.charge_text());

                self.ui_manager.draw(&self.assets);

                set_default_camera();
            }
        }

        if self.scene.player.char.is_dead && self.ui_manager.game_state != GameState::Dialogue {
            set_camera(&self.display.ui_camera());
            draw_dead_menu(&self.assets);
            set_default_camera();
        }

        self.display.draw_bars();

        // Помехи переключения локации рисуются поверх всего, включая HUD и курсор.
        if self.location_switch.is_active() {
            self.location_switch.draw();
            return;
        }

        if self.ui_manager.game_state == GameState::Dialogue {
            return;
        }

        let cursor_pos = if self.virtual_cursor.is_locked() {
            self.camera_manager
                .camera
                .world_to_screen(self.virtual_cursor.world_pos)
        } else {
            mouse_position().into()
        };
        let cursor_half = self.assets.cursor.width() * 0.5;
        let cursor_pos = self.display.clamp_screen(cursor_pos, cursor_half);
        draw_cursor(&self.assets, cursor_pos);
    }
}
