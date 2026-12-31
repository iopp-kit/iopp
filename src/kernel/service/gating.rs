#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    Pull,
    Receive,
    Push,
    Serve,
}

impl Direction {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pull => "pull",
            Self::Receive => "receive",
            Self::Push => "push",
            Self::Serve => "serve",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lifecycle {
    Migrating,
    Parallel,
    Permanent,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectionState {
    pub direction: Direction,
    pub allowed: bool,
    pub reason: &'static str,
}

pub fn direction_state(
    declared: &[Direction],
    global_stop: bool,
    disabled: &[Direction],
    direction: Direction,
) -> DirectionState {
    if !declared.contains(&direction) {
        return DirectionState {
            direction,
            allowed: false,
            reason: "not_declared",
        };
    }
    if global_stop {
        return DirectionState {
            direction,
            allowed: false,
            reason: "global_stop",
        };
    }
    if disabled.contains(&direction) {
        return DirectionState {
            direction,
            allowed: false,
            reason: "direction_disabled",
        };
    }
    DirectionState {
        direction,
        allowed: true,
        reason: "enabled",
    }
}

pub fn direction_enabled(
    declared: &[Direction],
    global_stop: bool,
    disabled: &[Direction],
    direction: Direction,
) -> bool {
    direction_state(declared, global_stop, disabled, direction).allowed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direction_state_not_declared_returns_denied() {
        let state = direction_state(&[Direction::Pull], false, &[], Direction::Push);
        assert!(!state.allowed);
        assert_eq!(state.reason, "not_declared");
    }

    #[test]
    fn direction_state_global_stop_returns_denied() {
        let state = direction_state(&[Direction::Push], true, &[], Direction::Push);
        assert!(!state.allowed);
        assert_eq!(state.reason, "global_stop");
    }

    #[test]
    fn direction_enabled_declared_and_open_returns_true() {
        assert!(direction_enabled(
            &[Direction::Receive],
            false,
            &[],
            Direction::Receive
        ));
    }
}
