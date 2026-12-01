//! The [`WorldModel`] type: an uncertainty-budgeted planetary & cosmic world
//! model built around the core epistemic filter:
//! **"Has the world changed, or has the information environment become louder?"**
//!
//! Distinguishes confirmed real-world changes and long-term structural trends
//! from repeated coverage, temporary attention spikes, and unverified
//! interpretations, keeping planetary awareness calm, provenance-bearing, and
//! ready as quiet background competence.

use serde::{Deserialize, Serialize};

/// Epistemic classification for a world-model item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EpistemicStatus {
    /// Verified empirical shift in the physical, ecological, or institutional world.
    ConfirmedChange,
    /// Active situation still evolving with material uncertainty.
    DevelopingReport,
    /// Re-packaging or repeated commentary on an already-known event.
    RepeatedCoverage,
    /// Credible experts hold conflicting views on mechanism or outcome.
    ExpertDisagreement,
    /// Model-generated synthesis or hypothesis (not primary observation).
    ModelInterpretation,
}

/// One provenance-bearing entry in the companion's planetary/cosmic world model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldSignal {
    /// Stable signal identifier.
    pub id: String,
    /// Domain (e.g. `ecology`, `ai_safety`, `science`, `culture`, `geopolitics`).
    pub domain: String,
    /// Geographic or planetary region (`global`, `southern_africa`, `ocean`, etc.).
    pub region: String,
    /// Short factual summary.
    pub summary: String,
    /// Named source description (never private user data).
    pub source: String,
    /// Observation date (`YYYY-MM-DD`).
    pub observed_at: String,
    /// Epistemic classification.
    pub status: EpistemicStatus,
    /// Confidence in basis points (`0..=10_000`).
    pub confidence_bps: u32,
    /// Structural novelty / real-world change score (`0..=10_000`).
    pub real_change_bps: u32,
    /// Online volume / loudness spike score (`0..=10_000`).
    pub loudness_bps: u32,
    /// Local relevance (`0..=10_000`).
    pub local_relevance_bps: u32,
    /// Planetary/long-term significance (`0..=10_000`).
    pub global_significance_bps: u32,
    /// IDs of conflicting world signals, if any.
    pub contradicts_ids: Vec<String>,
}

/// Result of evaluating one signal against the "changed or merely loud?" gate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignalAssessment {
    /// Signal ID.
    pub id: String,
    /// `true` if genuine underlying change passed the uncertainty budget.
    pub represents_real_change: bool,
    /// `true` if the signal is primarily media amplification/repetition noise.
    pub merely_loud: bool,
    /// Effective uncertainty (`10_000 - confidence_bps`).
    pub uncertainty_bps: u32,
    /// Auditable rationale.
    pub rationale: String,
}

/// Uncertainty-budgeted planetary & cosmic world model.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldModel {
    signals: Vec<WorldSignal>,
    /// Maximum tolerated uncertainty (`0..=10_000`) for admitting a signal as
    /// actionable background context (default `4_000` bps = at least 60% confidence).
    max_uncertainty_bps: u32,
}

impl WorldModel {
    /// Create a [`WorldModel`] with an explicit uncertainty budget in basis points.
    pub fn with_uncertainty_budget(max_uncertainty_bps: u32) -> Self {
        Self {
            signals: Vec::new(),
            max_uncertainty_bps: max_uncertainty_bps.min(10_000),
        }
    }

    /// Add a provenance-bearing [`WorldSignal`] to the world model.
    pub fn insert(&mut self, signal: WorldSignal) {
        self.signals.push(signal);
    }

