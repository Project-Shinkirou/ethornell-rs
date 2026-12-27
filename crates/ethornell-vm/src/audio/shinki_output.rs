//! Kira 0.8 pulls a single stereo frame per call. CoreKit clocks whole blocks.
use super::NativeBackend;
use kira::manager::backend::{Backend, Renderer};
use shinki_emu_kira_output::Clock;

pub enum PlatformBackend {
    Native(NativeBackend),
    Null(Option<Clock>),
}

impl Backend for PlatformBackend {
    type Settings = <NativeBackend as Backend>::Settings;
    type Error = String;

    fn setup(settings: Self::Settings) -> Result<(Self, u32), String> {
        if shinki_emu_kira_output::requested() {
            return Ok((Self::Null(None), Clock::SAMPLE_RATE));
        }
        let (backend, rate) = NativeBackend::setup(settings).map_err(|e| format!("{e:?}"))?;
        Ok((Self::Native(backend), rate))
    }

    fn start(&mut self, mut renderer: Renderer) -> Result<(), String> {
        match self {
            Self::Native(backend) => backend.start(renderer).map_err(|e| format!("{e:?}")),
            Self::Null(slot) => {
                if slot.is_some() {
                    return Err("Kira output already started".into());
                }
                *slot = Some(Clock::start(move |pcm| {
                    renderer.on_start_processing();
                    for frame in pcm.chunks_exact_mut(2) {
                        let sample = renderer.process();
                        frame.copy_from_slice(&[sample.left, sample.right]);
                    }
                })?);
                Ok(())
            }
        }
    }
}

#[cfg(any(target_os = "android", target_os = "ios"))]
impl PlatformBackend {
    pub(super) fn ready(&mut self) -> Result<bool, String> {
        match self {
            Self::Native(backend) => backend.ready(),
            Self::Null(clock) => Ok(clock.is_some()),
        }
    }
}
