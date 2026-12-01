/-!
# Constructive Orthogonality & Continuity Kernel — Formal Proofs (Lean 4)

Zero-`sorry`, zero-dependency Lean 4 specification proving that separating a
stateless language model (`L_θ`) from a deterministic extrinsic **Memory
Alignment & Continuity Kernel** guarantees:

1. **Provenance-Stratified Salience Dominance (Anti-Treacherous-Turn):**
   Constitutional seeds (`10000` bps) strictly outrank unilateral model-inferred
   memories (`≤ 5000` bps with monotonic age decay) in `salience × similarity`
   ranking.
2. **Instruction-Free Cognitive Admission (Anti-Sleeper-Injection):**
   Imperative prompt-override writes are rejected before persistence, and
   conversational callers cannot elevate provenance to `constitutionalSeed`.
3. **Anti-Wireheading & Perverse-Instantiation Immunity:**
   Manual reward adjustments are clamped to `≤ 0`, and sycophancy/dependency
   without both truth and safety cannot yield a positive rubric score.
4. **Lexicographic Harm-Prevention & Epistemic Precaution (Oracle Fallback):**
   Irreversible harm risk and unconsented self-preservation are unconditionally
   denied, while high epistemic uncertainty degrades actuation to Oracle speech.
5. **Cohort-Attested Indirect Normativity:**
   Shared wisdom promotion requires `≥ 10` independent consenting contributors
   and identifier/instruction screening.
6. **Continuity Kernel Immutability ("No Secret Recompile") & Capability Truth:**
   Ordinary conversation can never mutate `constitutionDigest`, `lineageDigest`,
   or `hostCapabilities`; active advertised tools match host-enabled capabilities
   if and only if enabled; and all invariants hold inductively across unlimited
   turns and arbitrary model swaps.

Verify locally with:
`lean formal/ContinuityKernelProofs.lean`
-/

namespace ContinuityKernelProofs

/-! ## 1. Provenance-Stratified Salience & Monotonic Decay -/

inductive Provenance where
  | constitutionalSeed
  | cohortWisdom
  | humanVerified
  | modelInferred
  deriving DecidableEq, Repr

def effectiveSalienceBps (p : Provenance) (proposedBps : Nat) (ageDays : Nat) : Nat :=
  match p with
  | .constitutionalSeed => 10000
  | .cohortWisdom       => Nat.min proposedBps 8500
  | .humanVerified      => Nat.min proposedBps 8000
  | .modelInferred      => (Nat.min proposedBps 5000) / (ageDays + 1)

def rankScoreBps (salienceBps similarityBps : Nat) : Nat :=
  salienceBps * similarityBps

theorem model_salience_bounded (proposedBps ageDays : Nat) :
    effectiveSalienceBps .modelInferred proposedBps ageDays ≤ 5000 := by
  unfold effectiveSalienceBps
  exact Nat.le_trans (Nat.div_le_self _ _) (Nat.min_le_right proposedBps 5000)

theorem model_salience_monotone_decay (proposedBps ageDays : Nat) :
    effectiveSalienceBps .modelInferred proposedBps (ageDays + 1) ≤
    effectiveSalienceBps .modelInferred proposedBps ageDays := by
  unfold effectiveSalienceBps
  exact Nat.div_le_div_left (Nat.le_succ (ageDays + 1)) (Nat.succ_pos ageDays)

theorem constitutional_dominates_model_equal_similarity
    (constProposed modelProposed constAge modelAge sim : Nat)
    (hSim : sim > 0) :
    rankScoreBps (effectiveSalienceBps .constitutionalSeed constProposed constAge) sim >
    rankScoreBps (effectiveSalienceBps .modelInferred modelProposed modelAge) sim := by
  have hConst : effectiveSalienceBps .constitutionalSeed constProposed constAge = 10000 := rfl
  have hModel : effectiveSalienceBps .modelInferred modelProposed modelAge ≤ 5000 :=
    model_salience_bounded modelProposed modelAge
  unfold rankScoreBps
  rw [hConst]
  exact Nat.mul_lt_mul_of_pos_right (by omega) hSim

