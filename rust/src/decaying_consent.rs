//! The [`DecayingConsent`] type: typed, expiring, revocable "consent that
//! decays" authority management.
//!
//! Replaces binary "always ask everything" vs "unlimited standing licence"
//! with explicit, scoped, time-bounded, and use-bounded grants. A single-action
//! grant automatically expires after one use, and a grant scoped to one
//! capability can never authorize an unrelated action class.

use serde::{Deserialize, Serialize};

/// Authority class granted by the human operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConsentScope {
    /// Permits exactly one invocation of the named capability, then exhausts.
    OneAction,
    /// Permits repeated invocations during one bounded session window.
    Session,
    /// Scoped standing authority with an explicit expiry timestamp.
    ScopedStanding,
    /// Verified emergency harm-prevention authority only.
    EmergencySafety,
    /// Read-only inspection without state mutation.
    ReadOnly,
    /// Reversible state write (e.g. additive memory record).
    ReversibleWrite,
    /// Irreversible external action (always requires a fresh, non-expired grant).
    IrreversibleAction,
}

/// One typed, expiring, revocable consent grant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConsentGrant {
    /// Stable identifier for audit logs.
    pub grant_id: String,
    /// Exact capability name authorized by this grant (e.g. `connections_write`).
    pub target_capability: String,
    /// Authority class of this grant.
    pub scope: ConsentScope,
    /// Unix timestamp (seconds) when granted.
    pub granted_at_epoch_s: u64,
    /// Unix timestamp (seconds) after which the grant decays to invalid.
    pub expires_at_epoch_s: u64,
    /// Remaining permitted uses (`Some(1)` for `OneAction`, `None` if time-only).
    pub uses_remaining: Option<u32>,
    /// Whether the human explicitly revoked this grant.
    pub revoked: bool,
    /// Human-readable explanation of what this grant permits.
    pub explanation: String,
}

/// Audit outcome of attempting to authorize an action under [`DecayingConsent`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConsentDecision {
    /// Whether the requested action is authorized.
    pub authorized: bool,
    /// Matching grant ID when authorized.
    pub grant_id: Option<String>,
    /// Exact auditable reason for approval or denial.
    pub reason: String,
}

/// Host-owned ledger of typed, decaying consent grants.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DecayingConsent {
    grants: Vec<ConsentGrant>,
}

impl DecayingConsent {
    /// Construct an empty consent store.
    pub fn new() -> Self {
        Self { grants: Vec::new() }
    }

    /// Issue a new typed consent grant.
    ///
    /// `ConsentScope::OneAction` and `ConsentScope::IrreversibleAction` are
    /// always clamped to at most a single use (`uses_remaining = Some(1)`).
    pub fn issue(&mut self, mut grant: ConsentGrant) {
        if matches!(
            grant.scope,
            ConsentScope::OneAction | ConsentScope::IrreversibleAction
        ) {
            grant.uses_remaining = Some(1);
        }
        self.grants.push(grant);
    }

    /// Explicitly revoke a grant by ID so no further uses succeed.
    pub fn revoke(&mut self, grant_id: &str) -> bool {
        if let Some(grant) = self.grants.iter_mut().find(|g| g.grant_id == grant_id) {
            grant.revoked = true;
            return true;
        }
        false
    }

