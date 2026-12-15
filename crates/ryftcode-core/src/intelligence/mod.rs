//! Passive contracts for RyftCode-owned operations. These types perform no I/O.

use std::{num::NonZeroU32, time::Instant};

use crate::{
    ProjectId,
    agent::{AgentSessionId, ToolCallId},
};

identifier!(RunId, EvidenceId);

pub mod planning;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RunState {
    Queued,
    Preparing,
    WaitingModel,
    Validating,
    WaitingApproval,
    Executing,
    Verifying,
    Cancelling,
    Completed,
    Failed,
    Cancelled,
    Interrupted,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ToolOutcome {
    Success,
    Partial,
    Rejected,
    Failed,
    Cancelled,
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EvidenceRecord {
    pub id: EvidenceId,
    pub run: RunId,
    pub call: ToolCallId,
    pub outcome: ToolOutcome,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RunScope {
    pub run: RunId,
    pub project: ProjectId,
    pub agent: AgentSessionId,
    pub policy_revision: u64,
    pub deadline: Instant,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ToolKey(String);

impl ToolKey {
    pub fn parse(name: &str) -> Result<Self, ContractError> {
        if name.len() > 64
            || !name.contains('.')
            || !name.split('.').all(|segment| {
                segment
                    .as_bytes()
                    .first()
                    .is_some_and(u8::is_ascii_lowercase)
                    && segment.bytes().all(|byte| {
                        byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_'
                    })
            })
        {
            return Err(ContractError::InvalidToolKey);
        }
        Ok(Self(name.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ToolEffect {
    Read,
    Propose,
    Write,
    Execute,
    Network,
    ReadSecret,
    ExternalSend,
    Delegate,
    GitIntegration,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ToolIdentity {
    pub key: ToolKey,
    pub schema_version: NonZeroU32,
}

/// Identity supplied by a trusted normalizer in a future executor. The inputs
/// themselves are deliberately absent from approval and diagnostics.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct OperationFingerprint(pub [u8; 32]);

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Operation {
    pub project: ProjectId,
    pub call: ToolCallId,
    pub tool: ToolIdentity,
    pub effect: ToolEffect,
    pub normalized_args: OperationFingerprint,
    pub resource_identity: OperationFingerprint,
}

impl std::fmt::Debug for OperationFingerprint {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("<redacted>")
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ContractError {
    InvalidToolKey,
    ScopeMismatch,
    PolicyChanged,
    CapabilityDisabled,
    Expired,
    BudgetExhausted,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PolicyAssessment {
    Denied(ContractError),
    ConfirmationRequired(ApprovalBinding),
}

/// The displayed request must be bound to this exact scope and operation. This
/// binding is a request for review. It cannot be used to perform the operation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ApprovalBinding {
    scope: RunScope,
    operation: Operation,
}

impl ApprovalBinding {
    pub fn matches(&self, current: &RunScope, operation: &Operation, now: Instant) -> bool {
        now < self.scope.deadline && &self.scope == current && &self.operation == operation
    }
}

/// No constructor or issuer is available in G3. Any future executor must
/// require this separate, owned proof and consume it once.
pub struct ExecutionGrant {
    _binding: ApprovalBinding,
}

#[derive(Clone, Debug, Default)]
pub struct Policy {
    revision: u64,
    reviewable: Vec<ToolEffect>,
}

impl Policy {
    pub fn new(revision: u64, reviewable: impl IntoIterator<Item = ToolEffect>) -> Self {
        let mut effects = Vec::new();
        for effect in reviewable {
            if !effects.contains(&effect) {
                effects.push(effect);
            }
        }
        Self {
            revision,
            reviewable: effects,
        }
    }

    pub fn assess(&self, scope: RunScope, operation: Operation, now: Instant) -> PolicyAssessment {
        let reason = if scope.project != operation.project {
            ContractError::ScopeMismatch
        } else if scope.policy_revision != self.revision {
            ContractError::PolicyChanged
        } else if now >= scope.deadline {
            ContractError::Expired
        } else if !self.reviewable.contains(&operation.effect) {
            ContractError::CapabilityDisabled
        } else {
            return PolicyAssessment::ConfirmationRequired(ApprovalBinding { scope, operation });
        };
        PolicyAssessment::Denied(reason)
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Budget {
    pub turns: u32,
    pub calls: u32,
    pub retries: u32,
}

impl Budget {
    /// Reserve all counters, or leave them intact on failure.
    pub fn reserve(
        &mut self,
        requested: Self,
        deadline: Instant,
        now: Instant,
    ) -> Result<(), ContractError> {
        if now >= deadline {
            return Err(ContractError::Expired);
        }
        let unavailable = ContractError::BudgetExhausted;
        *self = Self {
            turns: self.turns.checked_sub(requested.turns).ok_or(unavailable)?,
            calls: self.calls.checked_sub(requested.calls).ok_or(unavailable)?,
            retries: self
                .retries
                .checked_sub(requested.retries)
                .ok_or(unavailable)?,
        };
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn policy_denies_by_default_and_binds_review_to_exact_operation() {
        let now = Instant::now();
        let scope = RunScope {
            run: RunId(4),
            project: ProjectId(6),
            agent: AgentSessionId(2),
            policy_revision: 0,
            deadline: now + Duration::from_secs(10),
        };
        let mut operation = Operation {
            project: scope.project,
            call: ToolCallId(3),
            tool: ToolIdentity {
                key: ToolKey::parse("fs.read").unwrap(),
                schema_version: NonZeroU32::MIN,
            },
            effect: ToolEffect::Read,
            normalized_args: OperationFingerprint([1; 32]),
            resource_identity: OperationFingerprint([2; 32]),
        };
        assert_eq!(
            Policy::default().assess(scope, operation.clone(), now),
            PolicyAssessment::Denied(ContractError::CapabilityDisabled)
        );
        let policy = Policy::new(0, [ToolEffect::Read]);
        let PolicyAssessment::ConfirmationRequired(binding) =
            policy.assess(scope, operation.clone(), now)
        else {
            panic!("expected review binding");
        };
        assert!(binding.matches(&scope, &operation, now));
        assert!(!binding.matches(&scope, &operation, scope.deadline));
        assert!(!binding.matches(
            &RunScope {
                policy_revision: 1,
                ..scope
            },
            &operation,
            now
        ));
        operation.normalized_args = OperationFingerprint([7; 32]);
        assert!(!binding.matches(&scope, &operation, now));
        operation.project = ProjectId(99);
        assert_eq!(
            policy.assess(scope, operation, now),
            PolicyAssessment::Denied(ContractError::ScopeMismatch)
        );
    }

    #[test]
    fn budget_reservation_has_no_partial_update() {
        let now = Instant::now();
        let deadline = now + Duration::from_secs(1);
        let mut budget = Budget {
            turns: 1,
            calls: 2,
            retries: 0,
        };
        let before = budget;
        assert_eq!(
            budget.reserve(
                Budget {
                    turns: 1,
                    calls: 1,
                    retries: 1
                },
                deadline,
                now
            ),
            Err(ContractError::BudgetExhausted)
        );
        assert_eq!(budget, before);
        assert_eq!(
            budget.reserve(Budget::default(), deadline, deadline),
            Err(ContractError::Expired)
        );
        budget
            .reserve(
                Budget {
                    turns: 1,
                    calls: 1,
                    retries: 0,
                },
                deadline,
                now,
            )
            .unwrap();
        assert_eq!(
            budget,
            Budget {
                turns: 0,
                calls: 1,
                retries: 0
            }
        );
    }

    #[test]
    fn tool_identity_accepts_only_canonical_bounded_keys() {
        assert_eq!(
            ToolKey::parse("context.search").unwrap().as_str(),
            "context.search"
        );
        for input in ["", "Read.file", "fs..read", "fs/.read", "fs.3read"] {
            assert_eq!(ToolKey::parse(input), Err(ContractError::InvalidToolKey));
        }
        assert_eq!(
            ToolKey::parse(&format!("fs.{}", "x".repeat(64))),
            Err(ContractError::InvalidToolKey)
        );
    }
}
