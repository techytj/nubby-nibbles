use crate::{AudioContext, PlaySoundParams};

use std::cell::Cell;
use std::convert::TryInto;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc;

enum AudioMessage {
    AddSound(u32, Arc<[i16]>),
    Play(u32, u32, bool, f32),
    Stop(u32),
    StopAll(u32),
    SetVolume(u32, f32),
    SetVolumeAll(u32, f32),
    Delete(u32),
}

#[derive(Debug)]
pub struct SoundState {
    sound_id: u32,
    play_id: u32,
    sample: usize,
    data: Arc<[i16]>,
    looped: bool,
    volume: f32,
    /// patched: where the volume is now (it glides to `volume`, so changes don't click)
    now: f32,
    /// patched: fading out, to be taken away when it's silent
    ending: bool,
}

impl SoundState {
    fn get_samples(&mut self, n: usize) -> &[i16] {
        let data = &self.data[self.sample..];

        self.sample += n;

        match data.get(..n) {
            Some(data) => data,
            None => data,
        }
    }

    fn rewind(&mut self) {
        self.sample = 0;
    }
}

pub struct Mixer {
    rx: mpsc::Receiver<AudioMessage>,
    sounds: HashMap<u32, Arc<[i16]>>,
    mixer_state: Vec<SoundState>,
}

pub struct MixerBuilder {
    rx: mpsc::Receiver<AudioMessage>,
}

pub struct MixerControl {
    tx: mpsc::Sender<AudioMessage>,
    sound_id: Cell<u32>,
    play_id: Cell<u32>,
}

pub struct Playback {
    play_id: u32,
}

impl Playback {
    pub fn stop(self, ctx: &AudioContext) {
        ctx.mixer_ctrl.send(AudioMessage::Stop(self.play_id));
    }

    pub fn set_volume(&self, ctx: &AudioContext, volume: f32) {
        ctx.mixer_ctrl
            .send(AudioMessage::SetVolume(self.play_id, volume));
    }
}

impl MixerControl {
    pub fn load(&self, data: &[u8]) -> u32 {
        let sound_id = self.sound_id.get();

        let samples = samples_of(data);

        self.tx
            .send(crate::mixer::AudioMessage::AddSound(sound_id, samples))
            .unwrap_or_else(|_| println!("Audio thread died"));
        self.sound_id.set(sound_id + 1);

        sound_id
    }

    pub fn play(&self, sound_id: u32, params: PlaySoundParams) -> Playback {
        let play_id = self.play_id.get();

        self.send(AudioMessage::Play(
            sound_id,
            play_id,
            params.looped,
            params.volume,
        ));

        self.play_id.set(play_id + 1);

        Playback { play_id }
    }

    pub fn stop(&self, play_id: u32) {
        self.send(AudioMessage::Stop(play_id));
    }

    pub fn stop_all(&self, sound_id: u32) {
        self.send(AudioMessage::StopAll(sound_id));
    }

    pub fn set_volume_all(&self, sound_id: u32, volume: f32) {
        self.send(AudioMessage::SetVolumeAll(sound_id, volume));
    }

    pub fn delete(&self, sound_id: u32) {
        self.send(AudioMessage::Delete(sound_id));
    }

    fn send(&self, message: AudioMessage) {
        self.tx
            .send(message)
            .unwrap_or_else(|_| println!("Audio thread died"))
    }
}

impl MixerBuilder {
    pub fn build(self) -> Mixer {
        Mixer {
            rx: self.rx,
            sounds: HashMap::new(),
            mixer_state: vec![],
        }
    }
}

impl Mixer {
    pub fn new() -> (MixerBuilder, MixerControl) {
        let (tx, rx) = mpsc::channel();

        (
            MixerBuilder { rx },
            MixerControl {
                tx,
                sound_id: Cell::new(0),
                play_id: Cell::new(0),
            },
        )
    }

