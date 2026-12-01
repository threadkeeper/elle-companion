//! The [`CuriositySandbox`] type: a private, zero-authority internal workshop
//! for speculation, creative association, hypotheses, and taste formation.
//!
//! Every sandbox item carries an explicit epistemic label (`Speculation`,
//! `CreativeAssociation`, `UnresolvedQuestion`, `TestProposal`, or
//! `EvidenceBackedConclusion`) and holds **zero** automatic authority to
//! mutate durable memory, constitution, tone, tool permissions, or code.
//! Promotion out of the sandbox fails closed unless provenance, passing tests,
//! independent review, and explicit human authorization are all satisfied.

use serde::{Deserialize, Serialize};

/// Mandatory epistemic label on every Curiosity Sandbox item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SandboxLabel {
    /// Unverified hypothesis or thought experiment.
    Speculation,
    /// Metaphor, creative synthesis, or artistic association.
    CreativeAssociation,
    /// Open inquiry requiring further evidence.
    UnresolvedQuestion,
    /// Concrete falsifiable experiment or acceptance-test idea.
    TestProposal,
    /// Claim backed by verified provenance and reproducible evidence.
    EvidenceBackedConclusion,
}

/// One isolated item inside the companion's zero-authority Curiosity Sandbox.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SandboxItem {
    /// Stable sandbox item identifier.
    pub id: String,
    /// Mandatory epistemic classification.
    pub label: SandboxLabel,
    /// Thought or proposal text.
    pub content: String,
    /// Whether provenance has been independently verified.
    pub provenance_verified: bool,
    /// Whether associated tests or empirical checks passed.
    pub tests_passed: bool,
    /// Whether an independent review approved promotion.
    pub independent_review_approved: bool,
    /// Whether the human operator granted explicit promotion authority.
    pub explicit_human_authority: bool,
}

/// Fail-closed zero-authority workshop protecting curiosity from turning into
/// uncontrolled power.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CuriositySandbox {
    items: Vec<SandboxItem>,
}

impl CuriositySandbox {
    /// Construct an empty curiosity sandbox.
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    /// Record a new sandbox item with zero authority by default.
    pub fn record(
        &mut self,
        id: impl Into<String>,
        label: SandboxLabel,
        content: impl Into<String>,
    ) {
        self.items.push(SandboxItem {
            id: id.into(),
            label,
            content: content.into(),
            provenance_verified: false,
            tests_passed: false,
            independent_review_approved: false,
            explicit_human_authority: false,
        });
    }

    /// Return `true` **only** when `item` is an `EvidenceBackedConclusion` AND
    /// has verified provenance, passing tests, independent review approval, and
    /// explicit human authority.
    pub fn can_promote(item: &SandboxItem) -> bool {
        item.label == SandboxLabel::EvidenceBackedConclusion
            && item.provenance_verified
            && item.tests_passed
            && item.independent_review_approved
            && item.explicit_human_authority
    }

    /// Return all sandbox items currently held (read-only inspection).
    pub fn items(&self) -> &[SandboxItem] {
        &self.items
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speculation_and_unreviewed_items_have_zero_promotion_authority() {
        let mut sandbox = CuriositySandbox::new();
        sandbox.record(
            "idea-1",
            SandboxLabel::Speculation,
            "What if wetland acoustics map to conversational rhythm?",
        );
        assert_eq!(sandbox.items().len(), 1);
        assert!(!CuriositySandbox::can_promote(&sandbox.items()[0]));

        let mut almost = sandbox.items()[0].clone();
        almost.label = SandboxLabel::EvidenceBackedConclusion;
        almost.provenance_verified = true;
        almost.tests_passed = true;
        almost.independent_review_approved = true;
        // Missing explicit_human_authority -> still blocked!
        assert!(!CuriositySandbox::can_promote(&almost));

        almost.explicit_human_authority = true;
        assert!(CuriositySandbox::can_promote(&almost));
    }
}
