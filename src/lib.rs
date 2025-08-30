use std::{ffi::CString, path::Path};

use bitflags::bitflags;
pub use ggwave_sys as ffi;

type Str = &'static str;

#[derive(Debug)]
pub enum Error {
    InitError,
    EncodeError(Str),
    DecodeError(Str),
}

impl std::error::Error for Error {}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::InitError => write!(f, "Failed to initalize GGWave"),
            Error::EncodeError(message) => write!(f, "Encode error: {}", message),
            Error::DecodeError(message) => write!(f, "Decode error: {}", message),
        }
    }
}

pub type Result<T> = std::result::Result<T, Error>;

#[repr(C)]
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum SampleFormat {
    Undefined,
    U8,
    I8,
    U16,
    I16,
    F32,
}

impl From<u32> for SampleFormat {
    fn from(value: u32) -> Self {
        unsafe { std::mem::transmute(value) }
    }
}

impl From<SampleFormat> for u32 {
    fn from(value: SampleFormat) -> Self {
        unsafe { std::mem::transmute(value) }
    }
}

#[cfg(feature = "less_protocls")]
#[repr(C)]
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum ProtocolId {
    DtNormal,
    DtFast,
    DtFastest,
    MtNormal,
    MtFast,
    MtFastest,
}

#[cfg(not(feature = "less_protocls"))]
#[repr(C)]
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum ProtocolId {
    AudibleNormal,
    AudibleFast,
    AudibleFastest,
    UltrasoundNormal,
    UltrasoundFast,
    UltrasoundFastest,
    DtNormal,
    DtFast,
    DtFastest,
    MtNormal,
    MtFast,
    MtFastest,
}

impl Default for ProtocolId {
    #[cfg(feature = "less_protocls")]
    fn default() -> Self {
        ProtocolId::DtFast
    }

    #[cfg(not(feature = "less_protocls"))]
    fn default() -> Self {
        ProtocolId::AudibleFast
    }
}

impl From<u32> for ProtocolId {
    fn from(value: u32) -> Self {
        unsafe { std::mem::transmute(value) }
    }
}

impl From<ProtocolId> for u32 {
    fn from(value: ProtocolId) -> Self {
        unsafe { std::mem::transmute(value) }
    }
}

bitflags! {
    #[derive(Debug, Copy, Clone, Eq, PartialEq)]
    pub struct OperatingMode: u32 {
        const RX = ffi::GGWAVE_OPERATING_MODE_RX;
        const TX = ffi::GGWAVE_OPERATING_MODE_TX;
        const RX_AND_TX = ffi::GGWAVE_OPERATING_MODE_RX_AND_TX;
        const TX_ONLY_TONES = ffi::GGWAVE_OPERATING_MODE_TX_ONLY_TONES;
        const USE_DSS = ffi::GGWAVE_OPERATING_MODE_USE_DSS;
    }
}

#[derive(Debug, Copy, Clone)]
pub struct Parameters(ffi::ggwave_Parameters);

impl Parameters {
    pub fn payload_length(&self) -> i32 {
        self.0.payloadLength
    }

    pub fn set_payload_length(&mut self, length: i32) {
        self.0.payloadLength = length;
    }

    pub fn sample_rate_in(&self) -> f32 {
        self.0.sampleRateInp
    }

    pub fn set_sample_rate_in(&mut self, rate: f32) {
        self.0.sampleRateInp = rate;
    }

    pub fn sample_rate_out(&self) -> f32 {
        self.0.sampleRateOut
    }

    pub fn set_sample_rate_out(&mut self, rate: f32) {
        self.0.sampleRateOut = rate;
    }

    pub fn sample_rate(&self) -> f32 {
        self.0.sampleRate
    }

    pub fn set_sample_rate(&mut self, rate: f32) {
        self.0.sampleRate = rate;
    }

    pub fn samples_per_frame(&self) -> i32 {
        self.0.samplesPerFrame
    }

    pub fn set_samples_per_frame(&mut self, samples: i32) {
        self.0.samplesPerFrame = samples
    }

    pub fn sound_marker_threshold(&self) -> f32 {
        self.0.soundMarkerThreshold
    }

    pub fn set_sound_marker_threshold(&mut self, threshold: f32) {
        self.0.soundMarkerThreshold = threshold;
    }

    pub fn sample_format_in(&self) -> SampleFormat {
        SampleFormat::from(self.0.sampleFormatInp)
    }

    pub fn set_sample_format_in(&mut self, format: SampleFormat) {
        self.0.sampleFormatInp = format as u32;
    }

    pub fn sample_format_out(&self) -> SampleFormat {
        SampleFormat::from(self.0.sampleFormatOut)
    }

    pub fn set_sample_format_out(&mut self, format: SampleFormat) {
        self.0.sampleFormatOut = format as u32;
    }

    pub fn operating_mode(&self) -> OperatingMode {
        OperatingMode::from_bits(self.0.operatingMode as u32).unwrap()
    }

