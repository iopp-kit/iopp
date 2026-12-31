//! RTP media-time and sequence arithmetic.

/// RTP timestamp: frame count modulo 2^32 (RFC 3550).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RtpTimestamp(u32);

impl RtpTimestamp {
    pub const fn new(frames: u32) -> Self {
        Self(frames)
    }

    pub const fn get(self) -> u32 {
        self.0
    }

    pub const fn wrapping_add(self, frames: u32) -> Self {
        Self(self.0.wrapping_add(frames))
    }

    pub const fn wrapping_sub(self, frames: u32) -> Self {
        Self(self.0.wrapping_sub(frames))
    }
}

/// Timestamp and sequence arithmetic for one stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RtpClock {
    pub sample_rate: u32,
    pub frames_per_packet: u32,
    pub first_timestamp: RtpTimestamp,
}

impl RtpClock {
    pub fn new(sample_rate: u32, frames_per_packet: u32, first_timestamp: RtpTimestamp) -> Self {
        Self {
            sample_rate,
            frames_per_packet,
            first_timestamp,
        }
    }

    pub fn timestamp_of_packet(&self, index: u64) -> RtpTimestamp {
        let frames = index.wrapping_mul(u64::from(self.frames_per_packet));
        self.first_timestamp.wrapping_add(frames as u32)
    }

    pub fn nanos_for_frames(&self, frames: u64) -> u128 {
        if self.sample_rate == 0 {
            return 0;
        }
        u128::from(frames) * 1_000_000_000 / u128::from(self.sample_rate)
    }

    pub fn frames_for_nanos(&self, nanos: u128) -> u128 {
        if self.sample_rate == 0 {
            return 0;
        }
        nanos * u128::from(self.sample_rate) / 1_000_000_000
    }
}

/// Realtime sequence of packet `index`, wrapping at 2^16.
pub fn realtime_sequence(first: u16, index: u64) -> u16 {
    first.wrapping_add(index as u16)
}

/// Buffered sequence of packet `index`, wrapping at 2^23.
pub fn buffered_sequence(first: u32, index: u64) -> u32 {
    (u64::from(first).wrapping_add(index) & u64::from(crate::BUFFERED_SEQUENCE_MASK)) as u32
}

/// Frame count as NTP 32.32 bits, `((frames << 16) / rate) << 16`. Zero rate yields 0.
pub fn timestamp_to_ntp_bits(timestamp: u64, sample_rate: u32) -> u64 {
    if sample_rate == 0 {
        return 0;
    }
    (((u128::from(timestamp) << 16) / u128::from(sample_rate)) as u64) << 16
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timestamp_of_packet_wraps_at_u32() {
        let clock = RtpClock::new(44_100, 352, RtpTimestamp::new(u32::MAX - 10));
        assert_eq!(clock.timestamp_of_packet(1).get(), 341);
    }

    #[test]
    fn realtime_sequence_wraps_at_u16() {
        assert_eq!(realtime_sequence(u16::MAX, 1), 0);
    }

    #[test]
    fn timestamp_to_ntp_bits_zero_rate_returns_zero() {
        assert_eq!(timestamp_to_ntp_bits(352, 0), 0);
    }

    #[test]
    fn timestamp_to_ntp_bits_one_second_at_44100() {
        assert_eq!(timestamp_to_ntp_bits(44_100, 44_100), 1 << 32);
    }

    #[test]
    fn buffered_sequence_wraps_at_23_bits() {
        assert_eq!(buffered_sequence(0x007f_ffff, 1), 0);
    }
}
