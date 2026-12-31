use serde::{Deserialize, Serialize};

/// Blueprint interaction direction (transmission × initiation).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransferDirection {
    #[default]
    PullIn,
    PushIn,
    PushOut,
    PullOut,
}

impl TransferDirection {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PullIn => "pull_in",
            Self::PushIn => "push_in",
            Self::PushOut => "push_out",
            Self::PullOut => "pull_out",
        }
    }
}