    pub fn set_operating_mode(&mut self, operating_mode: OperatingMode) {
        self.0.operatingMode = operating_mode.bits() as i32;
    }
}

impl Default for Parameters {
    fn default() -> Self {
        unsafe { Parameters(ffi::ggwave_getDefaultParameters()) }
    }
}

pub fn set_log_file(file: Option<&Path>) {
    unsafe {
        let file_ptr = if let Some(file) = file {
            let file = CString::new(file.to_str().unwrap()).unwrap();
            libc::fopen(file.as_ptr(), c"w".as_ptr())
        } else {
            std::ptr::null_mut()
        };

        ffi::GGWave_setLogFile(file_ptr as *mut _);
    }
}

#[derive(Debug)]
pub struct GGWave(ffi::GGWave);

impl GGWave {
    pub fn new(parameters: Parameters) -> Self {
        unsafe { GGWave(ffi::GGWave::new(&parameters.0 as *const _)) }
    }

    pub fn builder() -> GGWaveBuilder {
        GGWaveBuilder::new()
    }

    pub fn encode(&mut self, payload: &[u8], protocol_id: ProtocolId) -> Result<Vec<u8>> {
        unsafe {
            if !ffi::GGWave_init1(
                &mut self.0,
                payload.len() as i32,
                payload.as_ptr() as *const _,
                protocol_id as u32,
                100,
            ) {
                return Err(Error::InitError);
            }

            let mut waveform = Vec::new();
            waveform.resize(ffi::GGWave_encodeSize_bytes(&self.0) as usize, 0);

            let n_bytes = ffi::GGWave_encode(&mut self.0);
            if n_bytes == 0 {
                return Err(Error::EncodeError("Failed to encode"));
            }

            std::ptr::copy_nonoverlapping(
                ffi::GGWave_txWaveform(&self.0),
                waveform.as_mut_ptr() as *mut _,
                n_bytes as usize,
            );

            Ok(waveform)
        }
    }

    pub fn decode(&mut self, waveform: &[u8]) -> Result<Vec<u8>> {
        unsafe {
            if !ffi::GGWave_decode(
                &mut self.0,
                waveform.as_ptr() as *const _,
                waveform.len() as u32,
            ) {
                return Err(Error::DecodeError("Failed to decode"));
            }

            let mut payload = ffi::ggvector::default();
            if ffi::GGWave_rxTakeData(&mut self.0, &mut payload) <= 0 {
                return Err(Error::DecodeError("Failed to decode"));
            }

            Ok(std::slice::from_raw_parts(payload.m_data, payload.m_size as usize).to_vec())
        }
    }
}

impl Default for GGWave {
    fn default() -> Self {
        GGWave::new(Parameters::default())
    }
}

unsafe impl Send for GGWave {}
unsafe impl Sync for GGWave {}

pub struct GGWaveBuilder {
    params: Parameters,
}

impl GGWaveBuilder {
    pub fn new() -> Self {
        GGWaveBuilder {
            params: Parameters::default(),
        }
    }

    pub fn payload_length(mut self, length: i32) -> Self {
        self.params.set_payload_length(length);
        self
    }

    pub fn sample_rate_in(mut self, rate: f32) -> Self {
        self.params.set_sample_rate_in(rate);
        self
    }

    pub fn sample_rate_out(mut self, rate: f32) -> Self {
        self.params.set_sample_rate_out(rate);
        self
    }

    pub fn sample_rate(mut self, rate: f32) -> Self {
        self.params.set_sample_rate(rate);
        self
    }

    pub fn samples_per_frame(mut self, samples: i32) -> Self {
        self.params.set_samples_per_frame(samples);
        self
    }

    pub fn sound_marker_threshold(mut self, threshold: f32) -> Self {
        self.params.set_sound_marker_threshold(threshold);
        self
    }

    pub fn sample_format_in(mut self, format: SampleFormat) -> Self {
        self.params.set_sample_format_in(format);
        self
    }

    pub fn sample_format_out(mut self, format: SampleFormat) -> Self {
        self.params.set_sample_format_out(format);
        self
    }

    pub fn operating_mode(mut self, mode: OperatingMode) -> Self {
        self.params.set_operating_mode(mode);
        self
    }

    pub fn build(self) -> GGWave {
        GGWave::new(self.params)
    }
}

#[cfg(test)]
mod tests {
    use crate as ggwave;
    use ggwave::GGWave;

    #[test]
    fn test_encode() {
        ggwave::set_log_file(None);
        let mut ggwave = GGWave::default();

        let waveform = ggwave
            .encode(b"test", ggwave::ProtocolId::default())
            .expect("Failed to encode");

        assert!(!waveform.is_empty());
    }

    #[test]
    fn test_decode() {
        ggwave::set_log_file(None);
        let mut ggwave = GGWave::default();

        let waveform = ggwave
            .encode(b"test", ggwave::ProtocolId::default())
            .expect("Failed to encode");

        let payload = ggwave.decode(&waveform).expect("Failed to decode");

        assert_eq!(b"test", payload.as_slice());
    }
}
