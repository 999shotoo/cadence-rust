use rodio::{ChannelCount, SampleRate, Source, source::SeekError};
use std::{sync::mpsc, time::Duration};

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct MixerSettings {
    pub enabled: bool,
    pub seconds: u8,
    pub equal_power: bool,
    pub smooth_skips: bool,
}
impl Default for MixerSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            seconds: 5,
            equal_power: true,
            smooth_skips: false,
        }
    }
}
impl MixerSettings {
    pub fn overlap(self, current: f32, next: f32) -> f32 {
        if !self.enabled || current <= 0. || next <= 0. {
            return 0.;
        }
        (self.seconds.clamp(1, 12) as f32)
            .min(current * 0.5)
            .min(next * 0.5)
    }
}

#[derive(Clone, Copy)]
pub struct Fade {
    pub seconds: f32,
    pub equal_power: bool,
}
impl Fade {
    fn gain(self, progress: f32) -> f32 {
        if self.equal_power {
            (progress * std::f32::consts::FRAC_PI_2).sin()
        } else {
            progress
        }
    }
}
pub enum Command {
    FadeOut(Fade),
    FullVolume,
}

// The envelope advances once per audio frame. Pausing the source also pauses
// the fade, and minimizing the window does not change its resolution.
pub struct Envelope<S> {
    source: S,
    commands: mpsc::Receiver<Command>,
    fade: Fade,
    outgoing: bool,
    frame: u64,
    frames: u64,
    channel: u16,
    level: f32,
    initial: f32,
}
impl<S: Source> Envelope<S> {
    pub fn new(source: S, fade: Fade) -> (Self, mpsc::Sender<Command>) {
        let (tx, commands) = mpsc::channel();
        let frames = (fade.seconds * source.sample_rate().get() as f32).round() as u64;
        (
            Self {
                source,
                commands,
                fade,
                outgoing: false,
                frame: 0,
                frames,
                channel: 0,
                level: if frames == 0 { 1. } else { 0. },
                initial: 1.,
            },
            tx,
        )
    }
    fn reset(&mut self) {
        self.frames = 0;
        self.frame = 0;
        self.outgoing = false;
        self.level = 1.;
        self.initial = 1.;
    }
    fn advance(&mut self) {
        if self.frame % 64 == 0 {
            while let Ok(cmd) = self.commands.try_recv() {
                match cmd {
                    Command::FullVolume => self.reset(),
                    Command::FadeOut(fade) => {
                        self.initial = self.level;
                        self.fade = fade;
                        self.frame = 0;
                        self.frames =
                            (fade.seconds * self.sample_rate().get() as f32).round() as u64;
                        self.outgoing = true;
                    }
                }
            }
        }
        if self.frame < self.frames {
            let t = self.frame as f32 / self.frames as f32;
            self.level = self.initial * self.fade.gain(if self.outgoing { 1. - t } else { t });
        } else {
            self.level = if self.outgoing { 0. } else { 1. };
        }
        self.frame += 1;
    }
}
impl<S: Source> Iterator for Envelope<S> {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        let value = self.source.next()?;
        if self.channel == 0 {
            self.advance();
        }
        self.channel += 1;
        if self.channel >= self.channels().get() {
            self.channel = 0
        }
        Some(value * self.level)
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.source.size_hint()
    }
}
impl<S: Source> Source for Envelope<S> {
    fn current_span_len(&self) -> Option<usize> {
        self.source.current_span_len()
    }
    fn channels(&self) -> ChannelCount {
        self.source.channels()
    }
    fn sample_rate(&self) -> SampleRate {
        self.source.sample_rate()
    }
    fn total_duration(&self) -> Option<Duration> {
        self.source.total_duration()
    }
    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        self.source.try_seek(pos)?;
        self.reset();
        self.channel = 0;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rodio::buffer::SamplesBuffer;
    #[test]
    fn stereo_envelopes_are_complementary() {
        for equal_power in [true, false] {
            let source = || {
                SamplesBuffer::new(
                    2.try_into().unwrap(),
                    48000.try_into().unwrap(),
                    vec![1f32; 96004],
                )
            };
            let fade = Fade {
                seconds: 1.,
                equal_power,
            };
            let (mut incoming, _) = Envelope::new(source(), fade);
            let (mut outgoing, tx) = Envelope::new(
                source(),
                Fade {
                    seconds: 0.,
                    equal_power,
                },
            );
            tx.send(Command::FadeOut(fade)).unwrap();
            for frame in 0..=48000 {
                let a = incoming.next().unwrap();
                let b = outgoing.next().unwrap();
                assert_eq!(a, incoming.next().unwrap());
                assert_eq!(b, outgoing.next().unwrap());
                let sum = if equal_power { a * a + b * b } else { a + b };
                assert!((sum - 1.).abs() < 0.00001);
                if frame == 0 {
                    assert_eq!((a, b), (0., 1.))
                }
                if frame == 48000 {
                    assert_eq!((a, b), (1., 0.))
                }
            }
        }
    }
    #[test]
    fn old_profile_and_short_tracks() {
        let mut lib: crate::Library = serde_json::from_str("{}").unwrap();
        assert_eq!(lib.mixer.overlap(180., 200.), 5.);
        assert_eq!(lib.mixer.overlap(4., 200.), 2.);
        assert_eq!(lib.mixer.overlap(200., 3.), 1.5);
        assert_eq!(lib.mixer.overlap(200., 0.), 0.);
        lib.mixer.enabled = false;
        lib.mixer.seconds = 9;
        lib.mixer.smooth_skips = true;
        lib.mixer.equal_power = false;
        lib.automatic_mix = false;
        let loaded: crate::Library =
            serde_json::from_slice(&serde_json::to_vec(&lib).unwrap()).unwrap();
        assert_eq!(loaded.mixer.overlap(180., 200.), 0.);
        assert_eq!(loaded.mixer.seconds, 9);
        assert!(loaded.mixer.smooth_skips);
        assert!(!loaded.mixer.equal_power && !loaded.automatic_mix);
    }
}
