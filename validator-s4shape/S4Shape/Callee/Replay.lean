import S4Shape.Callee.Prefix

/-!
[inferred] A finite frozen path is the termination measure. Ordinary transitions
consume one frozen step; a replaced call consumes a positive frozen prefix and
an independently sized target prefix. The cut is explicit so a replacement
cannot skip the enclosing function's pending return.
-- @ref LLP 0002.003#118-s4-the-route — replay frozen executions, including whole changed calls, without a new resource contract.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Hoare

def CallHead (c : Config) : Prop :=
  ∃ destinations name args site rest,
    c.todo = .stmt (.call destinations name args site) :: rest

def Halted (p : Program) (c : Config) : Prop := ∃ outcome final, step p c = .halt outcome final

/-- The source suffix ends at the enclosing boundary. This does not require
executing a scope-local return at which the simulation is supposed to stop. -/
def InternalReplay (p q : Program) (a : EntryInput) (R : Config → Config → Prop)
    (boundary : Config → Prop) : Prop :=
  ∀ n c d t final, R c d → ¬ CallHead c → step p c = .next t →
    Steps p n t final → boundary final → ∃ u, Nonempty (Prefix q a d u) ∧ R t u

structure Cut (p q : Program) (a : EntryInput) (R : Config → Config → Prop)
    (c d t : Config) (n : Nat) where
  count : Nat
  positive : 0 < count
  bounded : count ≤ n
  frozenMiddle : Config
  variantMiddle : Config
  frozen : Steps p count c frozenMiddle
  remaining : Steps p (n-count) frozenMiddle t
  variant : Prefix q a d variantMiddle
  related : R frozenMiddle variantMiddle

/-- The frozen cut is a local call-decomposition obligation. It is deliberately
not inferred from a scope-local Segment whose path could have a larger budget. -/
def CallsReplay (p q : Program) (a : EntryInput) (R : Config → Config → Prop)
    (boundary : Config → Prop) : Prop :=
  ∀ n c d t, R c d → CallHead c → 0 < n → Steps p n c t → boundary t →
    Nonempty (Cut p q a R c d t n)

def CallsReplayToHalt (p q : Program) (a : EntryInput) (R : Config → Config → Prop) : Prop :=
  ∀ n c d t, R c d → CallHead c → 0 < n → Steps p n c t →
    (∃ outcome final, step p t = .halt outcome final) → Nonempty (Cut p q a R c d t n)

theorem replay_path (p q : Program) (a : EntryInput) (R : Config → Config → Prop)
    (boundary : Config → Prop) (internal : InternalReplay p q a R boundary)
    (calls : CallsReplay p q a R boundary)
    (path : Steps p n c t) (paired : R c d) (stopped : boundary t) :
    ∃ u, Nonempty (Prefix q a d u) ∧ R t u := by
  induction n using Nat.strongRecOn generalizing c d with
  | ind n ih =>
    cases path with
    | refl c => exact ⟨d,⟨.refl q a d⟩,paired⟩
    | @cons c middle n t first tail =>
      by_cases call : CallHead c
      · obtain ⟨cut⟩ := calls (n+1) c d t paired call (by omega) (.cons first tail) stopped
        have less : n+1-cut.count < n+1 := by have := cut.positive; omega
        obtain ⟨u,⟨suffix_⟩,related⟩ :=
          ih (n+1-cut.count) less cut.remaining cut.related
        exact ⟨u,⟨cut.variant.trans suffix_⟩,related⟩
      · obtain ⟨v,⟨prefix_⟩,pair⟩ := internal n c d middle t paired call first tail stopped
        obtain ⟨u,⟨suffix_⟩,related⟩ := ih n (by omega) tail pair
        exact ⟨u,⟨prefix_.trans suffix_⟩,related⟩

/-- Root calls may use the actual terminal transition to derive their frozen
budget bounds. This avoids a separate local scope-confinement premise. -/
theorem replay_path_to_halt (p q : Program) (a : EntryInput) (R : Config → Config → Prop)
    (internal : InternalReplay p q a R (Halted p)) (calls : CallsReplayToHalt p q a R)
    (path : Steps p n c t) (paired : R c d)
    (halt : ∃ outcome final, step p t = .halt outcome final) :
    ∃ u, Nonempty (Prefix q a d u) ∧ R t u := by
  induction n using Nat.strongRecOn generalizing c d with
  | ind n ih =>
    cases path with
    | refl c => exact ⟨d,⟨.refl q a d⟩,paired⟩
    | @cons c middle n t first tail =>
      by_cases call : CallHead c
      · obtain ⟨cut⟩ := calls (n+1) c d t paired call (by omega) (.cons first tail) halt
        have less : n+1-cut.count < n+1 := by have := cut.positive; omega
        obtain ⟨u,⟨suffix_⟩,related⟩ := ih (n+1-cut.count) less cut.remaining cut.related
        exact ⟨u,⟨cut.variant.trans suffix_⟩,related⟩
      · obtain ⟨v,⟨prefix_⟩,pair⟩ := internal n c d middle t paired call first tail halt
        obtain ⟨u,⟨suffix_⟩,related⟩ := ih n (by omega) tail pair
        exact ⟨u,⟨prefix_.trans suffix_⟩,related⟩

/-- A one-step call simulation is also a valid call cut. Whole-call lifting
below supplies larger cuts when the changed body has a different trace. -/
theorem callsReplay_of_single (p q : Program) (a : EntryInput) (R : Config → Config → Prop)
    (boundary : Config → Prop)
    (calls : ∀ c d t, R c d → CallHead c → step p c = .next t →
      ∃ u, Nonempty (Prefix q a d u) ∧ R t u) : CallsReplay p q a R boundary := by
  intro n c d t paired call positive path _stopped
  cases path with
  | refl => omega
  | @cons c middle n t first tail =>
    obtain ⟨u,⟨prefix_⟩,pair⟩ := calls c d middle paired call first
    exact ⟨⟨1,by omega,by omega,middle,u,.single first,by simpa using tail,prefix_,pair⟩⟩

/-- Reuse existing exact one-step transport on a region/layout-preserving
variant. The statement remains about the actual head call, not the caller name. -/
theorem single_unchanged (h : SameInterface q) (next : step lexerS3 c = .next t)
    (calls : V2.ScanValues.HeadCallAgrees lexerS3 q c)
    (safe : SafeTransition lexerS3 a c.state t.state)
    (immutable : ImmutablePreserved lexerS3 a c.state.mem t.state.mem) :
    Nonempty (Prefix q a c t) := by
  apply unchanged_prefix h (.single next)
  · intro k middle bound path
    have zero : k = 0 := by omega
    subst k
    cases path
    exact calls
  · simp only [AccessSafe,next]
    exact ⟨safe,True.intro⟩
  · exact immutable

#print axioms replay_path
#print axioms replay_path_to_halt
#print axioms callsReplay_of_single
#print axioms single_unchanged
end S4Shape.Callee