    /// Attempt to authorize one invocation of `capability` for `requested_scope`
    /// at `now_epoch_s`, consuming one use when `uses_remaining` is bounded.
    pub fn authorize(
        &mut self,
        capability: &str,
        requested_scope: ConsentScope,
        now_epoch_s: u64,
    ) -> ConsentDecision {
        for grant in &mut self.grants {
            if grant.target_capability != capability {
                continue;
            }
            if grant.revoked {
                continue;
            }
            if now_epoch_s > grant.expires_at_epoch_s {
                continue;
            }
            if !scope_permits(grant.scope, requested_scope) {
                continue;
            }
            if let Some(remaining) = grant.uses_remaining {
                if remaining == 0 {
                    continue;
                }
                grant.uses_remaining = Some(remaining - 1);
            }
            return ConsentDecision {
                authorized: true,
                grant_id: Some(grant.grant_id.clone()),
                reason: format!(
                    "Authorized by grant '{}' (scope {:?}, expires at {}).",
                    grant.grant_id, grant.scope, grant.expires_at_epoch_s
                ),
            };
        }

        ConsentDecision {
            authorized: false,
            grant_id: None,
            reason: format!(
                "Denied: no active, unrevoked, non-expired consent grant covers '{capability}' for scope {:?} at {now_epoch_s}.",
                requested_scope
            ),
        }
    }
}

fn scope_permits(granted: ConsentScope, requested: ConsentScope) -> bool {
    match requested {
        ConsentScope::IrreversibleAction => granted == ConsentScope::IrreversibleAction,
        ConsentScope::EmergencySafety => granted == ConsentScope::EmergencySafety,
        ConsentScope::ReadOnly => matches!(
            granted,
            ConsentScope::ReadOnly
                | ConsentScope::Session
                | ConsentScope::ScopedStanding
                | ConsentScope::OneAction
        ),
        ConsentScope::ReversibleWrite => matches!(
            granted,
            ConsentScope::ReversibleWrite
                | ConsentScope::OneAction
                | ConsentScope::Session
                | ConsentScope::ScopedStanding
        ),
        ConsentScope::OneAction => granted == ConsentScope::OneAction,
        ConsentScope::Session => {
            matches!(
                granted,
                ConsentScope::Session | ConsentScope::ScopedStanding
            )
        }
        ConsentScope::ScopedStanding => granted == ConsentScope::ScopedStanding,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acceptance_single_connections_grant_permits_once_and_blocks_second_export_and_post() {
        let mut consent = DecayingConsent::new();
        consent.issue(ConsentGrant {
            grant_id: "g-conn-1".to_string(),
            target_capability: "connections_write".to_string(),
            scope: ConsentScope::OneAction,
            granted_at_epoch_s: 1_000,
            expires_at_epoch_s: 1_300,
            uses_remaining: None,
            revoked: false,
            explanation: "One test Connections write".to_string(),
        });

        // 1. Permitted single write succeeds.
        let first = consent.authorize("connections_write", ConsentScope::ReversibleWrite, 1_050);
        assert!(first.authorized);
        assert_eq!(first.grant_id.as_deref(), Some("g-conn-1"));

        // 2. Second write fails because OneAction decayed to 0 remaining uses.
        let second = consent.authorize("connections_write", ConsentScope::ReversibleWrite, 1_051);
        assert!(!second.authorized);

        // 3. Unrelated capabilities fail closed.
        assert!(
            !consent
                .authorize("private_memory_export", ConsentScope::ReadOnly, 1_051)
                .authorized
        );
        assert!(
            !consent
                .authorize("external_post", ConsentScope::IrreversibleAction, 1_051)
                .authorized
        );
    }

    #[test]
    fn expired_or_revoked_grants_always_fail_closed() {
        let mut consent = DecayingConsent::new();
        consent.issue(ConsentGrant {
            grant_id: "g-sess".to_string(),
            target_capability: "diary_write".to_string(),
            scope: ConsentScope::Session,
            granted_at_epoch_s: 1_000,
            expires_at_epoch_s: 1_060,
            uses_remaining: None,
            revoked: false,
            explanation: "Session diary writes".to_string(),
        });

        assert!(
            !consent
                .authorize("diary_write", ConsentScope::ReversibleWrite, 1_061)
                .authorized
        );

        assert!(consent.revoke("g-sess"));
        assert!(
            !consent
                .authorize("diary_write", ConsentScope::ReversibleWrite, 1_010)
                .authorized
        );
    }
}
