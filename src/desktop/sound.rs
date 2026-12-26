//! The sound on its way to the loudspeakers: the system asks for it in a thread of its own.

use crate::Options;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BufferSize, Device, ErrorKind, FromSample, SampleFormat, SizedSample, Stream, StreamConfig};
use rustrally::diagnostics::log;
use rustrally::race::sounds::Sound;
use rustrally::sound::{CLASSIC_RATE, Player, files};
use rustrally::system::SoundCall;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard};

pub const ARCHIVE: &str = "MUSICS.BPA";

pub struct Loudspeakers {
    player: Arc<Mutex<Player>>,
    stream: Option<Stream>, // none: without sound
    rate: i32,
    is_lost: Arc<AtomicBool>, // the device was taken away
    has_effects: bool,
}

/// The classic rate if the device has it. Otherwise the sound is mixed for the rate of the device.
fn choose_format(device: &Device, rate: i32) -> Result<(StreamConfig, SampleFormat), cpal::Error> {
    const FORMATS: [SampleFormat; 2] = [SampleFormat::I16, SampleFormat::F32];
    let configs = device.supported_output_configs().map(Vec::from_iter).unwrap_or_default();
    for format in FORMATS {
        let is_wanted = |config: &&cpal::SupportedStreamConfigRange| config.channels() == 2 && config.sample_format() == format;
        let config = configs.iter().filter(is_wanted).find_map(|config| config.try_with_sample_rate(rate as u32));
        if let Some(config) = config {
            return Ok((config.config(), format));
        }
    }
    let config = device.default_output_config()?;
    Ok((config.config(), config.sample_format()))
}

fn open_stream<T: SizedSample + FromSample<i16>>(
    device: &Device,
    config: StreamConfig,
    player: Arc<Mutex<Player>>,
    is_lost: Arc<AtomicBool>,
) -> Result<Stream, cpal::Error> {
    let channels = config.channels as usize;
    let mut mixed = Vec::new();
    let write = move |output: &mut [T], _: &cpal::OutputCallbackInfo| {
        mixed.resize(output.len() / channels * 2, 0);
        player.lock().unwrap().mix(&mut mixed);
        for (frame, [left, right]) in output.chunks_exact_mut(channels).zip(mixed.as_chunks().0) {
            if let [one] = frame {
                *one = T::from_sample(((*left as i32 + *right as i32) / 2) as i16);
                continue;
            }
            frame.fill(T::EQUILIBRIUM);
            (frame[0], frame[1]) = (T::from_sample(*left), T::from_sample(*right));
        }
    };
    let report = move |error: cpal::Error| {
        if matches!(error.kind(), ErrorKind::DeviceNotAvailable | ErrorKind::StreamInvalidated) && !is_lost.swap(true, Relaxed) {
            log(&format!("sound: {error}"));
        }
    };
    let stream = device.build_output_stream(config, write, report, None)?;
    stream.play()?;
    Ok(stream)
}

impl Loudspeakers {
    pub fn new(options: &Options) -> Loudspeakers {
        let mut loudspeakers = Loudspeakers {
            player: Arc::new(Mutex::new(Player::new(CLASSIC_RATE))),
            stream: None,
            rate: CLASSIC_RATE,
            is_lost: Arc::default(),
            has_effects: !options.has_no_effects,
        };
        if !options.is_silent {
            loudspeakers.open();
        }
        loudspeakers
    }

    fn open(&mut self) {
        if let Err(error) = self.try_to_open() {
            log(&format!("sound: no audio device, playing without sound ({error})"));
        }
    }

    fn try_to_open(&mut self) -> Result<(), cpal::Error> {
        const FRAMES: u32 = 1024; // that are asked for at once, if the device can do it
        let device = cpal::default_host().default_output_device().ok_or(ErrorKind::DeviceNotAvailable)?;
        let (config, format) = choose_format(&device, self.rate)?;
        if config.sample_rate as i32 != self.rate {
            self.rate = config.sample_rate as i32;
            self.player = Arc::new(Mutex::new(Player::new(self.rate)));
        }
        let open = |buffer_size| {
            let config = StreamConfig { buffer_size, ..config };
            let (player, is_lost) = (self.player.clone(), self.is_lost.clone());
            match format {
                SampleFormat::I16 => open_stream::<i16>(&device, config, player, is_lost),
                SampleFormat::U16 => open_stream::<u16>(&device, config, player, is_lost),
                SampleFormat::I32 => open_stream::<i32>(&device, config, player, is_lost),
                SampleFormat::F32 => open_stream::<f32>(&device, config, player, is_lost),
                _ => Err(ErrorKind::UnsupportedConfig.into()),
            }
        };
        self.stream = Some(open(BufferSize::Fixed(FRAMES)).or_else(|_| open(BufferSize::Default))?);
        log(&format!("sound: {} Hz, {} channels, {format}", self.rate, config.channels));
        Ok(())
    }

    /// Another device goes on if one was taken away. The song starts again with the next screen if
    /// it has another rate.
    pub fn check(&mut self) {
        if self.is_lost.swap(false, Relaxed) {
            self.stream = None;
            self.open();
        }
    }

    fn player(&self) -> MutexGuard<'_, Player> {
        self.player.lock().unwrap()
    }

    /// The files come with their names.
    pub fn load(&mut self, (song_name, song): (&str, Vec<u8>), (effects_name, effects): (&str, Vec<u8>)) {
        if self.stream.is_none() {
            return;
        }
        let song = files::load_song(song);
        if song.is_none() {
            log(&format!("sound: {song_name} is not an S3M song"));
        }
        let effects = if self.has_effects { files::load_effects(effects) } else { Some(Vec::new()) };
        if effects.is_none() {
            log(&format!("sound: {effects_name} is not an XM sound bank"));
        }
        self.player().load(song, effects.unwrap_or_default());
    }

    pub fn call(&mut self, call: SoundCall) {
        let mut player = self.player();
        match call {
            SoundCall::Load { .. } => (), // see `load`
            SoundCall::Free => player.free(),
            SoundCall::PlaySong => player.play_song(),
            SoundCall::StopSong => player.stop_song(),
            SoundCall::SetSongPosition(position) => player.set_song_position(position),
            SoundCall::SetSongVolume(volume) => player.set_song_volume(volume),
            SoundCall::SetEffectsVolume(volume) => player.set_effects_volume(volume),
            SoundCall::SetVolume(volume) => player.set_volume(volume),
            SoundCall::Sound(Sound::Play { channel, number, volume, pitch }) => player.play(channel, number, volume, pitch),
            SoundCall::Sound(Sound::Change { channel, volume, pitch }) => player.change(channel, volume, pitch),
            SoundCall::Sound(Sound::Stop { channel }) => player.stop(channel),
        }
    }

    pub fn song_position(&self) -> i32 {
        self.player().song_position()
    }
}