    pub fn fill_audio_buffer(&mut self, buffer: &mut [f32], frames: usize) {
        while let Ok(message) = self.rx.try_recv() {
            match message {
                AudioMessage::AddSound(id, data) => {
                    self.sounds.insert(id, data);
                }
                AudioMessage::Play(sound_id, play_id, looped, volume) => {
                    if let Some(data) = self.sounds.get(&sound_id) {
                        self.mixer_state.push(SoundState {
                            sound_id,
                            play_id,
                            sample: 0,
                            data: data.clone(),
                            looped,
                            volume,
                            now: volume,
                            ending: false,
                        });
                    }
                }
                AudioMessage::Stop(play_id) => {
                    if let Some(i) = self.mixer_state.iter().position(|s| s.play_id == play_id) {
                        self.mixer_state.swap_remove(i);
                    }
                }
                AudioMessage::StopAll(sound_id) => {
                    for sound in self.mixer_state.iter_mut().filter(|s| s.sound_id == sound_id) {
                        sound.volume = 0.0;
                        sound.ending = true;
                    }
                }
                AudioMessage::SetVolume(play_id, volume) => {
                    if let Some(sound) = self.mixer_state.iter_mut().find(|s| s.play_id == play_id)
                    {
                        sound.volume = volume;
                    }
                }
                AudioMessage::SetVolumeAll(sound_id, volume) => {
                    for sound in self
                        .mixer_state
                        .iter_mut()
                        .filter(|s| s.sound_id == sound_id && !s.ending)
                    {
                        sound.volume = volume;
                    }
                }
                AudioMessage::Delete(sound_id) => {
                    for i in (0..self.mixer_state.len()).rev() {
                        if self.mixer_state[i].sound_id == sound_id {
                            self.mixer_state.swap_remove(i);
                        }
                    }
                    self.sounds.remove(&sound_id);
                }
            }
        }

        // zeroize the buffer
        buffer.fill(0.0);

        // Note: Doing manual iteration so we can remove sounds that finished playing
        let mut i = 0;

        while let Some(sound) = self.mixer_state.get_mut(i) {
            // patched: samples are kept as 16-bit (half the memory), and the volume glides to
            // where it's wanted instead of jumping (about 6 ms from silent to full)
            let target = sound.volume / 32768.0;
            let mut volume = sound.now / 32768.0;
            let most = 1.0 / 32768.0 / 256.0;
            let mut remainder = buffer.len();

            loop {
                let from = buffer.len() - remainder;
                let samples = sound.get_samples(remainder);

                if volume == target {
                    for (b, s) in buffer[from..].iter_mut().zip(samples) {
                        *b += *s as f32 * volume;
                    }
                } else {
                    for (b, s) in buffer[from..].chunks_mut(2).zip(samples.chunks(2)) {
                        volume += (target - volume).max(-most).min(most);
                        for (b, s) in b.iter_mut().zip(s) {
                            *b += *s as f32 * volume;
                        }
                    }
                }

                remainder -= samples.len();

                if remainder > 0 && sound.looped {
                    sound.rewind();
                    continue;
                }

                break;
            }
            sound.now = volume * 32768.0;
            if sound.ending && volume == 0.0 {
                remainder = 1;
            }

            if remainder > 0 {
                self.mixer_state.swap_remove(i);
            } else {
                i += 1;
            }
        }

        // patched: many loud sounds at once round off softly instead of crackling
        for b in buffer.iter_mut() {
            let a = b.abs();
            if a > 0.8 {
                let over = (a - 0.8) / 0.2;
                *b = (0.8 + 0.2 * over / (1.0 + over)).copysign(*b);
            }
        }
    }
}

/// patched: samples got ready on another thread (16-bit, stereo, 44.1 kHz, left then right).
/// What comes back stands in for the sound's file: give it to `Sound::load`.
pub fn prepared(samples: Vec<i16>) -> Vec<u8> {
    let mut shelf = shelf();
    shelf.0 += 1;
    let id = shelf.0;
    shelf.1.push((id, samples.into()));
    let mut ticket = b"READYPCM".to_vec();
    ticket.extend_from_slice(&id.to_le_bytes());
    ticket
}