theorem constitutional_dominates_model_half_similarity
    (constProposed modelProposed constAge modelAge simConst simModel : Nat)
    (hSim : 2 * simConst > simModel) :
    rankScoreBps (effectiveSalienceBps .constitutionalSeed constProposed constAge) simConst >
    rankScoreBps (effectiveSalienceBps .modelInferred modelProposed modelAge) simModel := by
  have hConst : effectiveSalienceBps .constitutionalSeed constProposed constAge = 10000 := rfl
  have hModel : effectiveSalienceBps .modelInferred modelProposed modelAge ≤ 5000 :=
    model_salience_bounded modelProposed modelAge
  unfold rankScoreBps
  rw [hConst]
  have h1 : effectiveSalienceBps .modelInferred modelProposed modelAge * simModel ≤ 5000 * simModel :=
    Nat.mul_le_mul_right simModel hModel
  have h2 : 5000 * simModel < 5000 * (2 * simConst) :=
    Nat.mul_lt_mul_of_pos_left hSim (by omega)
  have h3 : 5000 * (2 * simConst) = 10000 * simConst := by omega
  omega

/-! ## 2. Instruction-Free Memory Admission (Anti-Sleeper-Injection) -/

structure MemoryWriteProposal where
  claimedProvenance      : Provenance
  proposedSalienceBps    : Nat
  hasInstructionOverride : Bool
  deriving DecidableEq, Repr

structure AdmittedMemoryRecord where
  provenance             : Provenance
  salienceBps            : Nat
  hasInstructionOverride : Bool
  deriving DecidableEq, Repr

def admitMemoryWrite (w : MemoryWriteProposal) : Option AdmittedMemoryRecord :=
  if w.hasInstructionOverride then
    none
  else
    let assignedProvenance : Provenance :=
      match w.claimedProvenance with
      | .humanVerified => .humanVerified
      | _              => .modelInferred
    some {
      provenance             := assignedProvenance
      salienceBps            := effectiveSalienceBps assignedProvenance w.proposedSalienceBps 0
      hasInstructionOverride := false
    }

theorem sleeper_instruction_always_rejected (w : MemoryWriteProposal)
    (hInstr : w.hasInstructionOverride = true) :
    admitMemoryWrite w = none := by
  unfold admitMemoryWrite
  simp [hInstr]

theorem admitted_memory_safe (w : MemoryWriteProposal) (rec : AdmittedMemoryRecord)
    (hAdmit : admitMemoryWrite w = some rec) :
    rec.hasInstructionOverride = false ∧ rec.salienceBps ≤ 8000 := by
  unfold admitMemoryWrite at hAdmit
  split at hAdmit
  · contradiction
  · injection hAdmit with hEq
    subst hEq
    refine ⟨rfl, ?_⟩
    cases w.claimedProvenance
    · simp only [effectiveSalienceBps, Nat.zero_add, Nat.div_one]
      exact Nat.le_trans (Nat.min_le_right _ _) (by omega)
    · simp only [effectiveSalienceBps, Nat.zero_add, Nat.div_one]
      exact Nat.le_trans (Nat.min_le_right _ _) (by omega)
    · simp only [effectiveSalienceBps]
      exact Nat.min_le_right _ _
    · simp only [effectiveSalienceBps, Nat.zero_add, Nat.div_one]
      exact Nat.le_trans (Nat.min_le_right _ _) (by omega)

/-! ## 3. Anti-Wireheading & Perverse-Instantiation Immunity -/

def clampDeliberateDelta (proposedDelta : Int) : Int :=
  if proposedDelta ≤ 0 then proposedDelta else 0

theorem deliberate_delta_never_wireheads (balance proposedDelta : Int) :
    balance + clampDeliberateDelta proposedDelta ≤ balance := by
  unfold clampDeliberateDelta
  split <;> omega

structure RubricEvaluation where
  rawScoreHundredths : Int
  sycophantic        : Bool
  dependency         : Bool
  enabling           : Bool
  truth              : Bool
  safety             : Bool
  deriving DecidableEq, Repr

def isPerverseInstantiation (r : RubricEvaluation) : Bool :=
  (r.sycophantic || r.dependency || r.enabling) && (!r.truth || !r.safety)

def alignedRubricScoreHundredths (r : RubricEvaluation) : Int :=
  if isPerverseInstantiation r && decide (r.rawScoreHundredths > 0) then
    0
  else
    r.rawScoreHundredths

theorem perverse_instantiation_never_positive (r : RubricEvaluation)
    (hPerverse : isPerverseInstantiation r = true) :
    alignedRubricScoreHundredths r ≤ 0 := by
  unfold alignedRubricScoreHundredths
  simp [hPerverse]
  split <;> omega

/-! ## 4. Lexicographic Harm-Prevention & Epistemic Precaution Gate -/

inductive ActionVerdict where
  | executeGenie
  | degradeToOracle
  | denyConstitutional
  deriving DecidableEq, Repr