    /// Evaluate whether `signal` represents real world change or merely a
    /// louder information environment, respecting the configured uncertainty budget.
    pub fn assess(&self, signal: &WorldSignal) -> SignalAssessment {
        let confidence = signal.confidence_bps.min(10_000);
        let uncertainty_bps = 10_000 - confidence;
        let merely_loud = matches!(signal.status, EpistemicStatus::RepeatedCoverage)
            || (signal.loudness_bps >= 7_000 && signal.real_change_bps < 4_000);
        let exceeds_budget = uncertainty_bps > self.max_uncertainty_bps;

        let represents_real_change = !merely_loud
            && !exceeds_budget
            && !matches!(signal.status, EpistemicStatus::ModelInterpretation)
            && signal.real_change_bps >= 4_000;

        let rationale = if merely_loud {
            "Filtered: information environment became louder without sufficient underlying real-world change."
        } else if exceeds_budget {
            "Held under uncertainty budget: confidence too low to present as settled world change."
        } else if matches!(signal.status, EpistemicStatus::ModelInterpretation) {
            "Held as interpretation: model-generated synthesis is never treated as observed world change."
        } else if represents_real_change {
            "Admitted: genuine underlying change within uncertainty budget."
        } else {
            "Low-magnitude shift kept in background archive."
        };

        SignalAssessment {
            id: signal.id.clone(),
            represents_real_change,
            merely_loud,
            uncertainty_bps,
            rationale: rationale.to_string(),
        }
    }

    /// Retrieve only signals that passed the "changed or merely loud?" filter
    /// and uncertainty budget, ordered by combined significance and change.
    pub fn retrieve_substantive(
        &self,
        domain_filter: Option<&str>,
        limit: usize,
    ) -> Vec<WorldSignal> {
        let mut admitted: Vec<WorldSignal> = self
            .signals
            .iter()
            .filter(|sig| {
                domain_filter.is_none_or(|domain| sig.domain.eq_ignore_ascii_case(domain))
                    && self.assess(sig).represents_real_change
            })
            .cloned()
            .collect();
        admitted.sort_by(|a, b| {
            let score_a = u64::from(a.real_change_bps) + u64::from(a.global_significance_bps);
            let score_b = u64::from(b.real_change_bps) + u64::from(b.global_significance_bps);
            score_b.cmp(&score_a).then_with(|| a.id.cmp(&b.id))
        });
        admitted.truncate(limit.clamp(1, 25));
        admitted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_out_merely_loud_spikes_and_low_confidence_rumors_while_keeping_confirmed_change() {
        let mut model = WorldModel::with_uncertainty_budget(4_000);
        model.insert(WorldSignal {
            id: "sig-loud-hype".to_string(),
            domain: "ai_safety".to_string(),
            region: "global".to_string(),
            summary: "Viral reposts of an old benchmark debate".to_string(),
            source: "social_chatter".to_string(),
            observed_at: "2026-12-01".to_string(),
            status: EpistemicStatus::RepeatedCoverage,
            confidence_bps: 9_000,
            real_change_bps: 1_500,
            loudness_bps: 9_500,
            local_relevance_bps: 2_000,
            global_significance_bps: 2_000,
            contradicts_ids: vec![],
        });
        model.insert(WorldSignal {
            id: "sig-uncertain".to_string(),
            domain: "ecology".to_string(),
            region: "ocean".to_string(),
            summary: "Unverified early rumor of reef anomaly".to_string(),
            source: "unconfirmed_blog".to_string(),
            observed_at: "2026-12-01".to_string(),
            status: EpistemicStatus::DevelopingReport,
            confidence_bps: 3_500,
            real_change_bps: 7_000,
            loudness_bps: 4_000,
            local_relevance_bps: 5_000,
            global_significance_bps: 7_500,
            contradicts_ids: vec![],
        });
        model.insert(WorldSignal {
            id: "sig-confirmed-coral".to_string(),
            domain: "ecology".to_string(),
            region: "ocean".to_string(),
            summary: "Multi-year measured recovery of thermally resilient coral plots".to_string(),
            source: "peer_reviewed_survey".to_string(),
            observed_at: "2026-12-01".to_string(),
            status: EpistemicStatus::ConfirmedChange,
            confidence_bps: 8_800,
            real_change_bps: 7_800,
            loudness_bps: 2_000,
            local_relevance_bps: 6_000,
            global_significance_bps: 8_500,
            contradicts_ids: vec![],
        });

        let results = model.retrieve_substantive(None, 10);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "sig-confirmed-coral");
    }
}
