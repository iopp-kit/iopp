//! AirPlay binding package. Same role as `iopp_django` for the message family:
//! one import surface over the flow protocol kits. Adapters stay in the product.
//!
//! Wire and platform audio stay in product adapters, not in this crate.
//! Kernel layer fusion (**062**) is a message-family service optimization;
//! streaming performance is measured with `rtp` framing counters and
//! [`rtp::PushOutPerfSampler`] / [`rtp::PushInPerfSampler`].

pub mod client;
pub mod host;

pub use alac as alac;
pub use kernel as core;
pub use hap as hap;
pub use mdns as mdns;
pub use ntp as ntp;
pub use rtp as rtp;
pub use rtsp as rtsp;
pub use wasapi as wasapi;

pub use kernel::{
    direction_name, who_starts, Backoff, ClassifiedError, Deadline, Direction, ErrorKind, Family,
    Initiation, Layer, Protocol, ProtocolError, Recovery, RecoveryAction, RecoveryMachine,
    RecoveryPolicy, StopReason, Transmission,
};

#[cfg(test)]
mod wire_free {
    const FORBIDDEN_DEPS: &[&str] = &["cidermill-airplay", "cidermill_airplay"];

    #[test]
    fn cargo_manifest_has_no_wire_crates() {
        let manifest = include_str!("Cargo.toml");
        for name in FORBIDDEN_DEPS {
            assert!(
                !manifest.contains(name),
                "airplay Cargo.toml must not list {name}"
            );
        }
    }

    #[test]
    fn sources_do_not_import_cidermill() {
        let src = include_str!("lib.rs");
        for line in src.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("//")
                || trimmed.starts_with("assert!")
                || trimmed.contains("FORBIDDEN_DEPS")
                || trimmed.starts_with("#[test]")
            {
                continue;
            }
            let wire_use = trimmed.starts_with("use ") && trimmed.contains("cidermill");
            let wire_extern = trimmed.starts_with("extern crate cidermill");
            assert!(
                !wire_use && !wire_extern,
                "airplay must not import cidermill: {trimmed}"
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binding_reexports_direction_and_pcm_frame() {
        assert_eq!(
            direction_name(Transmission::Outbound, Initiation::Push),
            "push_out"
        );
        assert_eq!(core::Direction::Push.as_str(), "push");
        assert_eq!(wasapi::PCM_FRAME_SAMPLES, 352 * 2);
        assert_eq!(mdns::RAOP_SERVICE, "_raop._tcp.local.");
    }

    #[test]
    fn binding_reexports_rtp_framing_health_contract() {
        use rtp::{PushCarriageSampler, PushReplaySource, ReplayCounters};
        use std::time::{Duration, Instant};

        struct StubPush(ReplayCounters);
        impl PushReplaySource for StubPush {
            fn push_replay_counters(&self) -> ReplayCounters {
                self.0
            }
        }

        let mut sampler = PushCarriageSampler::default();
        let t0 = Instant::now();
        let source = StubPush(ReplayCounters::default());
        assert!(
            sampler
                .maybe_sample(source.push_replay_counters(), t0)
                .is_none()
        );
        let busy = StubPush(ReplayCounters {
            retransmit_requests: 16,
            ..Default::default()
        });
        let sample = sampler
            .maybe_sample(busy.push_replay_counters(), t0 + Duration::from_secs(90))
            .expect("window");
        assert!(rtp::format_push_carriage_detail(&sample.rates).contains("stress="));
    }

    #[test]
    fn binding_reexports_flow_perf_samplers() {
        use rtp::{PushOutPerfSampler, ReplayCounters, TUNING_SAMPLE_INTERVAL};
        use std::time::Instant;

        let mut sampler = PushOutPerfSampler::for_tuning();
        let t0 = Instant::now();
        assert!(sampler
            .maybe_sample(ReplayCounters::default(), t0)
            .is_none());
        let sample = sampler
            .maybe_sample(
                ReplayCounters {
                    packets_built: 20,
                    ..Default::default()
                },
                t0 + TUNING_SAMPLE_INTERVAL,
            )
            .expect("tuning window");
        assert!(rtp::format_push_out_perf_detail(&sample.rates).contains("focus="));
        assert_eq!(client::push_out::direction_id(), "audio_push_out");
        assert_eq!(client::push_out::direction_slug(), "push_out");
        assert_eq!(host::push_in::direction_id(), "audio_push_in");
        assert_eq!(client::push_in::direction_id(), "commands_push_in");
    }

    #[test]
    fn client_push_out_sets_up_rtsp_session() {
        use client::push_out::{setup_session, SessionControl};
        use rtsp::SessionPhase;

        struct Fake {
            phase: SessionPhase,
        }
        impl SessionControl for Fake {
            fn setup(
                &mut self,
                transmission: Transmission,
                initiation: Initiation,
            ) -> Result<(), rtsp::RtspError> {
                rtsp::SessionStep::validate_transfer(transmission, initiation)?;
                self.phase = SessionPhase::Setup;
                Ok(())
            }
            fn record(&mut self) -> Result<(), rtsp::RtspError> {
                Ok(())
            }
            fn answer_command(&mut self) -> Result<(), rtsp::RtspError> {
                Ok(())
            }
            fn teardown(&mut self) -> Result<(), rtsp::RtspError> {
                Ok(())
            }
            fn phase(&self) -> SessionPhase {
                self.phase
            }
        }

        let mut session = Fake {
            phase: SessionPhase::Idle,
        };
        setup_session(&mut session).unwrap();
        assert_eq!(session.phase(), SessionPhase::Setup);
    }
}
