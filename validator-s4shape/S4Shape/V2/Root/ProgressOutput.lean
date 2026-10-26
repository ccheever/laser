import S4Shape.V2.Root.Progress

/-!
[inferred] Output readiness transfers from the actual frozen returned bundle
and the initialized public bytes. No lexer resource contract is re-proved.
-- @ref LLP 0002.003#118-s4-the-route — reuse the frozen checked observation at the replay endpoint.
-/
namespace S4Shape.V2.RootProgress
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

/-- Progress needs initialized output bytes; byte values remain the memory row. -/
def PublicInitialized (a : EntryInput) (c d : Config) : Prop :=
  ∀ addr, Public a addr → c.state.initialized addr = d.state.initialized addr

theorem public_initialized_of_equal (equal : PublicEqual (Public a) c d) :
    PublicInitialized a c d := fun addr member => (equal addr member).2

theorem output_ready_of_observed (a : EntryInput) (r : Result) (o : Observation)
    (observed : observeResult a r = some o) : OutputReady a r := by
  unfold observeResult at observed
  split at observed
  · rename_i ntok nref consumed returned
    have checks : ntok.toNat ≤ a.tokenCapacity ∧ nref.toNat ≤ 20 ∧
        consumed.toNat ≤ a.n ∧
        observedInitialized a r.config.state.initialized ntok.toNat nref.toNat = true := by
      unfold observeChecked at observed
      split at observed
      · simpa only [Bool.and_eq_true, decide_eq_true_eq, and_assoc] using
          (show (decide (ntok.toNat ≤ a.tokenCapacity) && decide (nref.toNat ≤ 20) &&
            decide (consumed.toNat ≤ a.n) &&
            observedInitialized a r.config.state.initialized ntok.toNat nref.toNat) = true from ‹_›)
      · contradiction
    refine ⟨ntok.toNat,nref.toNat,consumed.toNat,?_,checks⟩
    have reify : ∀ x : BitVec 64, u64 x.toNat = .bits .w64 x := by
      intro x
      change Value.bits .w64 (BitVec.ofNat 64 x.toNat) = Value.bits .w64 x
      congr 1
      exact BitVec.eq_of_toNat_eq (by simp)
    have values : [u64 ntok.toNat,u64 nref.toNat,u64 consumed.toNat] =
        [.bits .w64 ntok,.bits .w64 nref,.bits .w64 consumed] :=
      congr (congrArg List.cons (reify ntok))
        (congr (congrArg List.cons (reify nref)) (congr (congrArg List.cons (reify consumed)) rfl))
    exact returned.trans (congrArg Outcome.returned values.symm)
  · contradiction

private theorem offset_contains (base : Addr) (bytes i : Nat)
    (nowrap : base.toNat + bytes ≤ 2^64) (bound : i < bytes) :
    base.toNat ≤ (base + BitVec.ofNat 64 i).toNat ∧
      (base + BitVec.ofNat 64 i).toNat < base.toNat + bytes := by
  have small : i < 2^64 := by omega
  have sum : base.toNat + i < 2^64 := by omega
  rw [BitVec.toNat_add,BitVec.toNat_ofNat,Nat.mod_eq_of_lt small,Nat.mod_eq_of_lt sum]
  omega

theorem public_token_byte (a : EntryInput) (m : Mem)
    (contract : InputContract lexerS3 a m) (i : Nat) (bound : i < 16*a.tokenCapacity) :
    Public a (a.tokens + BitVec.ofNat 64 i) := by
  let region : Region := ⟨lexerS3.entry.tokens,.tokens,a.tokens,a.tokenCapacity*16,4,true⟩
  have member : region ∈ entryRegions lexerS3 a := by
    simp only [entryRegions,List.mem_append,List.mem_cons]
    exact Or.inl (Or.inr (Or.inl rfl))
  have nowrap := (contract.2.2.2.2.2.2.1 region member).1
  refine ⟨region,member,by simp [region],by change "toks" ≠ "$image"; decide,?_⟩
  exact offset_contains a.tokens (a.tokenCapacity*16) i nowrap (by omega)

theorem public_refusal_byte (a : EntryInput) (m : Mem)
    (contract : InputContract lexerS3 a m) (i : Nat) (bound : i < 12*20) :
    Public a (a.refusals + BitVec.ofNat 64 i) := by
  let region : Region := ⟨lexerS3.entry.refusals,.refusals,a.refusals,20*12,4,true⟩
  have member : region ∈ entryRegions lexerS3 a := by
    simp only [entryRegions,List.mem_append,List.mem_cons]
    exact Or.inl (Or.inr (Or.inr (Or.inl rfl)))
  have nowrap := (contract.2.2.2.2.2.2.1 region member).1
  refine ⟨region,member,by simp [region],by change "refs" ≠ "$image"; decide,?_⟩
  exact offset_contains a.refusals (20*12) i nowrap (by omega)

private theorem all_congr_mem {xs : List Nat} {p q : Nat → Bool}
    (equal : ∀ i ∈ xs, p i = q i) : xs.all p = xs.all q := by
  induction xs with
  | nil => rfl
  | cons i xs ih =>
    simp only [List.all_cons]
    rw [equal i (by simp),ih (fun j member => equal j (by simp [member]))]

theorem initialized_output_eq (af av : EntryInput) (m : Mem) (c d : Config)
    (contract : InputContract lexerS3 af m)
    (tokens : af.tokens = av.tokens) (refusals : af.refusals = av.refusals)
    (initializedEqual : PublicInitialized af c d) (ntok nref : Nat)
    (tokenBound : ntok ≤ af.tokenCapacity) (refusalBound : nref ≤ 20) :
    observedInitialized af c.state.initialized ntok nref =
      observedInitialized av d.state.initialized ntok nref := by
  unfold observedInitialized
  by_cases zero : nref = 0
  · simp only [zero,↓reduceIte,← tokens]
    apply all_congr_mem
    intro i member
    exact initializedEqual _ (public_token_byte af m contract i (by
      have := List.mem_range.mp member
      omega))
  · simp only [zero,↓reduceIte,← refusals]
    apply all_congr_mem
    intro i member
    exact initializedEqual _ (public_refusal_byte af m contract i (by
      have := List.mem_range.mp member
      omega))

theorem output_ready_of_replay (af av : EntryInput) (m : Mem) (frozen variant : Result)
    (contract : InputContract lexerS3 af m)
    {mf mv : Mem} (same : FragmentV1Machine.SameCaller lexerS3 af av mf mv)
    (returned : variant.outcome = frozen.outcome)
    (initializedEqual : PublicInitialized af frozen.config variant.config)
    (ready : OutputReady af frozen) : OutputReady av variant := by
  obtain ⟨source,tokens,refusals,scratch,length,capacity,bytes⟩ := same
  obtain ⟨ntok,nref,consumed,values,tokenBound,refusalBound,consumedBound,initialized⟩ := ready
  refine ⟨ntok,nref,consumed,returned.trans values,by omega,refusalBound,by omega,?_⟩
  rw [← initialized_output_eq af av m frozen.config variant.config contract tokens refusals
    initializedEqual ntok nref tokenBound refusalBound]
  exact initialized

#print axioms output_ready_of_observed
#print axioms output_ready_of_replay
end S4Shape.V2.RootProgress
