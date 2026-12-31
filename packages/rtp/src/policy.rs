//! Named realtime and receive policy bounds used by RTP framing.

use std::time::Duration;

/// Push-out sender policy constants used by realtime framing.
pub const BACKLOG_PACKETS: usize = 1024;
pub const SYNC_INTERVAL: Duration = Duration::from_secs(1);
pub const MAX_QUEUED_REPLIES: usize = 2048;
pub const REPLIES_PER_SYNC_INTERVAL: usize = 1024;
pub const MAX_SKIP_PER_CALL: Duration = Duration::from_secs(86_400);

/// Push-in reorder / conceal policy constants.
pub const CONCEAL_AFTER_PACKETS: u64 = 32;
pub const REORDER_CONCEAL_AFTER_PACKETS: u64 = 4;
pub const RETRANSMIT_RETRY: Duration = Duration::from_millis(60);
pub const RETRANSMIT_ATTEMPTS: u32 = 3;
pub const RESYNC_DISTANCE: u64 = 1000;
pub const MAX_DROPOUT: u16 = 3000;
pub const MAX_MISORDER: u16 = 100;
pub const BACKWARD_RESTART_PACKETS: usize = 32;
pub const FORWARD_RESTART_PACKETS: usize = 2;
pub const MAX_HELD_PACKETS: usize = 2 * BACKWARD_RESTART_PACKETS;
pub const MAX_FRAMES_PER_PACKET: u32 = 4096;
pub const MIN_SAMPLE_RATE: u32 = 8_000;
pub const MAX_SAMPLE_RATE: u32 = 192_000;

/// Realtime stream hold bound used by assembled receive pipelines.
pub const STREAM_MAX_HELD_PACKETS: usize = 512;
