import SDscan.Split.Quote.Trim.Steps
import SDscan.Split.Quote.Trim.Flow

/-! [inferred] Follow the actual finite source future to the trimmer's
bounded result store. No target execution or trimming correctness is assumed.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — transport the end bound through every real trim iteration.
-/
namespace SDscan.Split.Quote.Trim
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem located_word (run : Run 2) (state : FragmentV1Machine.State) (future : Future run state)
    (i : Nat) (bound : i < 4359) (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) :
    Word.Located sourceImage [Dead.code i] state := by
  have input : state.entry.input = run.a := by rw [future.entry run state]; rfl
  have atWord : SourceAt [i] state := by simpa [SourceAt,sourceWords,input] using And.intro pc True.intro
  change Word.Located sourceImage (sourceWords [i]) state
  exact source_at_located [i] state atWord (by
    intro k member
    have same : k = i := by simpa only [List.mem_singleton] using member
    exact same ▸ bound)

theorem reaches_store (run : Run 2) (start limit : Nat) (small : start+3 < 2^64)
    (state : FragmentV1Machine.State) (future : Future run state) (i : Nat)
    (lo : 1066 ≤ i) (hi : i ≤ 1248)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) (facts : Facts start limit i state.machine) :
    ∃ head, ∃ next : Future run (Word.execute head state),
      future.code = head++next.code ∧
      (Word.execute head state).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*1248) ∧
      ((Word.execute head state).machine.x 11).toNat ≤ limit := by
  have solve : ∀ length, ∀ (state : FragmentV1Machine.State) (future : Future run state) i,
      future.code.length = length → 1066 ≤ i → i ≤ 1248 →
      state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i) → Facts start limit i state.machine →
      ∃ head, ∃ next : Future run (Word.execute head state), future.code = head++next.code ∧
        (Word.execute head state).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*1248) ∧
        ((Word.execute head state).machine.x 11).toNat ≤ limit := by
    intro length
    induction length using Nat.strongRecOn with
    | ind length ih =>
      intro state future i equal lo hi pc facts
      by_cases done : i = 1248
      · subst i
        exact ⟨[],future,rfl,pc,facts.2.1⟩
      · have inside : i < 1248 := by omega
        have ib : i < 4359 := by omega
        have checked := region_flow i lo inside
        have located := located_word run state future i ib pc
        obtain ⟨next,split⟩ := future.consume run state [Dead.code i] located
        have shorter : next.code.length < length := by rw [←equal,split]; simp
        let j := nextIndex i state.machine
        have control := index_flow i state.machine run.a.imageBase pc checked.1 (origin_point i ib).1
        have bounds := checked.2 j control.1
        have nextFacts := step i lo inside start limit small state.machine facts
        obtain ⟨head,after,decomposition,atStore,bounded⟩ := ih next.code.length shorter
          (Word.exec (Dead.code i) state) next j rfl bounds.1 bounds.2 control.2 nextFacts
        refine ⟨Dead.code i::head,after,?_,atStore,bounded⟩
        rw [split,decomposition]
        rfl
  exact solve future.code.length state future i rfl lo hi pc facts

theorem body_bounded (run : Run 2) (state : FragmentV1Machine.State) (future : Future run state)
    (start limit : Nat) (small : start+3 < 2^64)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*1066))
    (beginning : (state.machine.x 9).toNat = start) (ending : (state.machine.x 11).toNat ≤ limit) :
    ∃ head, ∃ next : Future run (Word.execute head state), future.code = head++next.code ∧
      (Word.execute head state).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*1248) ∧
      ((Word.execute head state).machine.x 11).toNat ≤ limit := by
  apply reaches_store run start limit small state future 1066 (by decide) (by decide) pc
  simpa [Facts,lower,alias3] using And.intro beginning ending

#print axioms body_bounded
end SDscan.Split.Quote.Trim
