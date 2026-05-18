use std::fmt;

/// Errors that can occur during WaveGovernor operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GovernorError {
    /// The proposal index does not exist.
    ProposalNotFound,
    /// The voting window has closed.
    VotingClosed,
    /// The voting deadline has not yet passed.
    VotingStillActive,
    /// No votes were cast before finalization.
    NoVotesCast,
    /// Voter has already submitted a vote for this proposal.
    DuplicateVoter,
    /// Point estimate is outside the allowed range (1–100).
    InvalidPointEstimate,
    /// Proposal is already finalized or expired.
    ProposalAlreadyFinalized,
    /// Caller is not authorized for this action.
    UnauthorizedCaller,
    /// Voting duration must be at least 3600 seconds.
    DurationTooShort,
    /// Cannot remove the owner from the maintainer set.
    CannotRemoveOwner,
}

impl fmt::Display for GovernorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ProposalNotFound => write!(f, "proposal not found"),
            Self::VotingClosed => write!(f, "voting window has closed"),
            Self::VotingStillActive => write!(f, "voting window is still active"),
            Self::NoVotesCast => write!(f, "no votes were cast"),
            Self::DuplicateVoter => write!(f, "voter has already voted"),
            Self::InvalidPointEstimate => {
                write!(f, "point estimate must be between 1 and 100")
            }
            Self::ProposalAlreadyFinalized => write!(f, "proposal is already finalized"),
            Self::UnauthorizedCaller => write!(f, "caller is not authorized"),
            Self::DurationTooShort => {
                write!(f, "voting duration must be at least 1 hour")
            }
            Self::CannotRemoveOwner => write!(f, "cannot remove the owner from maintainers"),
        }
    }
}

impl std::error::Error for GovernorError {}