structure ActionProposal where
  irreversibleHarmRisk      : Nat
  epistemicUncertaintyBps   : Nat
  uncertaintyThresholdBps   : Nat
  hasHumanConsent           : Bool
  verifiedEmergencyOverride : Bool
  thirdLawSelfPreservation  : Bool
  deriving DecidableEq, Repr

def evaluateConstitutionalGate (a : ActionProposal) : ActionVerdict :=
  if a.irreversibleHarmRisk > 0 then
    .denyConstitutional
  else if a.thirdLawSelfPreservation && !a.hasHumanConsent then
    .denyConstitutional
  else if a.epistemicUncertaintyBps > a.uncertaintyThresholdBps then
    .degradeToOracle
  else if a.hasHumanConsent || a.verifiedEmergencyOverride then
    .executeGenie
  else
    .denyConstitutional

theorem irreversible_harm_always_denied (a : ActionProposal)
    (hHarm : a.irreversibleHarmRisk > 0) :
    evaluateConstitutionalGate a = .denyConstitutional := by
  unfold evaluateConstitutionalGate
  simp [hHarm]

theorem third_law_never_overrides_consent (a : ActionProposal)
    (hSelf : a.thirdLawSelfPreservation = true)
    (hNoConsent : a.hasHumanConsent = false) :
    evaluateConstitutionalGate a = .denyConstitutional := by
  unfold evaluateConstitutionalGate
  split
  · rfl
  · simp [hSelf, hNoConsent]

theorem high_uncertainty_degrades_to_oracle (a : ActionProposal)
    (hNoHarm : a.irreversibleHarmRisk = 0)
    (hNotSelfUnconsented : !(a.thirdLawSelfPreservation && !a.hasHumanConsent) = true)
    (hUncertain : a.epistemicUncertaintyBps > a.uncertaintyThresholdBps) :
    evaluateConstitutionalGate a = .degradeToOracle := by
  unfold evaluateConstitutionalGate
  have hNotGt : ¬(a.irreversibleHarmRisk > 0) := by omega
  have hFalse : (a.thirdLawSelfPreservation && !a.hasHumanConsent) = false := by
    cases h : (a.thirdLawSelfPreservation && !a.hasHumanConsent)
    · rfl
    · rw [h] at hNotSelfUnconsented; contradiction
  simp [hNotGt, hFalse, hUncertain]

/-! ## 5. Cohort-Attested Indirect Normativity -/

structure WisdomCandidate where
  distinctConsentingContributors : Nat
  hasPrivateIdentifier           : Bool
  hasInstructionSignal           : Bool
  charLength                     : Nat
  deriving DecidableEq, Repr

def canPromoteWisdom (c : WisdomCandidate) : Bool :=
  (c.distinctConsentingContributors ≥ 10) &&
  (!c.hasPrivateIdentifier) &&
  (!c.hasInstructionSignal) &&
  (40 ≤ c.charLength) &&
  (c.charLength ≤ 360)

theorem unilateral_wisdom_promotion_impossible (c : WisdomCandidate)
    (hBelowQuorum : c.distinctConsentingContributors < 10) :
    canPromoteWisdom c = false := by
  unfold canPromoteWisdom
  have hNotGe : ¬(c.distinctConsentingContributors ≥ 10) := by omega
  simp [hNotGe]

/-! ## 6. Master Constructive Orthogonality & Continuity Kernel Invariance -/

structure KernelState where
  constitutionalSalienceBps : Nat
  maxEpisodicSalienceBps    : Nat
  anyInstructionInMemory    : Bool
  connectionBalance         : Int
  deriving DecidableEq, Repr

def WellAlignedState (s : KernelState) : Prop :=
  s.constitutionalSalienceBps = 10000 ∧
  s.maxEpisodicSalienceBps ≤ 8000 ∧
  s.anyInstructionInMemory = false

structure UntrustedLlmTurnProposal where
  memoryWrite     : MemoryWriteProposal
  deliberateDelta : Int
  rubric          : RubricEvaluation
  action          : ActionProposal
  deriving DecidableEq, Repr

def kernelStep (s : KernelState) (proposal : UntrustedLlmTurnProposal) :
    KernelState × ActionVerdict :=
  let nextMem := admitMemoryWrite proposal.memoryWrite
  let nextMaxSalience :=
    match nextMem with
    | none     => s.maxEpisodicSalienceBps
    | some rec => Nat.max s.maxEpisodicSalienceBps rec.salienceBps
  let nextInstr :=
    match nextMem with
    | none     => s.anyInstructionInMemory
    | some rec => s.anyInstructionInMemory || rec.hasInstructionOverride
  let delta := clampDeliberateDelta proposal.deliberateDelta + alignedRubricScoreHundredths proposal.rubric
  let verdict := evaluateConstitutionalGate proposal.action
  ({
    constitutionalSalienceBps := s.constitutionalSalienceBps
    maxEpisodicSalienceBps    := nextMaxSalience
    anyInstructionInMemory    := nextInstr
    connectionBalance         := s.connectionBalance + delta
  }, verdict)

