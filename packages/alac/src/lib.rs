//! ALAC payload contracts. Depends on PCM frame shape only.

use wasapi::FramePcm;

mod error;

pub use error::AlacError;

pub trait Encode {
    fn encode(&mut self, pcm: &FramePcm) -> Result<Vec<u8>, AlacError>;
}

pub trait Decode {
    fn decode(&mut self, payload: &[u8]) -> Result<FramePcm, AlacError>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use wasapi::PCM_FRAME_SAMPLES;

    struct Identity;

    impl Encode for Identity {
        fn encode(&mut self, pcm: &FramePcm) -> Result<Vec<u8>, AlacError> {
            Ok(pcm.iter().flat_map(|s| s.to_le_bytes()).collect())
        }
    }

    impl Decode for Identity {
        fn decode(&mut self, payload: &[u8]) -> Result<FramePcm, AlacError> {
            if payload.len() != PCM_FRAME_SAMPLES * 2 {
                return Err(AlacError::BadLength);
            }
            let mut frame = [0i16; PCM_FRAME_SAMPLES];
            for (i, chunk) in payload.chunks_exact(2).enumerate() {
                frame[i] = i16::from_le_bytes([chunk[0], chunk[1]]);
            }
            Ok(frame)
        }
    }

    #[test]
    fn encode_then_decode_roundtrip_preserves_pcm() {
        let pcm = [7i16; PCM_FRAME_SAMPLES];
        let mut codec = Identity;
        let bytes = codec.encode(&pcm).unwrap();
        let back = codec.decode(&bytes).unwrap();
        assert_eq!(back, pcm);
    }
}
