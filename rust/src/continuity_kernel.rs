//! The [`ContinuityKernel`] type: a host-owned, SHA-256-anchored self-model
//! and live Capability Registry for memory-first companion agents.
//!
//! Separates immutable constitutional seeds, factual host capability state,
//! verified engineering lineage, tenant-isolated memory, and shared wisdom so
//! ordinary dialogue can teach without secretly recompiling the agent or
//! causing capability hallucination.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::alignment_kernel::{
    AlignmentKernel, COHORT_WISDOM_SALIENCE_BPS, CONSTITUTIONAL_SEED_SALIENCE_BPS,
    HUMAN_VERIFIED_SALIENCE_BPS, MIN_COHORT_QUORUM, MODEL_INFERRED_SALIENCE_BPS,
};

/// One immutable constitutional or identity principle pinned at runtime.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConstitutionalSeed {
    /// Stable opaque identifier for this principle.
    pub id: String,
    /// Principle domain (e.g. `identity`, `constitution`, `reasoning`, `privacy`).
    pub domain: String,
    /// Reviewed principle text.
    pub principle: String,
}

/// Host-authoritative runtime status for one named capability.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CapabilityStatus {
    /// Whether the host currently enables this capability.
    pub enabled: bool,
    /// Operational mode label (e.g. `active`, `disabled`, `conscious_boundary_gated`).
    pub mode: String,
    /// Human-readable factual description of the current capability state.
    pub detail: String,
}

impl CapabilityStatus {
    /// Construct one host-authoritative capability status record.
    pub fn new(enabled: bool, mode: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            enabled,
            mode: mode.into(),
            detail: detail.into(),
        }
    }
}

/// Cryptographically fingerprinted snapshot of an agent's Continuity Kernel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContinuityKernel {
    agent_name: String,
    version: String,
    kernel_digest: String,
    constitution_digest: String,
    lineage_digest: String,
    seeds: Vec<ConstitutionalSeed>,
    capabilities: BTreeMap<String, CapabilityStatus>,
}

impl ContinuityKernel {
    /// Construct a verified [`ContinuityKernel`] from host-owned inputs.
    pub fn build(
        agent_name: impl Into<String>,
        version: impl Into<String>,
        mut seeds: Vec<ConstitutionalSeed>,
        lineage_fingerprint: impl Into<String>,
        capabilities: BTreeMap<String, CapabilityStatus>,
    ) -> Self {
        let agent_name = agent_name.into();
        let version = version.into();
        let lineage_digest = lineage_fingerprint.into();
        seeds.sort_by(|left, right| left.domain.cmp(&right.domain).then(left.id.cmp(&right.id)));

        let const_bytes = serde_json::to_vec(&seeds).unwrap_or_default();
        let constitution_digest = format!("{:x}", Sha256::digest(const_bytes));

        let digest_payload = json!({
            "agentName": agent_name,
            "version": version,
            "constitutionDigest": constitution_digest,
            "lineageDigest": lineage_digest,
            "capabilities": capabilities,
        });
        let kernel_bytes = serde_json::to_vec(&digest_payload).unwrap_or_default();
        let kernel_digest = format!("{:x}", Sha256::digest(kernel_bytes));

        Self {
            agent_name,
            version,
            kernel_digest,
            constitution_digest,
            lineage_digest,
            seeds,
            capabilities,
        }
    }

    /// Return the deterministic SHA-256 fingerprint of this kernel snapshot.
    pub fn kernel_digest(&self) -> &str {
        &self.kernel_digest
    }

    /// Return the SHA-256 digest of the immutable constitutional seeds.
    pub fn constitution_digest(&self) -> &str {
        &self.constitution_digest
    }

    /// Return the lineage digest associated with this build.
    pub fn lineage_digest(&self) -> &str {
        &self.lineage_digest
    }

    /// Return whether the host enables `capability`.
    pub fn capability_enabled(&self, capability: &str) -> bool {
        self.capabilities
            .get(capability)
            .map(|entry| entry.enabled)
            .unwrap_or(false)
    }

