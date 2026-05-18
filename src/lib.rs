#![deny(unsafe_code)]
#![warn(
    missing_docs,
    missing_debug_implementations,
    unreachable_pub,
    clippy::pedantic,
    clippy::cargo
)]
#![allow(clippy::module_name_repetitions, clippy::must_use_candidate)]

//! # WaveGovernor — Decentralized Issue Scoping
//!
//! A DAO-governed scoping contract where maintainers vote on how many Points
//! a specific GitHub issue should be worth before the Sprint begins.
//!
//! ## Scoping Phase
//! During the Scoping Phase, maintainers identify issues and assign points
//! based on complexity. This contract decentralizes that process, preventing
//! a single maintainer from under-scoping or over-scoping tasks.

mod types;
mod error;

use types::{IssueProposal, Vote};
use error::GovernorError;

const MIN_VOTING_DURATION: u64 = 3600;
const MAX_POINT_ESTIMATE: u32 = 100;
const MIN_POINT_ESTIMATE: u32 = 1;

/// The core contract state for DAO-governed issue scoping.
#[derive(Debug)]
pub struct WaveGovernor {
    pub(crate) current_wave_id: u32,
    pub(crate) owner: [u8; 32],
    pub(crate) authorized_maintainers: Vec<[u8; 32]>,
    pub(crate) proposals: Vec<IssueProposal>,
}

impl WaveGovernor {
    /// Creates a new governor with the given owner and initial maintainer.
    #[must_use]
    pub fn new(owner: [u8; 32]) -> Self {
        Self {
            current_wave_id: 0,
            owner,
            authorized_maintainers: vec![owner],
            proposals: Vec::new(),
        }
    }

    /// Adds a new maintainer to the authorized voter set.
    ///
    /// # Errors
    /// - `UnauthorizedCaller` if `caller` is not the owner.
    pub fn add_maintainer(
        &mut self,
        caller: [u8; 32],
        maintainer: [u8; 32],
    ) -> Result<(), GovernorError> {
        if caller != self.owner {
            return Err(GovernorError::UnauthorizedCaller);
        }
        if !self.authorized_maintainers.contains(&maintainer) {
            self.authorized_maintainers.push(maintainer);
        }
        Ok(())
    }

    /// Removes a maintainer from the authorized voter set.
    ///
    /// # Errors
    /// - `UnauthorizedCaller` if `caller` is not the owner.
    /// - `UnauthorizedCaller` if attempting to remove the owner.
    pub fn remove_maintainer(
        &mut self,
        caller: [u8; 32],
        maintainer: [u8; 32],
    ) -> Result<(), GovernorError> {
        if caller != self.owner {
            return Err(GovernorError::UnauthorizedCaller);
        }
        if maintainer == self.owner {
            return Err(GovernorError::CannotRemoveOwner);
        }
        self.authorized_maintainers.retain(|m| *m != maintainer);
        Ok(())
    }

    /// Proposes a GitHub issue for point scoping in the upcoming wave.
    ///
    /// Returns the index of the newly created proposal.
    ///
    /// # Errors
    /// - `UnauthorizedCaller` if `proposer` is not an authorized maintainer.
    /// - `DurationTooShort` if `duration` < 3600 seconds.
    pub fn propose_issue(
        &mut self,
        proposer: [u8; 32],
        issue_id: u32,
        duration: u64,
        current_time: u64,
    ) -> Result<usize, GovernorError> {
        if !self.authorized_maintainers.contains(&proposer) {
            return Err(GovernorError::UnauthorizedCaller);
        }
        if duration < MIN_VOTING_DURATION {
            return Err(GovernorError::DurationTooShort);
        }
        let proposal = IssueProposal::new(issue_id, proposer, duration, current_time);
        self.proposals.push(proposal);
        Ok(self.proposals.len() - 1)
    }

