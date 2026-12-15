//! Passive planning, context-preview and synthetic evaluation contracts.
//! These types neither authorize access nor execute or transmit anything.

use super::{EvidenceId, RunId};
use crate::ProjectId;

pub const MAX_ENTRIES: usize = 128;
pub const MAX_TEXT_BYTES: usize = 4096;

fn text_valid(value: &str) -> bool {
    !value.is_empty() && value.len() <= MAX_TEXT_BYTES
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContractError {
    EmptyOrOversizedText,
    TooManyEntries,
    DuplicateId,
    InvalidApproval,
    BudgetExceeded,
    ScopeMismatch,
    InvalidTrust,
}

/// A caller-supplied identity of exact content. This contract does not compute hashes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RevisionIdentity {
    pub revision: u64,
    pub digest: String,
}

impl RevisionIdentity {
    fn validate(&self) -> Result<(), ContractError> {
        if text_valid(&self.digest) {
            Ok(())
        } else {
            Err(ContractError::EmptyOrOversizedText)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanState {
    Draft,
    InReview,
    Approved,
    Superseded,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Plan {
    pub project: ProjectId,
    pub identity: RevisionIdentity,
    pub state: PlanState,
    pub steps: Vec<String>,
    pub goals: Vec<String>,
    pub risks: Vec<String>,
    pub expected_files: Vec<String>,
    pub criteria: Vec<String>,
    pub comments: Vec<String>,
    /// A review record, not a capability or permission grant.
    pub approval: Option<RevisionIdentity>,
}

impl Plan {
    pub fn validate(&self) -> Result<(), ContractError> {
        self.identity.validate()?;
        let groups = [
            &self.steps,
            &self.goals,
            &self.risks,
            &self.expected_files,
            &self.criteria,
            &self.comments,
        ];
        if groups.iter().map(|group| group.len()).sum::<usize>() > MAX_ENTRIES {
            return Err(ContractError::TooManyEntries);
        }
        if groups
            .iter()
            .flat_map(|group| group.iter())
            .any(|s| !text_valid(s))
        {
            return Err(ContractError::EmptyOrOversizedText);
        }
        match (&self.state, &self.approval) {
            (PlanState::Approved, Some(approval)) if approval == &self.identity => Ok(()),
            (PlanState::Approved, _) | (_, Some(_)) => Err(ContractError::InvalidApproval),
            _ => Ok(()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContextScope {
    Personal,
    Project(ProjectId),
    Module { project: ProjectId, module: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextSource {
    Request,
    ExplicitInstruction,
    ApprovedMemory,
    SelectedSkill,
    FileReference,
    ToolResult,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sensitivity {
    Normal,
    Sensitive,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trust {
    TrustedInstruction,
    UntrustedData,
}

/// Metadata only; inclusion in a preview does not authorize reading or transfer.
#[derive(Clone, PartialEq, Eq)]
pub struct ContextEntry {
    pub source: ContextSource,
    pub scope: ContextScope,
    pub revision: RevisionIdentity,
    pub sensitivity: Sensitivity,
    pub trust: Trust,
    pub priority: u16,
    pub estimated_bytes: usize,
    pub reference: String,
}

#[derive(Clone, PartialEq, Eq)]
pub struct ContextManifest {
    pub project: ProjectId,
    pub run: RunId,
    pub provider: String,
    pub model: String,
    pub byte_budget: usize,
    pub entries: Vec<ContextEntry>,
}

impl ContextManifest {
    pub fn validate(&self) -> Result<(), ContractError> {
        if !text_valid(&self.provider) || !text_valid(&self.model) {
            return Err(ContractError::EmptyOrOversizedText);
        }
        if self.entries.len() > MAX_ENTRIES {
            return Err(ContractError::TooManyEntries);
        }
        let mut total = 0usize;
        for entry in &self.entries {
            entry.revision.validate()?;
            if !text_valid(&entry.reference) {
                return Err(ContractError::EmptyOrOversizedText);
            }
            if entry.trust == Trust::TrustedInstruction
                && !matches!(
                    entry.source,
                    ContextSource::Request | ContextSource::ExplicitInstruction
                )
            {
                return Err(ContractError::InvalidTrust);
            }
            match &entry.scope {
                ContextScope::Project(project) if *project != self.project => {
                    return Err(ContractError::ScopeMismatch);
                }
                ContextScope::Module { project, module } => {
                    if *project != self.project {
                        return Err(ContractError::ScopeMismatch);
                    }
                    if !text_valid(module) {
                        return Err(ContractError::EmptyOrOversizedText);
                    }
                }
                _ => {}
            }
            total = total
                .checked_add(entry.estimated_bytes)
                .ok_or(ContractError::BudgetExceeded)?;
        }
        if total > self.byte_budget {
            return Err(ContractError::BudgetExceeded);
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CriterionKind {
    Test,
    Artifact,
    HumanReview,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Criterion {
    pub id: u64,
    pub kind: CriterionKind,
    pub description: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvalStatus {
    Pass,
    Fail,
    Blocked,
    NotTested,
}
/// Synthetic verifier input. An agent claim alone is never a verified observation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FixtureObservation {
    pub criterion_id: u64,
    pub kind: CriterionKind,
    pub status: EvalStatus,
    pub evidence: Option<EvidenceId>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvalResult {
    pub criterion_id: u64,
    pub status: EvalStatus,
    pub evidence: Option<EvidenceId>,
}

/// Matches supplied synthetic observations to criteria; does not inspect real artifacts.
pub fn verify_fixture(
    criteria: &[Criterion],
    observations: &[FixtureObservation],
) -> Result<Vec<EvalResult>, ContractError> {
    if criteria.len() > MAX_ENTRIES || observations.len() > MAX_ENTRIES {
        return Err(ContractError::TooManyEntries);
    }
    for (index, criterion) in criteria.iter().enumerate() {
        if !text_valid(&criterion.description) {
            return Err(ContractError::EmptyOrOversizedText);
        }
        if criteria[..index]
            .iter()
            .any(|other| other.id == criterion.id)
        {
            return Err(ContractError::DuplicateId);
        }
    }
    for (index, observation) in observations.iter().enumerate() {
        if observations[..index]
            .iter()
            .any(|other| other.criterion_id == observation.criterion_id)
        {
            return Err(ContractError::DuplicateId);
        }
    }
    Ok(criteria
        .iter()
        .map(|criterion| {
            let observation = observations
                .iter()
                .find(|item| item.criterion_id == criterion.id && item.kind == criterion.kind);
            match observation {
                Some(item) if item.status != EvalStatus::Pass || item.evidence.is_some() => {
                    EvalResult {
                        criterion_id: criterion.id,
                        status: item.status,
                        evidence: item.evidence,
                    }
                }
                _ => EvalResult {
                    criterion_id: criterion.id,
                    status: EvalStatus::NotTested,
                    evidence: None,
                },
            }
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity() -> RevisionIdentity {
        RevisionIdentity {
            revision: 1,
            digest: "fixture-digest".into(),
        }
    }
    #[test]
    fn approval_is_bound_to_exact_revision_and_digest() {
        let mut plan = Plan {
            project: ProjectId(1),
            identity: identity(),
            state: PlanState::Approved,
            steps: vec![],
            goals: vec![],
            risks: vec![],
            expected_files: vec![],
            criteria: vec![],
            comments: vec![],
            approval: Some(identity()),
        };
        assert_eq!(plan.validate(), Ok(()));
        plan.identity.revision += 1;
        assert_eq!(plan.validate(), Err(ContractError::InvalidApproval));
        plan.identity = identity();
        plan.identity.digest.push('x');
        assert_eq!(plan.validate(), Err(ContractError::InvalidApproval));
    }
    #[test]
    fn manifest_enforces_scope_and_budget_without_granting_access() {
        let mut manifest = ContextManifest {
            project: ProjectId(1),
            run: RunId(1),
            provider: "fixture".into(),
            model: "mock".into(),
            byte_budget: 4,
            entries: vec![ContextEntry {
                source: ContextSource::FileReference,
                scope: ContextScope::Project(ProjectId(2)),
                revision: identity(),
                sensitivity: Sensitivity::Sensitive,
                trust: Trust::UntrustedData,
                priority: 1,
                estimated_bytes: 4,
                reference: "archivo".into(),
            }],
        };
        assert_eq!(manifest.validate(), Err(ContractError::ScopeMismatch));
        manifest.entries[0].scope = ContextScope::Project(ProjectId(1));
        assert_eq!(manifest.validate(), Ok(()));
        manifest.entries[0].estimated_bytes = 5;
        assert_eq!(manifest.validate(), Err(ContractError::BudgetExceeded));
    }
    #[test]
    fn fixture_requires_matching_evidence_and_preserves_failures() {
        let criteria = vec![
            Criterion {
                id: 1,
                kind: CriterionKind::Test,
                description: "test".into(),
            },
            Criterion {
                id: 2,
                kind: CriterionKind::Artifact,
                description: "artifact".into(),
            },
        ];
        let mut observations = vec![
            FixtureObservation {
                criterion_id: 1,
                kind: CriterionKind::Test,
                status: EvalStatus::Pass,
                evidence: None,
            },
            FixtureObservation {
                criterion_id: 2,
                kind: CriterionKind::Artifact,
                status: EvalStatus::Fail,
                evidence: Some(EvidenceId(2)),
            },
        ];
        let result = verify_fixture(&criteria, &observations).unwrap();
        assert_eq!(result[0].status, EvalStatus::NotTested);
        assert_eq!(result[1].status, EvalStatus::Fail);
        observations[0].evidence = Some(EvidenceId(1));
        assert_eq!(
            verify_fixture(&criteria, &observations).unwrap()[0].status,
            EvalStatus::Pass
        );
        observations.push(observations[0].clone());
        assert_eq!(
            verify_fixture(&criteria, &observations),
            Err(ContractError::DuplicateId)
        );
    }
}
