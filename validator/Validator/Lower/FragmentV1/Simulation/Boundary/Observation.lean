import Validator.Lower.FragmentV1.Simulation.Boundary.Source

/-!
[inferred] Observation transport uses the public output regions in StateRel.
Private frame writes may differ, while every byte selected by observeChecked
belongs to a public token or refusal region.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — transport the initialized selected output prefix.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1
set_option Elab.async false

theorem observable_step (p : Program) (a : EntryInput) (c final : Config)
    (outcome : Outcome) (observation : Observation)
    (hstep : Showcase.FragmentV1.step p c = .halt outcome final)
    (ho : observeResult a ⟨outcome, final⟩ = some observation) :
    ∃ es rest, ∃ ntok nref consumed : BitVec 64,
      c.todo = .stmt (.ret es) :: rest ∧ c.callers = [] ∧
      final = { c with todo := rest } ∧
      evalList c.frame c.state es =
        .ok [.bits .w64 ntok, .bits .w64 nref, .bits .w64 consumed] ∧
      observeChecked a c.state.mem c.state.initialized
        ntok.toNat nref.toNat consumed.toNat = some observation := by
  unfold observeResult at ho
  split at ho
  next ntok nref consumed hout =>
    change outcome = _ at hout
    subst outcome
    obtain ⟨es, rest, ht, hv, hc, rfl⟩ := step_returned p c final _ hstep
    exact ⟨es, rest, ntok, nref, consumed, ht, hc, rfl, hv, ho⟩
  next => contradiction

theorem public_output_bytes (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) (h : StateRel p image a ir s) :
    (∀ i, i < 16*a.tokenCapacity →
      s.machine.mem (a.tokens+BitVec.ofNat 64 i) = ir.state.mem (a.tokens+BitVec.ofNat 64 i) ∧
      s.initialized (a.tokens+BitVec.ofNat 64 i) = ir.state.initialized (a.tokens+BitVec.ofNat 64 i)) ∧
    (∀ i, i < 12*20 →
      s.machine.mem (a.refusals+BitVec.ofNat 64 i) = ir.state.mem (a.refusals+BitVec.ofNat 64 i) ∧
      s.initialized (a.refusals+BitVec.ofNat 64 i) = ir.state.initialized (a.refusals+BitVec.ofNat 64 i)) := by
  have region (r : Showcase.FragmentV1.Region) (hr : r ∈ entryRegions p a) (hn : r.role ≠ .frames)
      (i : Nat) (hi : i < r.bytes) :
      s.machine.mem (r.base+BitVec.ofNat 64 i) = ir.state.mem (r.base+BitVec.ofNat 64 i) ∧
      s.initialized (r.base+BitVec.ofNat 64 i) = ir.state.initialized (r.base+BitVec.ofNat 64 i) := by
    have hw := (h.entryContract.2.2.2.2.2.2.1 r hr).1
    have he := Lower.add_toNat r.base i (by unfold Showcase.FragmentV1.Region.NoWrap at hw; omega)
    have inside : r.Contains (r.base+BitVec.ofNat 64 i) := by
      unfold Showcase.FragmentV1.Region.Contains
      rw [he]
      omega
    exact ⟨h.publicMemory r hr hn _ inside, h.publicInitialized r hr hn _ inside⟩
  constructor
  · intro i hi
    exact region ⟨p.entry.tokens,.tokens,a.tokens,a.tokenCapacity*16,4,true⟩
      (by simp [entryRegions]) (by change BufferRole.tokens ≠ .frames; decide) i (by change i < a.tokenCapacity*16; omega)
  · intro i hi
    exact region ⟨p.entry.refusals,.refusals,a.refusals,20*12,4,true⟩
      (by simp [entryRegions]) (by change BufferRole.refusals ≠ .frames; decide) i (by change i < 20*12; omega)

