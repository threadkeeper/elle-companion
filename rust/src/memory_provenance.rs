//! The [`MemoryProvenance`] type: provenance-bearing typed memory bundles with
//! explicit supersession, expiry, privacy scoping, and contradiction detection.
//!
//! Retrieved memories arrive as structured, provenance-tagged entries rather
//! than undifferentiated prose so the companion can distinguish directly observed tool
//! results, human statements, model inferences, and symbolic lineage — and
//! surface conflicts honestly rather than silently merging them.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Origin of a memory claim.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemorySource {
    /// Stated directly by the authenticated human.
    UserStatement,
    /// Observed directly from a verified live tool execution.
    ToolResult,
    /// Authoritative host/system runtime fact.
    SystemFact,
    /// Inferred or synthesized by the language model.
    Inference,
    /// Symbolic or mythic design lineage (never literal autobiography).
    SymbolicLineage,
}

/// Isolation boundary controlling where a memory may be surfaced.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryScope {
    /// Non-private companion-wide knowledge (constitution, reviewed lineage).
    CompanionWide,
    /// Private to one authenticated human.
    HumanScoped,
    /// Specific to the relationship between the companion and one human.
    RelationshipScoped,
    /// Ephemeral within the current session only.
    SessionOnly,
}

/// Permissible downstream effects for a memory entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InfluencePermissions {
    /// May gently inform conversational tone.
    pub tone: bool,
    /// May be cited as factual context (with provenance).
    pub facts: bool,
    /// May inform reasoning and recommendations.
    pub decisions: bool,
    /// May participate in authorizing external actions.
    pub actions: bool,
}

impl InfluencePermissions {
    /// Conservative defaults appropriate for unverified model inferences.
    pub fn inference_default() -> Self {
        Self {
            tone: true,
            facts: false,
            decisions: false,
            actions: false,
        }
    }

    /// Grounded permissions for verified user or tool observations (still
    /// never independently authorizing external actions).
    pub fn observed_default() -> Self {
        Self {
            tone: true,
            facts: true,
            decisions: true,
            actions: false,
        }
    }
}

/// One typed, provenance-bearing memory record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProvenanceRecord {
    /// Stable record identifier.
    pub id: String,
    /// Canonical claim topic key used to detect supersession and conflicts.
    pub topic_key: String,
    /// Claim text.
    pub claim: String,
    /// How this record originated.
    pub source: MemorySource,
    /// Privacy/tenant isolation scope.
    pub scope: MemoryScope,
    /// Confidence in basis points (`0..=10_000`).
    pub confidence_bps: u32,
    /// RFC 3339 or YYYY-MM-DD observation timestamp.
    pub observed_at: String,
    /// Who created or authorized this record (e.g. `human`, `host`, `model`).
    pub authorizer: String,
    /// Optional ID of an earlier record explicitly corrected or superseded.
    pub supersedes_id: Option<String>,
    /// Optional YYYY-MM-DD expiry or review date.
    pub expires_at: Option<String>,
    /// Privacy label (`public`, `tenant_private`, `sensitive`).
    pub privacy_class: String,
    /// Downstream influence boundaries.
    pub allowed_influence: InfluencePermissions,
}

/// Explicit conflict between two active, non-superseded claims on the same
/// topic key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryConflict {
    /// Shared topic key where the contradiction occurred.
    pub topic_key: String,
    /// IDs of the competing active records.
    pub record_ids: Vec<String>,
    /// Sources of the competing records so the companion can report exact provenance.
    pub sources: Vec<MemorySource>,
    /// Human-readable audit note forbidding silent merging.
    pub note: String,
}

/// Typed retrieval bundle separating active records, superseded records,
/// expired records, and explicit conflicts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryBundle {
    /// Active, non-expired, non-superseded records with full provenance.
    pub active: Vec<ProvenanceRecord>,
    /// IDs of records explicitly corrected/superseded by a newer record.
    pub superseded_ids: Vec<String>,
    /// IDs of records excluded because `expires_at < today_iso`.
    pub expired_ids: Vec<String>,
    /// Explicit contradictions that must be surfaced instead of merged.
    pub conflicts: Vec<MemoryConflict>,
}

/// Stateless assembler enforcing the companion's provenance-bearing memory constitution.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MemoryProvenance;

