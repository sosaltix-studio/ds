// вайбкод ебаный

//! Вывод звука в браузере.
//!
//! Kira на wasm используется только как декодер OGG: готовый PCM один раз
//! передаётся в `web_audio.js`, а проигрывание, громкость, зацикливание и
//! изменение скорости делает штатный WebAudio-граф браузера.
//!
//! Так мы не тянем сэмплы из wasm через `ScriptProcessorNode` и не микшируем
//! звук в главном потоке игры. OGG декодируется внутри wasm, поэтому звук не
//! зависит от того, поддерживает ли браузер Ogg Vorbis.

use crate::audio::MusicTrack;
use kira::sound::static_sound::StaticSoundData;
use std::collections::HashMap;
use std::io::Cursor;

unsafe extern "C" {
    /// Создаёт `AudioContext` и возвращает его частоту дискретизации.
    /// При ошибке возвращает `0`.
    fn ds_audio_init() -> f64;

    /// Разрешает вывод после первого действия пользователя.
    fn ds_audio_start();

    /// Загружает PCM (interleaved) в браузер. Возвращает 1 при успехе.
    fn ds_audio_upload(
        id: u32,
        samples: *const f32,
        frames: u32,
        channels: u32,
        sample_rate: f64,
    ) -> u32;

    /// Играет один звук: `id`, скорость, линейная громкость.
    fn ds_audio_play(id: u32, rate: f64, gain: f32);

    /// Запускает зацикленный звук с начальной громкостью.
    fn ds_audio_loop_start(id: u32, gain: f32);

    /// Меняет громкость текущего лупа.
    fn ds_audio_loop_gain(gain: f32);

    /// Останавливает текущий луп.
    fn ds_audio_loop_stop();

    /// Громкость SFX (музыка управляется отдельно).
    fn ds_audio_set_sfx(gain: f32);

    /// Запускает музыку на отдельном канале: `id`, скорость, громкость.
    fn ds_audio_music_start(id: u32, rate: f64, gain: f32);

    /// Меняет скорость музыки (используется для замедления времени).
    fn ds_audio_music_rate(rate: f64);

    /// Меняет громкость музыкального канала.
    fn ds_audio_music_volume(gain: f32);

    /// Останавливает текущий музыкальный трек.
    fn ds_audio_music_stop();

    /// Останавливает всё и закрывает `AudioContext`.
    fn ds_audio_shutdown();
}

pub struct WebAudio {
    next_music_id: u32,
    music_ids: HashMap<&'static str, u32>,
}

impl WebAudio {
    pub fn new(sounds: &[StaticSoundData]) -> Result<Self, String> {
        let sample_rate = unsafe { ds_audio_init() };
        if !sample_rate.is_finite() || sample_rate < 8000.0 {
            return Err("не удалось инициализировать WebAudio".to_string());
        }

        for (id, sound) in sounds.iter().enumerate() {
            if let Err(error) = upload(id, sound) {
                unsafe { ds_audio_shutdown() };
                return Err(error);
            }
        }

        unsafe { ds_audio_start() };

        Ok(Self {
            next_music_id: sounds.len() as u32,
            music_ids: HashMap::new(),
        })
    }

    pub fn play(&mut self, id: u32, rate: f64, gain: f32) {
        unsafe { ds_audio_play(id, rate, gain) };
    }

    pub fn set_sfx_volume(&mut self, volume: f32) {
        unsafe { ds_audio_set_sfx(volume) };
    }

    pub fn start_loop(&mut self, id: u32, gain: f32) {
        unsafe { ds_audio_loop_start(id, gain) };
    }

    pub fn set_loop_gain(&mut self, gain: f32) {
        unsafe { ds_audio_loop_gain(gain) };
    }

    pub fn stop_loop(&mut self) {
        unsafe { ds_audio_loop_stop() };
    }

    pub fn play_music(&mut self, track: &'static MusicTrack, rate: f64, gain: f32) {
        let id = match self.music_ids.get(track.name).copied() {
            Some(id) => id,
            None => {
                // Трек декодируется и уходит в WebAudio только при первом запуске.
                let data = match StaticSoundData::from_cursor(Cursor::new(track.bytes)) {
                    Ok(data) => data,
                    Err(error) => {
                        eprintln!("не удалось загрузить трек '{}': {error}", track.name);
                        return;
                    }
                };

                let id = self.next_music_id;
                if let Err(error) = upload(id as usize, &data) {
                    eprintln!("не удалось загрузить трек '{}': {error}", track.name);
                    return;
                }

                self.next_music_id += 1;
                self.music_ids.insert(track.name, id);
                id
            }
        };

        unsafe { ds_audio_music_start(id, rate, gain) };
    }

    pub fn stop_music(&mut self) {
        unsafe { ds_audio_music_stop() };
    }

    pub fn set_music_rate(&mut self, rate: f64) {
        unsafe { ds_audio_music_rate(rate) };
    }

    pub fn set_music_volume(&mut self, volume: f32) {
        unsafe { ds_audio_music_volume(volume) };
    }
}

impl Drop for WebAudio {
    fn drop(&mut self) {
        unsafe { ds_audio_shutdown() };
    }
}

fn upload(id: usize, sound: &StaticSoundData) -> Result<(), String> {
    let frames = sound.frames.len();
    if frames == 0 {
        return Err(format!("звук {id} пустой"));
    }

    // Kira хранит стерео-фреймы; WebAudio ждёт interleaved PCM.
    let mut pcm = Vec::with_capacity(frames * 2);
    for frame in sound.frames.iter() {
        pcm.push(frame.left);
        pcm.push(frame.right);
    }

    let uploaded = unsafe {
        ds_audio_upload(
            id as u32,
            pcm.as_ptr(),
            frames as u32,
            2,
            sound.sample_rate as f64,
        )
    };

    if uploaded == 0 {
        return Err(format!("не удалось загрузить звук {id} в WebAudio"));
    }

    Ok(())
}

/// Версия JS-плагина, которую проверяет загрузчик miniquad.
#[unsafe(no_mangle)]
pub extern "C" fn ds_audio_crate_version() -> u32 {
    2
}