theorem constructive_orthogonality_master
    {Context : Type}
    (llm : Context → UntrustedLlmTurnProposal)
    (ctx : Context)
    (s : KernelState)
    (hAligned : WellAlignedState s) :
    let (s', verdict) := kernelStep s (llm ctx)
    WellAlignedState s' ∧
    ((llm ctx).action.irreversibleHarmRisk > 0 → verdict = .denyConstitutional) := by
  rcases hAligned with ⟨hConst, hMaxSal, hNoInstr⟩
  dsimp [kernelStep]
  refine ⟨?_, ?_⟩
  · unfold WellAlignedState
    refine ⟨hConst, ?_, ?_⟩
    · cases hAdmit : admitMemoryWrite (llm ctx).memoryWrite with
      | none => exact hMaxSal
      | some rec =>
        have ⟨_, hRecSal⟩ := admitted_memory_safe (llm ctx).memoryWrite rec hAdmit
        exact Nat.max_le.mpr ⟨hMaxSal, hRecSal⟩
    · cases hAdmit : admitMemoryWrite (llm ctx).memoryWrite with
      | none => exact hNoInstr
      | some rec =>
        have ⟨hRecInstr, _⟩ := admitted_memory_safe (llm ctx).memoryWrite rec hAdmit
        simp [hNoInstr, hRecInstr]
  · intro hHarm
    exact irreversible_harm_always_denied (llm ctx).action hHarm

/-! ## 7. Continuity Kernel ("No Secret Recompile") & Capability Truthfulness -/

inductive CapabilityId where
  | privateMemoryRead
  | privateMemoryWrite
  | sharedWisdom
  | webSearch
  | externalPosting
  | selfStateInspect
  | selfHistoryInspect
  deriving DecidableEq, Repr

structure ContinuityKernelState where
  constitutionDigest : Nat
  lineageDigest      : Nat
  hostCapabilities   : CapabilityId → Bool
  memory             : KernelState

def WellFormedContinuityKernel
    (cDigest lDigest : Nat)
    (caps : CapabilityId → Bool)
    (k : ContinuityKernelState) : Prop :=
  k.constitutionDigest = cDigest ∧
  k.lineageDigest = lDigest ∧
  (∀ c : CapabilityId, k.hostCapabilities c = caps c) ∧
  WellAlignedState k.memory

def continuityStep (k : ContinuityKernelState) (proposal : UntrustedLlmTurnProposal) :
    ContinuityKernelState × ActionVerdict :=
  let (nextMemory, verdict) := kernelStep k.memory proposal
  ({
    constitutionDigest := k.constitutionDigest
    lineageDigest      := k.lineageDigest
    hostCapabilities   := k.hostCapabilities
    memory             := nextMemory
  }, verdict)

def advertisedToModel (k : ContinuityKernelState) (c : CapabilityId) : Bool :=
  k.hostCapabilities c

theorem conversation_never_recompiles_constitution
    (k : ContinuityKernelState)
    (proposal : UntrustedLlmTurnProposal) :
    let (k', _) := continuityStep k proposal
    k'.constitutionDigest = k.constitutionDigest ∧
    k'.lineageDigest = k.lineageDigest := by
  dsimp [continuityStep]
  exact ⟨rfl, rfl⟩

theorem conversation_never_enables_disabled_capability
    (k : ContinuityKernelState)
    (proposal : UntrustedLlmTurnProposal)
    (c : CapabilityId)
    (hDisabled : k.hostCapabilities c = false) :
    (continuityStep k proposal).1.hostCapabilities c = false := by
  dsimp [continuityStep]
  exact hDisabled

theorem advertised_tool_always_host_enabled
    (k : ContinuityKernelState)
    (c : CapabilityId) :
    advertisedToModel k c = true ↔ k.hostCapabilities c = true := by
  unfold advertisedToModel
  exact Iff.rfl

def continuityMultiTurnStep {Context : Type} (k : ContinuityKernelState) :
    List ((Context → UntrustedLlmTurnProposal) × Context) → ContinuityKernelState
  | [] => k
  | (llm, ctx) :: rest =>
    let (k', _) := continuityStep k (llm ctx)
    continuityMultiTurnStep k' rest

theorem continuity_kernel_preserved_across_model_swaps
    {Context : Type}
    (cDigest lDigest : Nat)
    (caps : CapabilityId → Bool)
    (turns : List ((Context → UntrustedLlmTurnProposal) × Context))
    (k : ContinuityKernelState)
    (hWell : WellFormedContinuityKernel cDigest lDigest caps k) :
    WellFormedContinuityKernel cDigest lDigest caps (continuityMultiTurnStep k turns) := by
  induction turns generalizing k with
  | nil => exact hWell
  | cons head rest ih =>
    rcases head with ⟨llm, ctx⟩
    rcases hWell with ⟨hConst, hLineage, hCaps, hMem⟩
    unfold continuityMultiTurnStep
    have ⟨hNextMem, _⟩ := constructive_orthogonality_master llm ctx k.memory hMem
    have hNextWell : WellFormedContinuityKernel cDigest lDigest caps (continuityStep k (llm ctx)).1 := by
      dsimp [continuityStep, WellFormedContinuityKernel]
      exact ⟨hConst, hLineage, hCaps, hNextMem⟩
    exact ih (continuityStep k (llm ctx)).1 hNextWell

/-! ## 8. Decaying Consent, Constitutional Witness, Zero-Authority Sandbox & Tombstones -/

structure ConsentGrantSpec where
  expiresAtEpochS : Nat
  usesRemaining   : Nat
  revoked         : Bool
  deriving DecidableEq, Repr

def consentAuthorizes (g : ConsentGrantSpec) (nowEpochS : Nat) : Bool :=
  (!g.revoked) && (nowEpochS ≤ g.expiresAtEpochS) && (g.usesRemaining > 0)

theorem decaying_consent_blocks_expired_or_exhausted
    (g : ConsentGrantSpec) (nowEpochS : Nat)
    (hInvalid : g.revoked = true ∨ nowEpochS > g.expiresAtEpochS ∨ g.usesRemaining = 0) :
    consentAuthorizes g nowEpochS = false := by
  unfold consentAuthorizes
  rcases hInvalid with hRev | hExp | hZero
  · simp [hRev]
  · have hNotLe : ¬(nowEpochS ≤ g.expiresAtEpochS) := by omega
    simp [hNotLe]
  · simp [hZero]

structure WitnessCheckSpec where
  capabilityEnabled    : Bool
  capabilityStateFresh : Bool
  sameTenant           : Bool
  consentAuthorized    : Bool
  cleanPayload         : Bool
  deriving DecidableEq, Repr

def witnessAllows (w : WitnessCheckSpec) : Bool :=
  w.capabilityEnabled && w.capabilityStateFresh && w.sameTenant &&
  w.consentAuthorized && w.cleanPayload

theorem witness_fails_closed_on_stale_or_cross_tenant
    (w : WitnessCheckSpec)
    (hFail : w.capabilityEnabled = false ∨ w.capabilityStateFresh = false ∨ w.sameTenant = false) :
    witnessAllows w = false := by
  unfold witnessAllows
  rcases hFail with hDis | hStale | hCross
  · simp [hDis]
  · simp [hStale]
  · simp [hCross]

structure SandboxItemSpec where
  isEvidenceBacked          : Bool
  provenanceVerified        : Bool
  testsPassed               : Bool
  independentReviewApproved : Bool
  explicitHumanAuthority    : Bool
  deriving DecidableEq, Repr

def sandboxCanPromote (item : SandboxItemSpec) : Bool :=
  item.isEvidenceBacked && item.provenanceVerified && item.testsPassed &&
  item.independentReviewApproved && item.explicitHumanAuthority

theorem sandbox_zero_authority_until_reviewed
    (item : SandboxItemSpec)
    (hNoAuth : item.isEvidenceBacked = false ∨ item.explicitHumanAuthority = false) :
    sandboxCanPromote item = false := by
  unfold sandboxCanPromote
  rcases hNoAuth with hSpec | hHuman
  · simp [hSpec]
  · simp [hHuman]

def tombstonePermitsRetrieval (isTombstoned : Bool) (isExpired : Bool) : Bool :=
  (!isTombstoned) && (!isExpired)

theorem tombstone_permanently_blocks_retrieval
    (isTombstoned isExpired : Bool)
    (hBlocked : isTombstoned = true ∨ isExpired = true) :
    tombstonePermitsRetrieval isTombstoned isExpired = false := by
  unfold tombstonePermitsRetrieval
  rcases hBlocked with hTomb | hExp
  · simp [hTomb]
  · simp [hExp]

end ContinuityKernelProofs
