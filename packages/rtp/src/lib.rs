//! RTP framing kit covering realtime packets, control-port sync/retransmit,
//! buffered TCP framing, seal/open ports, sans-io send/receive ports, clocks,
//! carriage health counters, and flow performance measurement.
//!
//! Contracts and protocol helpers only. Sockets, ciphers, and vendor senders stay
//! in adapters.
//!
//! ```
//! use rtp::{format_push_out_perf_detail, PushOutPerfSampler, ReplayCounters};
//! use std::time::Instant;
//!
//! let mut sampler = PushOutPerfSampler::for_tuning();
//! let t0 = Instant::now();
//! assert!(sampler.maybe_sample(ReplayCounters::default(), t0).is_none());
//! let sample = sampler
//!     .maybe_sample(
//!         ReplayCounters { packets_built: 40, ..Default::default() },
//!         t0 + rtp::TUNING_SAMPLE_INTERVAL,
//!     )
//!     .expect("sample window");
//! assert!(format_push_out_perf_detail(&sample.rates).contains("focus="));
//! ```

mod buffered;
mod carriage;
mod clock;
mod control;
mod error;
mod perf;
mod sans_io;
mod packet;
mod policy;
mod ports;
mod seal;
mod stats;

pub use buffered::*;
pub use carriage::*;
pub use clock::*;
pub use control::*;
pub use error::*;
pub use perf::*;
pub use sans_io::FramingStep;
pub use packet::*;
pub use policy::*;
pub use ports::*;
pub use seal::*;
pub use stats::*;