    /// Casts a vote on the complexity (point estimate) of a proposed issue.
    ///
    /// # Errors
    /// - `UnauthorizedCaller` if voter is not authorized.
    /// - `ProposalNotFound` if the index is out of range.
    /// - `VotingClosed` if the voting window has ended or proposal is not active.
    /// - `InvalidPointEstimate` if estimate is outside [1, 100].
    /// - `DuplicateVoter` if the voter has already voted.
    pub fn vote_on_complexity(
        &mut self,
        voter: [u8; 32],
        proposal_index: usize,
        point_estimate: u32,
        current_time: u64,
    ) -> Result<(), GovernorError> {
        if !self.authorized_maintainers.contains(&voter) {
            return Err(GovernorError::UnauthorizedCaller);
        }
        let proposal = self
            .proposals
            .get_mut(proposal_index)
            .ok_or(GovernorError::ProposalNotFound)?;
        if !proposal.is_voting_open(current_time) {
            return Err(GovernorError::VotingClosed);
        }
        if !(MIN_POINT_ESTIMATE..=MAX_POINT_ESTIMATE).contains(&point_estimate) {
            return Err(GovernorError::InvalidPointEstimate);
        }
        if proposal.has_voter(voter) {
            return Err(GovernorError::DuplicateVoter);
        }
        let vote = Vote {
            voter,
            point_estimate,
            timestamp: current_time,
        };
        proposal.votes.push(vote);
        Ok(())
    }

    /// Closes voting and finalizes the median point value for the proposal.
    ///
    /// Returns the final assigned point value (median of all votes).
    ///
    /// # Errors
    /// - `UnauthorizedCaller` if caller is not the owner.
    /// - `ProposalNotFound` if the index is out of range.
    /// - `ProposalAlreadyFinalized` if already finalized.
    /// - `VotingStillActive` if the deadline has not passed.
    /// - `NoVotesCast` if no votes were submitted.
    pub fn finalize_scoping(
        &mut self,
        caller: [u8; 32],
        proposal_index: usize,
        current_time: u64,
    ) -> Result<u32, GovernorError> {
        if caller != self.owner {
            return Err(GovernorError::UnauthorizedCaller);
        }
        let proposal = self
            .proposals
            .get_mut(proposal_index)
            .ok_or(GovernorError::ProposalNotFound)?;
        if proposal.status != types::ProposalStatus::Active {
            return Err(GovernorError::ProposalAlreadyFinalized);
        }
        if current_time < proposal.voting_deadline {
            return Err(GovernorError::VotingStillActive);
        }
        if proposal.votes.is_empty() {
            return Err(GovernorError::NoVotesCast);
        }
        let final_points = proposal.median_points();
        proposal.final_assigned_points = final_points;
        proposal.status = types::ProposalStatus::Finalized;
        Ok(final_points)
    }

    /// Marks an active proposal as expired (no votes cast, deadline passed).
    ///
    /// # Errors
    /// - `UnauthorizedCaller` if caller is not the owner.
    /// - `ProposalNotFound` if the index is out of range.
    /// - `ProposalAlreadyFinalized` if already finalized or expired.
    /// - `VotingStillActive` if the deadline has not passed.
    pub fn expire_proposal(
        &mut self,
        caller: [u8; 32],
        proposal_index: usize,
        current_time: u64,
    ) -> Result<(), GovernorError> {
        if caller != self.owner {
            return Err(GovernorError::UnauthorizedCaller);
        }
        let proposal = self
            .proposals
            .get_mut(proposal_index)
            .ok_or(GovernorError::ProposalNotFound)?;
        if proposal.status != types::ProposalStatus::Active {
            return Err(GovernorError::ProposalAlreadyFinalized);
        }
        if current_time < proposal.voting_deadline {
            return Err(GovernorError::VotingStillActive);
        }
        proposal.status = types::ProposalStatus::Expired;
        Ok(())
    }

    /// Returns a reference to a proposal by index.
    #[must_use]
    pub fn get_proposal(&self, index: usize) -> Option<&IssueProposal> {
        self.proposals.get(index)
    }

    /// Returns all proposals that are currently accepting votes.
    #[must_use]
    pub fn get_active_proposals(&self, current_time: u64) -> Vec<&IssueProposal> {
        self.proposals
            .iter()
            .filter(|p| p.is_voting_open(current_time))
            .collect()
    }

