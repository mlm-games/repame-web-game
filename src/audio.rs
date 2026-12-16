//! Synth SFX playback over `repame-audio`: games describe their cues (name,
//! index, synth spec) through [`AudioCue`]; the director installs variation
//! sets, tames the master channel for mute/ads, and plays by name.

use std::marker::PhantomData;

use repame_audio::{Audio, AudioChannel, CueDef, CueSpec, Variation, db_to_linear};
use repame_sim::rng::{Rng as _, SimRng};

pub const RATE: u32 = 22050;
pub const VARIATIONS: usize = 2;
pub const SFX_DB: f32 = -6.0;

/// The tuning table's `decay` is a rate on the cue's own timeline: the envelope
/// falls to `1/e` after `1 / (DECAY_RATE * decay)` of the cue.
pub const DECAY_RATE: f32 = 40.0;

pub trait AudioCue: Copy + 'static {
    const ALL: &'static [Self];
    const VARIATIONS: usize = 2;
    const SFX_DB: f32 = -6.0;

    fn name(self) -> &'static str;
    /// Stable per-cue index for the seeded variation jitter; the fieldless
    /// enum discriminant in games.
    fn index(self) -> u64;
    fn spec(self, jitter: f32, noise_seed: u64) -> CueSpec;

    fn cooldown_ms(self) -> u64 {
        45
    }

    fn max_voices(self) -> usize {
        4
    }
}

pub struct AudioDirector<C: AudioCue> {
    audio: Audio,
    muted: bool,
    _cue: PhantomData<fn() -> C>,
}

impl<C: AudioCue> AudioDirector<C> {
    pub fn new(muted: bool) -> Self {
        let mut audio = match Audio::try_init() {
            Ok(audio) => audio,
            Err(error) => {
                log::warn!("repame-web-game: audio unavailable ({error}); continuing silent");
                Audio::noop()
            }
        };
        install_audio::<C>(&mut audio);
        let mut director = Self {
            audio,
            muted: false,
            _cue: PhantomData,
        };
        director.set_muted(muted);
        director
    }

    pub fn play(&mut self, cue: C) {
        self.audio.play(cue.name());
    }

    pub fn update(&mut self, dt: f32) {
        self.audio.update(dt);
    }

    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
        self.audio
            .set_channel(AudioChannel::Master, if muted { 0.0 } else { 1.0 });
    }

    pub fn muted(&self) -> bool {
        self.muted
    }
}

fn install_audio<C: AudioCue>(audio: &mut Audio) {
    for cue in C::ALL {
        let cue = *cue;
        let specs: Vec<CueSpec> = (0..C::VARIATIONS)
            .map(|v| {
                let seed = 0xB1EE + cue.index() * 691 + v as u64 * 7919;
                let mut rng = SimRng::seeded(seed);
                cue.spec(0.98 + 0.04 * rng.unit_f32(), seed)
            })
            .collect();
        let def = CueDef {
            bus: AudioChannel::Sfx,
            gain: db_to_linear(C::SFX_DB),
            cooldown_ms: cue.cooldown_ms(),
            max_voices: cue.max_voices(),
            pitch_wobble: 0.0,
            variation: Variation::RoundRobin,
        };
        if let Err(error) = audio.load_synth(cue.name(), def, &specs) {
            log::warn!("repame-web-game: cue {}: {error}", cue.name());
        }
    }
}
