/// Status of an issue proposal within the scoping lifecycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProposalStatus {
    /// Accepting votes from maintainers.
    Active,
    /// Voting closed, median calculated, points assigned.
    Finalized,
    /// Voting window passed with insufficient participation.
    Expired,
}

/// A single vote cast by a maintainer on an issue's complexity.
#[derive(Debug, Clone)]
pub struct Vote {
    /// The voter's unique identifier (e.g., public key hash).
    pub voter: [u8; 32],
    /// Point estimate between 1 and 100.
    pub point_estimate: u32,
    /// Unix timestamp when the vote was cast.
    pub timestamp: u64,
}

/// A proposal to scope a GitHub issue for the upcoming sprint.
#[derive(Debug, Clone)]
pub struct IssueProposal {
    /// The GitHub issue number.
    pub github_issue_id: u32,
    /// The maintainer who proposed this issue.
    pub proposer: [u8; 32],
    /// All votes cast by maintainers.
    pub votes: Vec<Vote>,
    /// Unix timestamp after which voting closes.
    pub voting_deadline: u64,
    /// The final assigned point value after median calculation.
    pub final_assigned_points: u32,
    /// Current lifecycle status.
    pub status: ProposalStatus,
    /// Unix timestamp when the proposal was created.
    pub created_at: u64,
}

impl IssueProposal {
    /// Creates a new active proposal.
    #[must_use]
    pub fn new(
        issue_id: u32,
        proposer: [u8; 32],
        duration: u64,
        current_time: u64,
    ) -> Self {
        Self {
            github_issue_id: issue_id,
            proposer,
            votes: Vec::new(),
            voting_deadline: current_time + duration,
            final_assigned_points: 0,
            status: ProposalStatus::Active,
            created_at: current_time,
        }
    }

    /// Returns `true` if the proposal is still accepting votes.
    #[must_use]
    pub fn is_voting_open(&self, current_time: u64) -> bool {
        self.status == ProposalStatus::Active && current_time < self.voting_deadline
    }

    /// Returns `true` if the given voter has already voted on this proposal.
    #[must_use]
    pub fn has_voter(&self, voter: [u8; 32]) -> bool {
        self.votes.iter().any(|v| v.voter == voter)
    }

    /// Returns the number of votes cast.
    #[must_use]
    pub fn vote_count(&self) -> usize {
        self.votes.len()
    }

    /// Computes the median of all point estimates.
    ///
    /// # Panics
    /// Panics if there are no votes. Callers should check `vote_count() > 0`.
    #[must_use]
    pub fn median_points(&self) -> u32 {
        let mut estimates: Vec<u32> = self.votes.iter().map(|v| v.point_estimate).collect();
        estimates.sort_unstable();
        let mid = estimates.len() / 2;
        if estimates.len() % 2 == 0 {
            (estimates[mid - 1] + estimates[mid]) / 2
        } else {
            estimates[mid]
        }
    }
}
