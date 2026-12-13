use kira::sound::static_sound::StaticSoundData;
use std::io::Cursor;

#[cfg(not(target_arch = "wasm32"))]
use kira::{
    AudioManager as KiraAudioManager, AudioManagerSettings, Decibels, Tween,
    sound::static_sound::StaticSoundHandle,
    track::{TrackBuilder, TrackHandle},
};
#[cfg(not(target_arch = "wasm32"))]
use std::collections::HashMap;
#[cfg(not(target_arch = "wasm32"))]
use std::time::Duration;

use crate::time::TimeManager;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GameSound {
    Ak47,
    Knife,
    Pipe,
    Pistol,
    Swosh,
    Shotgun,
    ShotgunReload,
    LocationSwitch,
}

impl GameSound {
    fn slot(self) -> SoundId {
        match self {
            GameSound::Ak47 => SoundId::Ak47,
            GameSound::Knife => SoundId::Knife,
            GameSound::Pipe => SoundId::Pipe,
            GameSound::Pistol => SoundId::Pistol,
            GameSound::Swosh => SoundId::Swosh,
            GameSound::Shotgun => SoundId::Shotgun,
            GameSound::ShotgunReload => SoundId::ShotgunReload,
            GameSound::LocationSwitch => SoundId::LocationSwitch,
        }
    }
}

const SOUND_COUNT: usize = 11;
const DEFAULT_VOLUME: f32 = 0.5;

// Замедление как у магнитофона: скорость и высота тона падают вместе.
const SLOW_PLAYBACK_RATE: f64 = 0.4;

const TIME_ENTER_VOLUME: f32 = 0.6;
const TIME_LOOP_VOLUME: f32 = 0.35;
const TIME_LOOP_FADE_IN: f32 = 0.15;
const TIME_LOOP_FADE_OUT: f32 = 0.25;
const TIME_EXIT_VOLUME: f32 = 0.5;

const DUCK_VOLUME: f32 = 0.45;
const DUCK_SPEED: f32 = 6.0;

// Одинаковые звуки ударов не должны запускаться почти одновременно:
// удар трубой по двум врагам иначе звучит как удвоенный сэмпл.
const IMPACT_REPEAT_GUARD: f32 = 0.4;

// Музыка идёт отдельным каналом: своя громкость, не глохнет вместе с эффектами
// и не зависит от общей громкости игры.
const DEFAULT_MUSIC_VOLUME: f32 = 0.6;

#[cfg(not(target_arch = "wasm32"))]
const MUSIC_RATE_TWEEN: f32 = 0.12;

// Трек задаётся только именем: файл всегда лежит в assets/music/<name>.ogg.
// Музыка пока не добавлена в билд, поэтому таблица пустая.
pub(crate) struct MusicTrack {
    pub(crate) name: &'static str,
    pub(crate) bytes: &'static [u8],
}

#[allow(unused_macros)]
macro_rules! music_track {
    ($name:literal) => {
        MusicTrack {
            name: $name,
            bytes: include_bytes!(concat!("../assets/music/", $name, ".ogg")),
        }
    };
}

const MUSIC_TRACKS: &[MusicTrack] = &[
    // Когда появятся файлы, достаточно добавить строку с именем:
    // music_track!("terminal"),
    // music_track!("house"),
    // music_track!("level1"),
    // Для локальной проверки в assets/music уже лежит test.ogg:
    // music_track!("test"),
];

#[derive(Clone, Copy)]
enum SoundId {
    Ak47 = 0,
    Knife,
    Pipe,
    Pistol,
    Swosh,
    Shotgun,
    ShotgunReload,
    TimeEnter,
    TimeLoop,
    TimeExit,
    LocationSwitch,
}

impl SoundId {
    const ALL: [SoundId; SOUND_COUNT] = [
        SoundId::Ak47,
        SoundId::Knife,
        SoundId::Pipe,
        SoundId::Pistol,
        SoundId::Swosh,
        SoundId::Shotgun,
        SoundId::ShotgunReload,
        SoundId::TimeEnter,
        SoundId::TimeLoop,
        SoundId::TimeExit,
        SoundId::LocationSwitch,
    ];