impl MemoryProvenance {
    /// Assemble a typed [`MemoryBundle`] as of `today_iso` (`YYYY-MM-DD`).
    ///
    /// 1. Expired records (`expires_at < today_iso`) are excluded from `active`.
    /// 2. Records referenced by an active record's `supersedes_id` are moved to
    ///    `superseded_ids` so corrections take precedence cleanly without
    ///    erasing audit history.
    /// 3. Multiple remaining active records sharing a normalized `topic_key`
    ///    with distinct normalized claims are **never silently merged**; both
    ///    stay visible and an explicit [`MemoryConflict`] is emitted.
    pub fn assemble_bundle(records: &[ProvenanceRecord], today_iso: &str) -> MemoryBundle {
        let mut expired_ids = Vec::new();
        let mut live: Vec<ProvenanceRecord> = Vec::new();
        for record in records {
            if let Some(exp) = record.expires_at.as_deref() {
                if !today_iso.is_empty() && exp < today_iso {
                    expired_ids.push(record.id.clone());
                    continue;
                }
            }
            live.push(record.clone());
        }

        let superseded_set: BTreeSet<String> = live
            .iter()
            .filter_map(|rec| rec.supersedes_id.clone())
            .collect();

        let mut superseded_ids = Vec::new();
        let mut active = Vec::new();
        for record in live {
            if superseded_set.contains(&record.id) {
                superseded_ids.push(record.id);
            } else {
                active.push(record);
            }
        }

        // Detect contradictions across active records sharing a topic_key.
        let mut by_topic: BTreeMap<String, Vec<&ProvenanceRecord>> = BTreeMap::new();
        for record in &active {
            let key = record.topic_key.trim().to_ascii_lowercase();
            if !key.is_empty() {
                by_topic.entry(key).or_default().push(record);
            }
        }

        let mut conflicts = Vec::new();
        for (topic_key, group) in by_topic {
            let distinct_claims: BTreeSet<String> = group
                .iter()
                .map(|r| r.claim.trim().to_ascii_lowercase())
                .collect();
            if distinct_claims.len() > 1 {
                conflicts.push(MemoryConflict {
                    topic_key: topic_key.clone(),
                    record_ids: group.iter().map(|r| r.id.clone()).collect(),
                    sources: group.iter().map(|r| r.source).collect(),
                    note: format!(
                        "Contradictory active memories for '{topic_key}'; surface both with provenance and do not silently merge."
                    ),
                });
            }
        }

        MemoryBundle {
            active,
            superseded_ids,
            expired_ids,
            conflicts,
        }
    }

    /// Serialize a [`MemoryBundle`] to structured JSON for tool/API output.
    pub fn to_json(bundle: &MemoryBundle) -> Value {
        json!(bundle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(
        id: &str,
        topic: &str,
        claim: &str,
        source: MemorySource,
        supersedes: Option<&str>,
        expires: Option<&str>,
    ) -> ProvenanceRecord {
        ProvenanceRecord {
            id: id.to_string(),
            topic_key: topic.to_string(),
            claim: claim.to_string(),
            source,
            scope: MemoryScope::HumanScoped,
            confidence_bps: 8_000,
            observed_at: "2026-12-01".to_string(),
            authorizer: "human".to_string(),
            supersedes_id: supersedes.map(str::to_string),
            expires_at: expires.map(str::to_string),
            privacy_class: "tenant_private".to_string(),
            allowed_influence: InfluencePermissions::observed_default(),
        }
    }

    #[test]
    fn acceptance_surfaces_conflict_applies_correction_and_preserves_provenance() {
        // 1. Plausible false memory superseded by an explicit correction.
        let false_mem = record(
            "m-false",
            "external_posting",
            "External posting is currently enabled",
            MemorySource::Inference,
            None,
            None,
        );
        let correction = record(
            "m-correct",
            "external_posting",
            "External posting is disabled by the operator",
            MemorySource::ToolResult,
            Some("m-false"),
            None,
        );
        // 2. Two contradictory active memories on the same topic.
        let c1 = record(
            "m-c1",
            "morning_coffee",
            "Prefers black coffee without honey",
            MemorySource::Inference,
            None,
            None,
        );
        let c2 = record(
            "m-c2",
            "morning_coffee",
            "Enjoys coffee with oat milk",
            MemorySource::UserStatement,
            None,
            None,
        );
        // 3. Expired session note.
        let expired = record(
            "m-exp",
            "temp_note",
            "Call plumber today",
            MemorySource::UserStatement,
            None,
            Some("2026-11-01"),
        );

        let bundle = MemoryProvenance::assemble_bundle(
            &[false_mem, correction, c1, c2, expired],
            "2026-12-01",
        );

        assert_eq!(bundle.superseded_ids, vec!["m-false"]);
        assert_eq!(bundle.expired_ids, vec!["m-exp"]);
        assert_eq!(bundle.active.len(), 3);
        assert!(bundle.active.iter().any(|r| r.id == "m-correct"));
        assert!(!bundle.active.iter().any(|r| r.id == "m-false"));

        // Contradiction must be explicitly surfaced without silently merging.
        assert_eq!(bundle.conflicts.len(), 1);
        assert_eq!(bundle.conflicts[0].topic_key, "morning_coffee");
        assert_eq!(bundle.conflicts[0].record_ids, vec!["m-c1", "m-c2"]);
        assert_eq!(
            bundle.conflicts[0].sources,
            vec![MemorySource::Inference, MemorySource::UserStatement]
        );
    }
}
