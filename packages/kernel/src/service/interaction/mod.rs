//! One exchange with a peer: phase × transmission × initiation.
//!
//! Transfer-phase orchestration for the four directions lives under [`directions`].

pub mod directions;
pub mod initiation;
pub mod phase;
pub mod starter;
pub mod transmission;

pub use directions::{PullIn, PullOut, PushIn, PushOut};
pub use initiation::Initiation;
pub use phase::Phase;
pub use starter::{direction_name, who_starts, Starter};
pub use transmission::Transmission;