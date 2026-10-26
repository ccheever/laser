import S4Shape.V2.RootSplit

/-!
[observed] A successful checked observation retains all three returned counts.
The payload may select tokens or refusals; the count fields are always retained.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exact checked return observations.
-/
namespace S4Shape.V2.RootValues
open Validator Showcase.FragmentV1

theorem checked_counts (a : EntryInput) (m : Mem) (initialized : Addr → Bool)
    (ntok nref consumed : Nat) (observation : Observation)
    (checked : observeChecked a m initialized ntok nref consumed = some observation) :
    observation.ntok = ntok ∧ observation.nref = nref ∧ observation.consumed = consumed := by
  unfold observeChecked at checked
  split at checked
  · cases Option.some.inj checked
    exact ⟨rfl,rfl,rfl⟩
  · contradiction

theorem observed_return_shape (a : EntryInput) (result : Result) (values : List Value)
    (observation : Observation) (returned : result.outcome = .returned values)
    (observed : observeResult a result = some observation) :
    ∃ ntok nref consumed : BitVec 64,
      values = [.bits .w64 ntok,.bits .w64 nref,.bits .w64 consumed] ∧
      observation.ntok = ntok.toNat ∧ observation.nref = nref.toNat ∧
      observation.consumed = consumed.toNat := by
  simp only [observeResult,returned] at observed
  split at observed
  next ntok nref consumed shape =>
    exact ⟨ntok,nref,consumed,Outcome.returned.inj shape,checked_counts _ _ _ _ _ _ _ observed⟩
  next impossible => contradiction

/-- No input bound or language-level contract is needed: the observer itself
accepts only three w64 values, and BitVec.toNat is injective. -/
theorem observed_return_values (a : EntryInput) (result : Result) (values : List Value)
    (observation : Observation) (returned : result.outcome = .returned values)
    (observed : observeResult a result = some observation) :
    values = [.bits .w64 (BitVec.ofNat 64 observation.ntok),
      .bits .w64 (BitVec.ofNat 64 observation.nref),
      .bits .w64 (BitVec.ofNat 64 observation.consumed)] := by
  obtain ⟨ntok,nref,consumed,rfl,ht,hr,hc⟩ :=
    observed_return_shape a result values observation returned observed
  rw [ht,hr,hc]
  simp

theorem observed_returns_equal (af av : EntryInput) (f v : Result)
    (fv vv : List Value) (fo vo : Observation)
    (returnedF : f.outcome = .returned fv) (returnedV : v.outcome = .returned vv)
    (observedF : observeResult af f = some fo) (observedV : observeResult av v = some vo)
    (equal : fo = vo) : fv = vv := by
  rw [observed_return_values af f fv fo returnedF observedF,
    observed_return_values av v vv vo returnedV observedV,equal]

#print axioms observed_return_values
#print axioms observed_returns_equal
end S4Shape.V2.RootValues
