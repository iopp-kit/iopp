//! **Multiplexing**: several logical channels over one connection.
//!
//! - **Input field**: `channel` ([`ChannelId`](super::vocabulary::ChannelId))
//! - **Output**: channel-scoped link; framing applies per channel when required
//!
//! May be [`SublayerMode::Absent`](super::vocabulary::SublayerMode) for single-stream profiles.