theorem readLE_prefix_congr (m n : Mem) (base : Addr) (bytes offset width : Nat)
    (hb : offset+width ≤ bytes)
    (he : ∀ i, i < bytes → m (base+BitVec.ofNat 64 i) = n (base+BitVec.ofNat 64 i)) :
    m.readLE (base+BitVec.ofNat 64 offset) width =
      n.readLE (base+BitVec.ofNat 64 offset) width := by
  apply Lower.readLE_congr
  intro i hi
  simpa only [BitVec.add_assoc, ← BitVec.ofNat_add] using he (offset+i) (by omega)

theorem observeChecked_stateRel (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) (h : StateRel p image a ir s)
    (ntok nref consumed : Nat) (o : Observation)
    (ho : observeChecked a ir.state.mem ir.state.initialized ntok nref consumed = some o) :
    observeChecked a s.machine.mem s.initialized ntok nref consumed = some o := by
  obtain ⟨htok, href⟩ := public_output_bytes p image a ir s h
  unfold observeChecked at ho ⊢
  split at ho
  next bound =>
    have hb : ntok ≤ a.tokenCapacity ∧ nref ≤ 20 ∧ consumed ≤ a.n ∧
        observedInitialized a ir.state.initialized ntok nref = true := by
      simpa only [Bool.and_eq_true, decide_eq_true_eq, and_assoc] using bound
    have hi : observedInitialized a s.initialized ntok nref = true := by
      have hs := hb.2.2.2
      by_cases hz : nref = 0
      · simp only [observedInitialized, hz, ite_true] at hs ⊢
        rw [List.all_eq_true] at hs ⊢
        intro i hm
        rw [(htok i (by have := List.mem_range.mp hm; omega)).2]
        exact hs i hm
      · simp only [observedInitialized, hz, ite_false] at hs ⊢
        rw [List.all_eq_true] at hs ⊢
        intro i hm
        rw [(href i (by have := List.mem_range.mp hm; omega)).2]
        exact hs i hm
    have hm : Showcase.FragmentV1.observe a s.machine.mem ntok nref consumed = Showcase.FragmentV1.observe a ir.state.mem ntok nref consumed := by
      apply observation_congr
      · intro _ i hidx
        have read (k : Nat) (hk : k+4 ≤ 16) :
            s.machine.mem.readLE (a.tokens+BitVec.ofNat 64 (16*i)+BitVec.ofNat 64 k) 4 =
              ir.state.mem.readLE (a.tokens+BitVec.ofNat 64 (16*i)+BitVec.ofNat 64 k) 4 := by
          rw [BitVec.add_assoc, ← BitVec.ofNat_add]
          exact readLE_prefix_congr _ _ _ (16*a.tokenCapacity) (16*i+k) 4
            (by omega) (fun j hj => (htok j hj).1)
        simp only [readToken, Token.mk.injEq]
        exact ⟨by simpa using read 0 (by omega), read 4 (by omega),
          read 8 (by omega), read 12 (by omega)⟩
      · intro _ i hidx
        have read (k : Nat) (hk : k+4 ≤ 12) :
            s.machine.mem.readLE (a.refusals+BitVec.ofNat 64 (12*i)+BitVec.ofNat 64 k) 4 =
              ir.state.mem.readLE (a.refusals+BitVec.ofNat 64 (12*i)+BitVec.ofNat 64 k) 4 := by
          rw [BitVec.add_assoc, ← BitVec.ofNat_add]
          exact readLE_prefix_congr _ _ _ (12*20) (12*i+k) 4
            (by omega) (fun j hj => (href j hj).1)
        simp only [readRefusal, Refusal.mk.injEq]
        exact ⟨by simpa using read 0 (by omega), read 4 (by omega), read 8 (by omega)⟩
    have bm : (decide (ntok ≤ a.tokenCapacity) && decide (nref ≤ 20) &&
        decide (consumed ≤ a.n) && observedInitialized a s.initialized ntok nref) = true := by
      simpa only [Bool.and_eq_true, decide_eq_true_eq, and_assoc] using
        And.intro hb.1 (And.intro hb.2.1 (And.intro hb.2.2.1 hi))
    simpa only [bm, ite_true, hm] using ho
  next => contradiction

#print axioms observable_step
#print axioms public_output_bytes
#print axioms observeChecked_stateRel
end Validator.Lower.FragmentV1.Simulation.Boundary
