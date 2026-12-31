//! WASAPI platform contracts. No wasapi crate, no Windows APIs.

mod error;
mod metrics;

pub use error::WasapiError;
pub use metrics::{CapturePipelineMetrics, NOMINAL_CAPTURE_FPS};

pub const SAMPLE_RATE: u32 = 44100;
pub const PCM_FRAME_SAMPLES: usize = 352 * 2;

pub type FramePcm = [i16; PCM_FRAME_SAMPLES];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SampleKind {
    Float,
    Int,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderDevice {
    pub id: String,
    pub name: String,
    pub is_default: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureDevice {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaptureSource {
    LoopbackRender { render_device_id: Option<String> },
    RecordingDevice { device_id: Option<String> },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MixInfo {
    pub sample_rate: u32,
    pub channels: usize,
    pub blockalign: usize,
    pub sample_kind: SampleKind,
    pub default_period_us: i64,
    pub min_period_us: i64,
}

pub trait Capture {
    fn start(&mut self, source: CaptureSource) -> Result<(), WasapiError>;
    fn read_frame(&mut self) -> Result<FramePcm, WasapiError>;
    fn stop(&mut self) -> Result<(), WasapiError>;
}

pub trait Render {
    fn start(&mut self, device_id: Option<String>) -> Result<(), WasapiError>;
    fn write_frame(&mut self, frame: &FramePcm) -> Result<(), WasapiError>;
    fn stop(&mut self) -> Result<(), WasapiError>;
}

pub trait DeviceList {
    fn list_render_devices(&self) -> Result<Vec<RenderDevice>, WasapiError>;
    fn list_capture_devices(&self) -> Result<Vec<CaptureDevice>, WasapiError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeCapture {
        started: bool,
    }

    impl Capture for FakeCapture {
        fn start(&mut self, _source: CaptureSource) -> Result<(), WasapiError> {
            self.started = true;
            Ok(())
        }
        fn read_frame(&mut self) -> Result<FramePcm, WasapiError> {
            if !self.started {
                return Err(WasapiError::NotStarted);
            }
            Ok([0; PCM_FRAME_SAMPLES])
        }
        fn stop(&mut self) -> Result<(), WasapiError> {
            self.started = false;
            Ok(())
        }
    }

    #[test]
    fn capture_read_frame_after_start_returns_pcm() {
        let mut cap = FakeCapture { started: false };
        cap.start(CaptureSource::LoopbackRender {
            render_device_id: None,
        })
        .unwrap();
        let frame = cap.read_frame().unwrap();
        assert_eq!(frame.len(), PCM_FRAME_SAMPLES);
    }
}