    /// Returns all proposals that have been finalized.
    #[must_use]
    pub fn get_finalized_proposals(&self) -> Vec<&IssueProposal> {
        self.proposals
            .iter()
            .filter(|p| p.status == types::ProposalStatus::Finalized)
            .collect()
    }

    /// Returns the total number of proposals.
    #[must_use]
    pub fn proposal_count(&self) -> usize {
        self.proposals.len()
    }

    /// Returns a reference to the authorized maintainers list.
    #[must_use]
    pub fn maintainers(&self) -> &[[u8; 32]] {
        &self.authorized_maintainers
    }

    /// Returns the owner address.
    #[must_use]
    pub fn owner(&self) -> &[u8; 32] {
        &self.owner
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn alice() -> [u8; 32] {
        [1u8; 32]
    }
    fn bob() -> [u8; 32] {
        [2u8; 32]
    }
    fn charlie() -> [u8; 32] {
        [3u8; 32]
    }

    #[test]
    fn test_propose_and_vote() {
        let mut gov = WaveGovernor::new(alice());
        let now = 1_000_000;

        let idx = gov.propose_issue(alice(), 42, 7200, now).unwrap();
        assert_eq!(idx, 0);

        gov.vote_on_complexity(alice(), 0, 5, now + 100).unwrap();
        gov.vote_on_complexity(bob(), 0, 8, now + 200).unwrap();

        let proposal = gov.get_proposal(0).unwrap();
        assert_eq!(proposal.vote_count(), 2);
    }

    #[test]
    fn test_median_odd() {
        let mut gov = WaveGovernor::new(alice());
        gov.add_maintainer(alice(), bob()).unwrap();
        gov.add_maintainer(alice(), charlie()).unwrap();

        let now = 1_000_000;
        gov.propose_issue(alice(), 99, 7200, now).unwrap();

        gov.vote_on_complexity(alice(), 0, 3, now + 100).unwrap();
        gov.vote_on_complexity(bob(), 0, 8, now + 200).unwrap();
        gov.vote_on_complexity(charlie(), 0, 5, now + 300).unwrap();

        assert_eq!(gov.finalize_scoping(alice(), 0, now + 7201).unwrap(), 5);
    }

    #[test]
    fn test_median_even() {
        let mut gov = WaveGovernor::new(alice());
        gov.add_maintainer(alice(), bob()).unwrap();

        let now = 1_000_000;
        gov.propose_issue(alice(), 7, 7200, now).unwrap();

        gov.vote_on_complexity(alice(), 0, 2, now + 100).unwrap();
        gov.vote_on_complexity(bob(), 0, 10, now + 200).unwrap();

        assert_eq!(gov.finalize_scoping(alice(), 0, now + 7201).unwrap(), 6);
    }

    #[test]
    fn test_voting_still_active_rejected() {
        let mut gov = WaveGovernor::new(alice());
        let now = 1_000_000;
        gov.propose_issue(alice(), 1, 7200, now).unwrap();
        gov.vote_on_complexity(alice(), 0, 5, now + 100).unwrap();

        assert_eq!(
            gov.finalize_scoping(alice(), 0, now + 5000),
            Err(GovernorError::VotingStillActive)
        );
    }

    #[test]
    fn test_unauthorized_voter_rejected() {
        let mut gov = WaveGovernor::new(alice());
        let now = 1_000_000;
        gov.propose_issue(alice(), 1, 7200, now).unwrap();

        assert_eq!(
            gov.vote_on_complexity(charlie(), 0, 5, now + 100),
            Err(GovernorError::UnauthorizedCaller)
        );
    }

    #[test]
    fn test_duplicate_voter_rejected() {
        let mut gov = WaveGovernor::new(alice());
        let now = 1_000_000;
        gov.propose_issue(alice(), 1, 7200, now).unwrap();

        gov.vote_on_complexity(alice(), 0, 5, now + 100).unwrap();
        assert_eq!(
            gov.vote_on_complexity(alice(), 0, 7, now + 200),
            Err(GovernorError::DuplicateVoter)
        );
    }

    #[test]
    fn test_no_votes_cast_rejected() {
        let mut gov = WaveGovernor::new(alice());
        let now = 1_000_000;
        gov.propose_issue(alice(), 1, 7200, now).unwrap();

        assert_eq!(
            gov.finalize_scoping(alice(), 0, now + 7201),
            Err(GovernorError::NoVotesCast)
        );
    }

    #[test]
    fn test_expire_proposal() {
        let mut gov = WaveGovernor::new(alice());
        let now = 1_000_000;
        gov.propose_issue(alice(), 1, 7200, now).unwrap();
        gov.expire_proposal(alice(), 0, now + 7201).unwrap();

        assert_eq!(
            gov.get_proposal(0).unwrap().status,
            types::ProposalStatus::Expired
        );
    }

    #[test]
    fn test_add_remove_maintainer() {
        let mut gov = WaveGovernor::new(alice());
        gov.add_maintainer(alice(), bob()).unwrap();
        assert!(gov.authorized_maintainers.contains(&bob()));

        gov.remove_maintainer(alice(), bob()).unwrap();
        assert!(!gov.authorized_maintainers.contains(&bob()));
    }

    #[test]
    fn test_owner_cannot_remove_self() {
        let mut gov = WaveGovernor::new(alice());
        assert_eq!(
            gov.remove_maintainer(alice(), alice()),
            Err(GovernorError::CannotRemoveOwner)
        );
    }

    #[test]
    fn test_duration_too_short() {
        let mut gov = WaveGovernor::new(alice());
        assert_eq!(
            gov.propose_issue(alice(), 1, 30, 1_000_000),
            Err(GovernorError::DurationTooShort)
        );
    }

    #[test]
    fn test_invalid_point_estimate() {
        let mut gov = WaveGovernor::new(alice());
        let now = 1_000_000;
        gov.propose_issue(alice(), 1, 7200, now).unwrap();

        assert_eq!(
            gov.vote_on_complexity(alice(), 0, 0, now + 100),
            Err(GovernorError::InvalidPointEstimate)
        );
        assert_eq!(
            gov.vote_on_complexity(alice(), 0, 101, now + 200),
            Err(GovernorError::InvalidPointEstimate)
        );
    }

    #[test]
    fn test_out_of_bounds_index() {
        let mut gov = WaveGovernor::new(alice());
        let now = 1_000_000;

        assert_eq!(
            gov.vote_on_complexity(alice(), 0, 5, now),
            Err(GovernorError::ProposalNotFound)
        );
        assert_eq!(
            gov.finalize_scoping(alice(), 0, now),
            Err(GovernorError::ProposalNotFound)
        );
        assert_eq!(
            gov.expire_proposal(alice(), 999, now),
            Err(GovernorError::ProposalNotFound)
        );
    }

    #[test]
    fn test_get_active_proposals() {
        let mut gov = WaveGovernor::new(alice());
        let now = 1_000_000;
        gov.propose_issue(alice(), 1, 7200, now).unwrap();
        gov.propose_issue(alice(), 2, 7200, now).unwrap();

        assert_eq!(gov.get_active_proposals(now + 100).len(), 2);
    }

    #[test]
    fn test_get_finalized_proposals() {
        let mut gov = WaveGovernor::new(alice());
        let now = 1_000_000;
        gov.propose_issue(alice(), 1, 7200, now).unwrap();
        gov.vote_on_complexity(alice(), 0, 5, now + 100).unwrap();
        gov.finalize_scoping(alice(), 0, now + 7201).unwrap();

        let finalized = gov.get_finalized_proposals();
        assert_eq!(finalized.len(), 1);
        assert_eq!(finalized[0].github_issue_id, 1);
    }

    #[test]
    fn test_maintainers_list() {
        let gov = WaveGovernor::new(alice());
        assert_eq!(gov.maintainers(), &[[1u8; 32]]);
    }

    #[test]
    fn test_owner_getter() {
        let gov = WaveGovernor::new(alice());
        assert_eq!(gov.owner(), &[1u8; 32]);
    }

    #[test]
    fn test_proposal_count() {
        let mut gov = WaveGovernor::new(alice());
        let now = 1_000_000;
        assert_eq!(gov.proposal_count(), 0);
        gov.propose_issue(alice(), 1, 7200, now).unwrap();
        assert_eq!(gov.proposal_count(), 1);
    }
}