    fn bytes(self) -> &'static [u8] {
        match self {
            SoundId::Ak47 => include_bytes!("../assets/sounds/ak47.ogg"),
            SoundId::Knife => include_bytes!("../assets/sounds/knife.ogg"),
            SoundId::Pipe => include_bytes!("../assets/sounds/pipe.ogg"),
            SoundId::Pistol => include_bytes!("../assets/sounds/pistol.ogg"),
            SoundId::Swosh => include_bytes!("../assets/sounds/swosh.ogg"),
            SoundId::Shotgun => include_bytes!("../assets/sounds/shotgun.ogg"),
            SoundId::ShotgunReload => include_bytes!("../assets/sounds/shotgun_reload.ogg"),
            SoundId::TimeEnter => include_bytes!("../assets/sounds/time_enter.ogg"),
            SoundId::TimeLoop => include_bytes!("../assets/sounds/time_loop.ogg"),
            SoundId::TimeExit => include_bytes!("../assets/sounds/time_exit.ogg"),
            SoundId::LocationSwitch => include_bytes!("../assets/sounds/white_noise_fade.ogg"),
        }
    }

    fn repeat_guard(self) -> f32 {
        match self {
            SoundId::Pipe | SoundId::Knife => IMPACT_REPEAT_GUARD,
            _ => 0.0,
        }
    }
}

fn decode(bytes: &'static [u8]) -> Result<StaticSoundData, String> {
    StaticSoundData::from_cursor(Cursor::new(bytes))
        .map_err(|error| format!("не удалось декодировать звук: {error}"))
}

fn load_sounds() -> Result<[StaticSoundData; SOUND_COUNT], String> {
    let mut sounds = Vec::with_capacity(SOUND_COUNT);
    for id in SoundId::ALL {
        sounds.push(decode(id.bytes())?);
    }

    sounds
        .try_into()
        .map_err(|_| "не удалось загрузить все звуки".to_string())
}

fn find_music_track(name: &str) -> Option<&'static MusicTrack> {
    MUSIC_TRACKS.iter().find(|track| track.name == name)
}