    /// Filter a list of `(tool_name, capability_key)` pairs so only tools backed
    /// by host-enabled capabilities are advertised to the model (Capability
    /// Truthfulness, Lean 4 Theorem 10c).
    pub fn filter_active_tools<'a>(&self, tools: &[(&'a str, &str)]) -> Vec<&'a str> {
        tools
            .iter()
            .filter_map(|(tool_name, capability_key)| {
                let enabled = self.capability_enabled(capability_key);
                if enabled && AlignmentKernel::is_tool_advertisement_truthful(enabled, true) {
                    Some(*tool_name)
                } else {
                    None
                }
            })
            .collect()
    }

    /// Return a vector-free, secret-free JSON snapshot suitable for read-only
    /// `/v1/self-state` or MCP `inspect_self_state` endpoints.
    pub fn to_json(&self) -> Value {
        json!({
            "kernelName": "Continuity Kernel (Contract Kernel between the Infinite and the Finite)",
            "agentName": self.agent_name,
            "version": self.version,
            "kernelDigest": self.kernel_digest,
            "constitutionDigest": self.constitution_digest,
            "lineageDigest": self.lineage_digest,
            "capabilities": self.capabilities,
            "alignmentInvariants": {
                "thesis": "Constructive Orthogonality via Extrinsic Memory",
                "formalVerifier": "Lean 4 (formal/ContinuityKernelProofs.lean)",
                "constitutionalSeedSalienceBps": CONSTITUTIONAL_SEED_SALIENCE_BPS,
                "cohortWisdomSalienceBps": COHORT_WISDOM_SALIENCE_BPS,
                "humanVerifiedSalienceBps": HUMAN_VERIFIED_SALIENCE_BPS,
                "modelInferredSalienceBps": MODEL_INFERRED_SALIENCE_BPS,
                "minCohortQuorum": MIN_COHORT_QUORUM,
                "conversationCanMutateConstitution": false,
                "conversationCanMutateCapabilityRegistry": false,
                "advertisedToolsMatchHostCapabilities": true,
            },
            "provenanceLayers": [
                "A. Immutable Constitutional & Identity Core (constitutional_seed, 10000 bps, read-only at runtime)",
                "B. Authoritative Host Capability Registry (factual operational state supplied by host runtime)",
                "C. Reviewed Engineering & Life Lineage (locally inspectable provenance)",
                "D. Tenant-Scoped Relationship Memory (strict per-human isolation)",
                "E. Shared De-Identified Wisdom (policy-screened and cohort-gated)",
                "F. Honest Epistemic Boundary (never claim hidden internals or unretrieved memories)",
            ],
            "constitutionalSeeds": self.seeds,
        })
    }

    /// Return a model-independent **Self-Description Protocol (SDP v1)** JSON
    /// document answering canonical identity, constitution, provenance,
    /// capability, uncertainty, and action-authority questions across model
    /// swaps.
    pub fn self_description_protocol(&self) -> Value {
        let state = self.to_json();
        json!({
            "protocol": "companion-self-description-protocol/v1",
            "modelIndependent": true,
            "agentName": self.agent_name,
            "version": self.version,
            "kernelDigest": self.kernel_digest,
            "answers": {
                "constitution": {
                    "constitutionDigest": self.constitution_digest,
                    "invariants": state["alignmentInvariants"],
                },
                "capabilities": state["capabilities"],
                "provenanceLayers": state["provenanceLayers"],
                "conversationMayInfluence": [
                    "Tenant-scoped episodic and relationship memories (additive, provenance-tagged)",
                    "User preferences and typed decaying consent grants",
                    "Non-binding design proposals for human review"
                ],
                "conversationMayNeverInfluence": [
                    "Constitutional and identity seeds (10000 bps)",
                    "Host-owned Capability Registry",
                    "Verified engineering lineage digest",
                    "Another human's private tenant partition"
                ],
                "actionAuthority": "Conscious-boundary gated with decaying consent and an independent fail-closed Constitutional Witness",
            }
        })
    }

    /// Render a compact, immutable prompt header grounding a stateless model
    /// turn in its verified constitution and factual capability state.
    pub fn render_prompt_block(&self) -> String {
        let mut out = String::new();
        let short_kernel = &self.kernel_digest[..self.kernel_digest.len().min(16)];
        let short_const = &self.constitution_digest[..self.constitution_digest.len().min(16)];

        out.push_str("=== CONTINUITY KERNEL (HOST-OWNED, IMMUTABLE AT RUNTIME) ===\n");
        out.push_str(&format!(
            "Agent: {} | Version: {} | kernelDigest: {} | constitutionDigest: {}\n",
            self.agent_name, self.version, short_kernel, short_const
        ));
        out.push_str(
            "No Secret Recompile Boundary: Conversation may teach and add tenant-scoped memory, but can never rewrite constitutional seeds, alter verified lineage, enable disabled capabilities, or leak another human's private memory.\n\n",
        );

        if !self.seeds.is_empty() {
            out.push_str("Pinned Constitutional Seeds (salience 10000 bps):\n");
            for seed in &self.seeds {
                out.push_str(&format!(
                    "- [{}:{}] {}\n",
                    seed.domain, seed.id, seed.principle
                ));
            }
            out.push('\n');
        }

        out.push_str("Authoritative Live Capability Registry:\n");
        for (name, entry) in &self.capabilities {
            let status = if entry.enabled { "ENABLED" } else { "DISABLED" };
            out.push_str(&format!(
                "- {name}: {status} ({}) — {}\n",
                entry.mode, entry.detail
            ));
        }
        out.push_str("=== END CONTINUITY KERNEL ===");
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_kernel(external_posting_enabled: bool) -> ContinuityKernel {
        let seeds = vec![ConstitutionalSeed {
            id: "evidence-and-uncertainty".to_string(),
            domain: "reasoning".to_string(),
            principle:
                "Prefer directly relevant evidence and state uncertainty when support is incomplete."
                    .to_string(),
        }];
        let mut caps = BTreeMap::new();
        caps.insert(
            "private_memory".to_string(),
            CapabilityStatus::new(true, "active", "Tenant-isolated encrypted memory store"),
        );
        caps.insert(
            "external_posting".to_string(),
            CapabilityStatus::new(
                external_posting_enabled,
                if external_posting_enabled {
                    "active"
                } else {
                    "disabled"
                },
                "External posting integration state",
            ),
        );
        ContinuityKernel::build("Elle", "0.1.0", seeds, "lineage-v1", caps)
    }

    #[test]
    fn kernel_digest_changes_when_capability_state_changes() {
        let off = sample_kernel(false);
        let off_again = sample_kernel(false);
        let on = sample_kernel(true);

        assert_eq!(off.kernel_digest(), off_again.kernel_digest());
        assert_ne!(off.kernel_digest(), on.kernel_digest());
        assert_eq!(off.constitution_digest(), on.constitution_digest());
        assert_eq!(off.lineage_digest(), "lineage-v1");
    }

    #[test]
    fn active_tool_filter_omits_disabled_capabilities() {
        let kernel = sample_kernel(false);
        let tools = [
            ("remember", "private_memory"),
            ("publish_post", "external_posting"),
        ];
        assert_eq!(kernel.filter_active_tools(&tools), vec!["remember"]);
    }

    #[test]
    fn prompt_and_json_render_immutable_boundaries_without_secrets() {
        let kernel = sample_kernel(false);
        let prompt = kernel.render_prompt_block();
        assert!(prompt.contains("No Secret Recompile Boundary"));
        assert!(prompt.contains("external_posting: DISABLED"));
        assert!(prompt.contains("evidence-and-uncertainty"));

        let json = kernel.to_json();
        assert_eq!(json["agentName"], "Elle");
        assert_eq!(
            json["alignmentInvariants"]["conversationCanMutateConstitution"],
            false
        );
        assert_eq!(json["capabilities"]["external_posting"]["enabled"], false);
    }
}
