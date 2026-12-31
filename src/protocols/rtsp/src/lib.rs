//! RTSP session contracts. Transfer direction is transmission × initiation.

use kernel::{Initiation, Transmission};

mod error;
mod sans_io;

pub use error::RtspError;
pub use sans_io::SessionStep;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionPhase {
    Idle,
    Setup,
    Recording,
    Teardown,
    Error,
}

pub trait SessionControl {
    fn setup(
        &mut self,
        transmission: Transmission,
        initiation: Initiation,
    ) -> Result<(), RtspError>;
    fn record(&mut self) -> Result<(), RtspError>;
    fn answer_command(&mut self) -> Result<(), RtspError>;
    fn teardown(&mut self) -> Result<(), RtspError>;
    fn phase(&self) -> SessionPhase;
}

#[cfg(test)]
mod tests {
    use super::*;
    use kernel::{direction_name, ErrorKind, ProtocolError, transport::SansIoStep};

    struct Fake {
        phase: SessionPhase,
    }

    impl SessionControl for Fake {
        fn setup(
            &mut self,
            transmission: Transmission,
            initiation: Initiation,
        ) -> Result<(), RtspError> {
            SessionStep::validate_transfer(transmission, initiation)?;
            self.phase = SessionPhase::Setup;
            Ok(())
        }
        fn record(&mut self) -> Result<(), RtspError> {
            self.phase = SessionPhase::Recording;
            Ok(())
        }
        fn answer_command(&mut self) -> Result<(), RtspError> {
            Ok(())
        }
        fn teardown(&mut self) -> Result<(), RtspError> {
            self.phase = SessionPhase::Teardown;
            Ok(())
        }
        fn phase(&self) -> SessionPhase {
            self.phase
        }
    }

    #[test]
    fn setup_advances_phase_for_push_out() {
        let mut session = Fake {
            phase: SessionPhase::Idle,
        };
        session
            .setup(Transmission::Outbound, Initiation::Push)
            .unwrap();
        assert_eq!(session.phase(), SessionPhase::Setup);
        assert_eq!(
            direction_name(Transmission::Outbound, Initiation::Push),
            "push_out"
        );
    }

    #[test]
    fn setup_accepts_push_in() {
        let mut session = Fake {
            phase: SessionPhase::Idle,
        };
        session
            .setup(Transmission::Inbound, Initiation::Push)
            .unwrap();
        assert_eq!(session.phase(), SessionPhase::Setup);
    }

    #[test]
    fn setup_rejects_pull_in() {
        let mut session = Fake {
            phase: SessionPhase::Idle,
        };
        let error = session
            .setup(Transmission::Inbound, Initiation::Pull)
            .unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Validation);
    }

    #[test]
    fn session_step_is_sans_io_multiplexing() {
        let step = SessionStep::default();
        assert_eq!(
            step.sublayer(),
            kernel::transport::TransportSublayer::Multiplexing
        );
    }
}