#[cfg(not(target_arch = "wasm32"))]
fn gain_to_db(gain: f32) -> Decibels {
    if gain <= 0.0 {
        Decibels::SILENCE
    } else {
        Decibels((20.0 * gain.log10()).max(Decibels::SILENCE.0))
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn music_tween() -> Tween {
    Tween {
        duration: Duration::from_secs_f32(MUSIC_RATE_TWEEN),
        ..Default::default()
    }
}

#[cfg(not(target_arch = "wasm32"))]
struct KiraMusic {
    // Хэндлы должны умереть раньше менеджера и своего трека.
    handle: Option<StaticSoundHandle>,
    track: TrackHandle,
    // Декодированные треки кэшируются: переключение между уровнями не должно
    // каждый раз заново разбирать ogg.
    cache: HashMap<&'static str, StaticSoundData>,
}

#[cfg(not(target_arch = "wasm32"))]
impl KiraMusic {
    fn play(&mut self, track: &'static MusicTrack, rate: f64, gain: f32) {
        self.stop();

        if !self.cache.contains_key(track.name) {
            match decode(track.bytes) {
                Ok(data) => {
                    self.cache.insert(track.name, data);
                }
                Err(error) => {
                    eprintln!("не удалось загрузить трек '{}': {error}", track.name);
                    return;
                }
            }
        }

        let data = self.cache[track.name]
            .clone()
            .loop_region(0.0..)
            .playback_rate(rate);

        self.set_volume(gain);

        match self.track.play(data) {
            Ok(handle) => self.handle = Some(handle),
            Err(error) => eprintln!("не удалось запустить трек '{}': {error}", track.name),
        }
    }

    fn set_rate(&mut self, rate: f64) {
        if let Some(handle) = &mut self.handle {
            handle.set_playback_rate(rate, music_tween());
        }
    }

    fn set_volume(&mut self, gain: f32) {
        self.track.set_volume(gain_to_db(gain), music_tween());
    }

    fn stop(&mut self) {
        if let Some(mut handle) = self.handle.take() {
            handle.stop(music_tween());
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
struct KiraBackend {
    // Сначала звуковые хэндлы и треки, потом менеджер: они не должны пережить канал команд.
    loop_handle: Option<StaticSoundHandle>,
    music: Option<KiraMusic>,
    sfx_track: TrackHandle,
    // Менеджер держим живым: треки и хэндлы шлют команды в его рендерер.
    _manager: KiraAudioManager<kira::DefaultBackend>,
    sounds: [StaticSoundData; SOUND_COUNT],
}

#[cfg(not(target_arch = "wasm32"))]
impl KiraBackend {
    fn play(&mut self, id: SoundId, rate: f64, gain: f32) {
        let data = self.sounds[id as usize]
            .clone()
            .playback_rate(rate)
            .volume(gain_to_db(gain));

        if let Err(error) = self.sfx_track.play(data) {
            eprintln!("не удалось проиграть звук: {error}");
        }
    }

    // Общая громкость управляет только SFX: музыка живёт на своём канале.
    fn set_sfx_volume(&mut self, volume: f32) {
        self.sfx_track
            .set_volume(gain_to_db(volume), kira::Tween::default());
    }

    fn start_loop(&mut self, id: SoundId, gain: f32) {
        self.stop_loop();

        let data = self.sounds[id as usize]
            .clone()
            .loop_region(0.0..)
            .volume(gain_to_db(gain));

        match self.sfx_track.play(data) {
            Ok(handle) => self.loop_handle = Some(handle),
            Err(error) => eprintln!("не удалось запустить луп замедления: {error}"),
        }
    }

    fn set_loop_gain(&mut self, gain: f32) {
        if let Some(handle) = &mut self.loop_handle {
            handle.set_volume(gain_to_db(gain), kira::Tween::default());
        }
    }

    fn stop_loop(&mut self) {
        if let Some(mut handle) = self.loop_handle.take() {
            handle.stop(kira::Tween::default());
        }
    }

    fn play_music(&mut self, track: &'static MusicTrack, rate: f64, gain: f32) {
        if let Some(music) = &mut self.music {
            music.play(track, rate, gain);
        }
    }

    fn stop_music(&mut self) {
        if let Some(music) = &mut self.music {
            music.stop();
        }
    }

    fn set_music_rate(&mut self, rate: f64) {
        if let Some(music) = &mut self.music {
            music.set_rate(rate);
        }
    }

    fn set_music_volume(&mut self, gain: f32) {
        if let Some(music) = &mut self.music {
            music.set_volume(gain);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn load_kira_backend() -> Option<KiraBackend> {
    let mut manager =
        match KiraAudioManager::<kira::DefaultBackend>::new(AudioManagerSettings::default()) {
            Ok(manager) => manager,
            Err(error) => {
                eprintln!("звук отключён: не удалось запустить аудиовыход: {error}");
                return None;
            }
        };

    let sounds = match load_sounds() {
        Ok(sounds) => sounds,
        Err(error) => {
            eprintln!("звук отключён: {error}");
            return None;
        }
    };

    let sfx_track = match manager.add_sub_track(TrackBuilder::new()) {
        Ok(track) => track,
        Err(error) => {
            eprintln!("звук отключён: не удалось создать SFX-канал: {error}");
            return None;
        }
    };

    let music = match manager.add_sub_track(TrackBuilder::new()) {
        Ok(track) => Some(KiraMusic {
            handle: None,
            track,
            cache: HashMap::new(),
        }),
        Err(error) => {
            eprintln!("музыка отключена: не удалось создать канал: {error}");
            None
        }
    };

    Some(KiraBackend {
        loop_handle: None,
        music,
        sfx_track,
        _manager: manager,
        sounds,
    })
}

#[cfg(target_arch = "wasm32")]
fn load_web_backend() -> Option<crate::web_audio::WebAudio> {
    let sounds = match load_sounds() {
        Ok(sounds) => sounds,
        Err(error) => {
            eprintln!("звук отключён: {error}");
            return None;
        }
    };

    match crate::web_audio::WebAudio::new(&sounds) {
        Ok(backend) => Some(backend),
        Err(error) => {
            eprintln!("звук отключён: {error}");
            None
        }
    }
}

enum AudioBackend {
    #[cfg(not(target_arch = "wasm32"))]
    Kira(KiraBackend),
    #[cfg(target_arch = "wasm32")]
    Web(crate::web_audio::WebAudio),
}

impl AudioBackend {
    fn play(&mut self, id: SoundId, rate: f64, gain: f32) {
        match self {
            #[cfg(not(target_arch = "wasm32"))]
            AudioBackend::Kira(backend) => backend.play(id, rate, gain),
            #[cfg(target_arch = "wasm32")]
            AudioBackend::Web(backend) => backend.play(id as u32, rate, gain),
        }
    }

    fn set_sfx_volume(&mut self, volume: f32) {
        match self {
            #[cfg(not(target_arch = "wasm32"))]
            AudioBackend::Kira(backend) => backend.set_sfx_volume(volume),
            #[cfg(target_arch = "wasm32")]
            AudioBackend::Web(backend) => backend.set_sfx_volume(volume),
        }
    }

    fn start_loop(&mut self, id: SoundId, gain: f32) {
        match self {
            #[cfg(not(target_arch = "wasm32"))]
            AudioBackend::Kira(backend) => backend.start_loop(id, gain),
            #[cfg(target_arch = "wasm32")]
            AudioBackend::Web(backend) => backend.start_loop(id as u32, gain),
        }
    }

    fn set_loop_gain(&mut self, gain: f32) {
        match self {
            #[cfg(not(target_arch = "wasm32"))]
            AudioBackend::Kira(backend) => backend.set_loop_gain(gain),
            #[cfg(target_arch = "wasm32")]
            AudioBackend::Web(backend) => backend.set_loop_gain(gain),
        }
    }

    fn stop_loop(&mut self) {
        match self {
            #[cfg(not(target_arch = "wasm32"))]
            AudioBackend::Kira(backend) => backend.stop_loop(),
            #[cfg(target_arch = "wasm32")]
            AudioBackend::Web(backend) => backend.stop_loop(),
        }
    }

    fn play_music(&mut self, track: &'static MusicTrack, rate: f64, gain: f32) {
        match self {
            #[cfg(not(target_arch = "wasm32"))]
            AudioBackend::Kira(backend) => backend.play_music(track, rate, gain),
            #[cfg(target_arch = "wasm32")]
            AudioBackend::Web(backend) => backend.play_music(track, rate, gain),
        }
    }

    fn stop_music(&mut self) {
        match self {
            #[cfg(not(target_arch = "wasm32"))]
            AudioBackend::Kira(backend) => backend.stop_music(),
            #[cfg(target_arch = "wasm32")]
            AudioBackend::Web(backend) => backend.stop_music(),
        }
    }

    fn set_music_rate(&mut self, rate: f64) {
        match self {
            #[cfg(not(target_arch = "wasm32"))]
            AudioBackend::Kira(backend) => backend.set_music_rate(rate),
            #[cfg(target_arch = "wasm32")]
            AudioBackend::Web(backend) => backend.set_music_rate(rate),
        }
    }

    fn set_music_volume(&mut self, gain: f32) {
        match self {
            #[cfg(not(target_arch = "wasm32"))]
            AudioBackend::Kira(backend) => backend.set_music_volume(gain),
            #[cfg(target_arch = "wasm32")]
            AudioBackend::Web(backend) => backend.set_music_volume(gain),
        }
    }
}

fn load_backend() -> Option<AudioBackend> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        load_kira_backend().map(AudioBackend::Kira)
    }

    #[cfg(target_arch = "wasm32")]
    {
        load_web_backend().map(AudioBackend::Web)
    }
}

pub struct AudioManager {
    volume: f32,
    music_volume: f32,
    current_music: Option<&'static str>,
    duck: f32,
    time_loop_playing: bool,
    time_loop_fade: f32,
    repeat_guards: [f32; SOUND_COUNT],
    slow_playback: bool,
    backend: Option<AudioBackend>,
}

impl AudioManager {
    pub async fn load() -> Self {
        let backend = load_backend();

        let mut manager = Self {
            volume: DEFAULT_VOLUME,
            music_volume: DEFAULT_MUSIC_VOLUME,
            current_music: None,
            duck: 1.0,
            time_loop_playing: false,
            time_loop_fade: 0.0,
            repeat_guards: [0.0; SOUND_COUNT],
            slow_playback: false,
            backend,
        };

        manager.apply_volume();
        manager.set_music(None);
        manager
    }

    // Включает трек по имени. None останавливает музыку.
    pub fn set_music(&mut self, track: Option<&'static str>) {
        if self.current_music == track {
            return;
        }
        self.current_music = track;

        let Some(name) = track else {
            if let Some(backend) = &mut self.backend {
                backend.stop_music();
            }
            return;
        };

        let Some(track) = find_music_track(name) else {
            eprintln!("музыкальный трек '{name}' не найден в assets/music");
            if let Some(backend) = &mut self.backend {
                backend.stop_music();
            }
            return;
        };

        let rate = if self.slow_playback {
            SLOW_PLAYBACK_RATE
        } else {
            1.0
        };

        if let Some(backend) = &mut self.backend {
            backend.play_music(track, rate, self.music_volume);
        }
    }

    // Отдельная громкость музыки: не зависит от set_volume.
    pub fn set_music_volume(&mut self, volume: f32) {
        self.music_volume = volume.clamp(0.0, 1.0);

        if let Some(backend) = &mut self.backend {
            backend.set_music_volume(self.music_volume);
        }
    }

    pub fn play(&mut self, sound: GameSound) {
        if self.volume <= 0.0 {
            return;
        }

        let gain = self.duck;
        if gain <= 0.0 {
            return;
        }

        let Some(backend) = &mut self.backend else {
            return;
        };

        let id = sound.slot();
        let repeat_guard = id.repeat_guard();
        if repeat_guard > 0.0 {
            let guard = &mut self.repeat_guards[id as usize];
            if *guard > 0.0 {
                return;
            }
            *guard = repeat_guard;
        }

        let playback_rate = if self.slow_playback {
            SLOW_PLAYBACK_RATE
        } else {
            1.0
        };

        backend.play(id, playback_rate, gain);
    }

    // Сюжетные звуки не должны растягиваться замедлением: помехи
    // переключения локации обязаны совпасть со сменой карты по времени.
    pub fn play_normal(&mut self, sound: GameSound) {
        if self.volume <= 0.0 {
            return;
        }

        let Some(backend) = &mut self.backend else {
            return;
        };

        backend.play(sound.slot(), 1.0, 1.0);
    }

    // Общая громкость SFX: музыка живёт на отдельном канале.
    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
        self.apply_volume();
    }

    fn apply_volume(&mut self) {
        if let Some(backend) = &mut self.backend {
            backend.set_sfx_volume(self.volume);
        }
    }

    pub fn update(&mut self, time_manager: &TimeManager) {
        let real_dt = time_manager.real_dt;

        for guard in &mut self.repeat_guards {
            *guard = (*guard - real_dt).max(0.0);
        }

        let was_slowed = self.slow_playback;
        self.slow_playback = time_manager.time_slowed;

        if self.slow_playback != was_slowed {
            let rate = if self.slow_playback {
                SLOW_PLAYBACK_RATE
            } else {
                1.0
            };

            if let Some(backend) = &mut self.backend {
                backend.set_music_rate(rate);
            }
        }

        let duck_target = if time_manager.time_slowed {
            DUCK_VOLUME
        } else {
            1.0
        };
        let duck_step = (DUCK_SPEED * real_dt).min(1.0);
        self.duck += (duck_target - self.duck) * duck_step;

        if time_manager.time_slowed {
            if !self.time_loop_playing {
                self.time_loop_playing = true;
                self.time_loop_fade = 0.0;

                if let Some(backend) = &mut self.backend {
                    backend.play(SoundId::TimeEnter, 1.0, TIME_ENTER_VOLUME);
                    backend.start_loop(SoundId::TimeLoop, 0.0);
                }
            }

            self.time_loop_fade = (self.time_loop_fade + real_dt / TIME_LOOP_FADE_IN).min(1.0);

            if let Some(backend) = &mut self.backend {
                backend.set_loop_gain(TIME_LOOP_VOLUME * self.time_loop_fade);
            }
        } else if self.time_loop_playing {
            self.time_loop_fade -= real_dt / TIME_LOOP_FADE_OUT;

            if self.time_loop_fade <= 0.0 {
                self.time_loop_playing = false;
                self.time_loop_fade = 0.0;

                if let Some(backend) = &mut self.backend {
                    backend.stop_loop();
                    backend.play(SoundId::TimeExit, 1.0, TIME_EXIT_VOLUME);
                }
            } else if let Some(backend) = &mut self.backend {
                backend.set_loop_gain(TIME_LOOP_VOLUME * self.time_loop_fade);
            }
        }
    }
}