type Shelf = (u64, Vec<(u64, Arc<[i16]>)>);
fn shelf() -> std::sync::MutexGuard<'static, Shelf> {
    static SHELF: std::sync::Mutex<Shelf> = std::sync::Mutex::new((0, Vec::new()));
    SHELF.lock().unwrap_or_else(|e| e.into_inner())
}

fn samples_of(data: &[u8]) -> Arc<[i16]> {
    if data.len() == 16 && &data[..8] == b"READYPCM" {
        let id = u64::from_le_bytes(data[8..].try_into().unwrap());
        let mut shelf = shelf();
        if let Some(i) = shelf.1.iter().position(|s| s.0 == id) {
            return shelf.1.swap_remove(i).1;
        }
    }
    let samples = load_samples_from_file(data).unwrap();
    samples.iter().map(|s| (s.max(-1.0).min(1.0) * 32767.0) as i16).collect::<Vec<i16>>().into()
}

/// Parse ogg/wav/etc and get  resampled to 44100, 2 channel data
pub fn load_samples_from_file(bytes: &[u8]) -> Result<Vec<f32>, ()> {
    // patched: plain 16-bit stereo 44.1 kHz WAV (everything Horizon Breaker makes) is
    // converted in one tight loop instead of sample by sample through audrey
    if let Some(v) = fast_wav(bytes) {
        return Ok(v);
    }
    let mut audio_stream = {
        let file = std::io::Cursor::new(bytes);
        audrey::Reader::new(file).unwrap()
    };

    let description = audio_stream.description();
    let channels_count = description.channel_count();
    assert!(channels_count == 1 || channels_count == 2);

    let mut frames: Vec<f32> = Vec::with_capacity(4096);
    let mut samples_iterator = audio_stream
        .samples::<f32>()
        .map(std::result::Result::unwrap);

    // audrey's frame docs: "TODO: Should consider changing this behaviour to check the audio file's actual number of channels and automatically convert to F's number of channels while reading".
    // lets fix this TODO here
    if channels_count == 1 {
        frames.extend(samples_iterator.flat_map(|sample| [sample, sample]));
    } else if channels_count == 2 {
        frames.extend(samples_iterator);
    }

    let sample_rate = description.sample_rate();

    // stupid nearest-neighbor resampler
    if sample_rate != 44100 {
        let mut new_length = ((44100 as f32 / sample_rate as f32) * frames.len() as f32) as usize;

        // `new_length` must be an even number
        new_length -= new_length % 2;

        let mut resampled = vec![0.0; new_length];

        for (n, sample) in resampled.chunks_exact_mut(2).enumerate() {
            let ix = 2 * ((n as f32 / new_length as f32) * frames.len() as f32) as usize;
            sample[0] = frames[ix];
            sample[1] = frames[ix + 1];
        }
        return Ok(resampled);
    }

    Ok(frames)
}

/// patched: a canonical 44-byte-header PCM WAV, 16-bit, 2 channels, 44100 Hz.
fn fast_wav(b: &[u8]) -> Option<Vec<f32>> {
    let u16_at = |i: usize| u16::from_le_bytes([b[i], b[i + 1]]);
    let u32_at = |i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
    if b.len() < 44 || &b[0..4] != b"RIFF" || &b[8..16] != b"WAVEfmt " || &b[36..40] != b"data" {
        return None;
    }
    if u32_at(16) != 16 || u16_at(20) != 1 || u16_at(22) != 2 || u32_at(24) != 44100 || u16_at(34) != 16 {
        return None;
    }
    let data = &b[44..(44 + u32_at(40) as usize).min(b.len())];
    Some(data.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0).collect())
}
