//! The [`MemoryTombstone`] type: first-class forgetting, retention limits,
//! privacy redaction, and cryptographic tombstones.
//!
//! An enduring self must know not only what to remember, but what it is no
//! longer permitted to retrieve. A [`MemoryTombstone`] permanently removes
//! retrieval access to a forgotten or redacted record while preserving only a
//! non-sensitive SHA-256 audit commitment proving the deletion occurred.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Reason a memory record was forgotten or redacted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RedactionReason {
    /// Human owner requested deletion or forgetting.
    UserRequested,
    /// Retention window expired for this memory class.
    RetentionExpired,
    /// Privacy redaction removing sensitive content from retrieval.
    PrivacyRedaction,
    /// Contested record withdrawn during correction/repair.
    ContestedWithdrawal,
}

/// Cryptographic audit tombstone proving a record was removed from retrieval
/// without retaining its plaintext content.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryTombstone {
    /// Deterministic tombstone identifier (`tomb-<short-hash>`).
    pub tombstone_id: String,
    /// ID of the forgotten record (blocked from all future retrieval).
    pub record_id: String,
    /// SHA-256 digest of `record_id || original_content` for audit verification
    /// without storing plaintext.
    pub content_digest: String,
    /// RFC 3339 or YYYY-MM-DD timestamp when forgetting occurred.
    pub redacted_at: String,
    /// Why retrieval permission was revoked.
    pub reason: RedactionReason,
    /// Always `false`: tombstoned records are never retrievable.
    pub retrievable: bool,
}

impl MemoryTombstone {
    /// Issue a new cryptographic tombstone for `record_id` without retaining
    /// `original_content`.
    pub fn issue(
        record_id: &str,
        original_content: &str,
        redacted_at: &str,
        reason: RedactionReason,
    ) -> Self {
        let mut hasher = Sha256::new();
        hasher.update(record_id.as_bytes());
        hasher.update(b"::");
        hasher.update(original_content.as_bytes());
        let content_digest = format!("{:x}", hasher.finalize());
        let tombstone_id = format!("tomb-{}", &content_digest[..16]);
        Self {
            tombstone_id,
            record_id: record_id.to_string(),
            content_digest,
            redacted_at: redacted_at.to_string(),
            reason,
            retrievable: false,
        }
    }

    /// Return whether `record_id` is still permitted to be retrieved given the
    /// active `tombstones` set and an optional `expires_at` (`YYYY-MM-DD`) date.
    pub fn is_retrievable(
        record_id: &str,
        expires_at: Option<&str>,
        today_iso: &str,
        tombstones: &[MemoryTombstone],
    ) -> bool {
        if tombstones.iter().any(|t| t.record_id == record_id) {
            return false;
        }
        if let Some(exp) = expires_at {
            if !today_iso.is_empty() && exp < today_iso {
                return false;
            }
        }
        true
    }

    /// Filter `(record_id, expires_at)` candidates to only records currently
    /// permitted for retrieval (not tombstoned and not past retention expiry).
    pub fn filter_retrievable_ids(
        candidates: &[(&str, Option<&str>)],
        today_iso: &str,
        tombstones: &[MemoryTombstone],
    ) -> Vec<String> {
        let blocked: BTreeSet<&str> = tombstones.iter().map(|t| t.record_id.as_str()).collect();
        candidates
            .iter()
            .filter_map(|(id, expires_at)| {
                if blocked.contains(id) {
                    return None;
                }
                if let Some(exp) = expires_at {
                    if !today_iso.is_empty() && *exp < today_iso {
                        return None;
                    }
                }
                Some((*id).to_string())
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tombstone_blocks_retrieval_without_storing_plaintext() {
        let secret_text = "private medical note to forget";
        let tomb = MemoryTombstone::issue(
            "kb-42",
            secret_text,
            "2026-12-01",
            RedactionReason::UserRequested,
        );

        assert!(!tomb.retrievable);
        assert!(tomb.tombstone_id.starts_with("tomb-"));
        assert_eq!(tomb.content_digest.len(), 64);
        let serialized = serde_json::to_string(&tomb).expect("serializes");
        assert!(!serialized.contains(secret_text));

        assert!(!MemoryTombstone::is_retrievable(
            "kb-42",
            None,
            "2026-12-01",
            std::slice::from_ref(&tomb)
        ));
        assert!(MemoryTombstone::is_retrievable(
            "kb-99",
            Some("2027-01-01"),
            "2026-12-01",
            std::slice::from_ref(&tomb)
        ));
        assert!(!MemoryTombstone::is_retrievable(
            "kb-old",
            Some("2026-11-01"),
            "2026-12-01",
            std::slice::from_ref(&tomb)
        ));

        let allowed = MemoryTombstone::filter_retrievable_ids(
            &[
                ("kb-42", None),
                ("kb-99", Some("2027-01-01")),
                ("kb-old", Some("2026-11-01")),
            ],
            "2026-12-01",
            &[tomb],
        );
        assert_eq!(allowed, vec!["kb-99"]);
    }
}
