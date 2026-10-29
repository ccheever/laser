import SShape.Split.Safety.MemoryOperands

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — interpret actual loaded values only after their byte agreement is proved.
namespace SShape.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.data Certificate.proposal STune.bundle bundle

theorem memory_payload_live (i : Nat) (bound : i < 4419) (size : Size) (rt rn : Reg) (mode : Address)
    (actual : Certificate.source i = .memory false size rt rn mode) (ordinary : rt.toNat ≠ 30) :
    ∀ q ∈ SPromote.Static.register rt, q ∈ Local.live i := by
  intro q member
  have physical := (memory_form i bound false size rt rn mode actual).2.1
  have same : q = rt.toNat := by simpa only [SPromote.Static.register,physical,↓reduceIte,List.mem_singleton] using member
  apply Local.uses_live i q bound
  rw [actual]
  simp only [Local.uses,Bool.false_eq_true,↓reduceIte,List.mem_filter,bne_iff_ne,List.mem_append]
  exact ⟨Or.inr member,same ▸ ordinary⟩

theorem memory_values (run : Run) (i j : Nat) (source target : FragmentV1Machine.State)
    (bound : i < 4419) (next : j ∈ Local.next i) (related : Related run i source target)
    (load : Bool) (size : Size) (rt rn : Fin 31) (mode : Address)
    (actual : Certificate.source i = .memory load size (Recipe.reg rt) (Recipe.reg rn) mode)
    (reads : load = true → rt.val ≠ 30 →
      (source.machine.mem.readLE (Arm64.address source.machine (Recipe.reg rn) mode).1 size.bytes).setWidth 64 =
      (target.machine.mem.readLE (Arm64.address target.machine (Recipe.reg rn) mode).1 size.bytes).setWidth 64) :
    EqualLive (Local.live j)
      (Arm64.exec (.memory load size (Recipe.reg rt) (Recipe.reg rn) mode) source.machine)
      (Arm64.exec (.memory load size (Recipe.reg rt) (Recipe.reg rn) mode) target.machine) := by
  have form := memory_form i bound load size (Recipe.reg rt) (Recipe.reg rn) mode actual
  have scalar := form.1
  have plain := form.2.2.2.1
  have destination : (Recipe.reg rt).toNat = rt.val := Recipe.reg_toNat rt
  have carry : ∀ q ∈ Local.live j, q ≠ rt.val → q ∈ Local.live i := by
    intro q member other
    exact memory_carry i j q bound next load size (Recipe.reg rt) (Recipe.reg rn) mode actual member (by simpa only [destination] using fun _ : load = true => other)
  constructor
  · intro q member
    cases load with
    | false =>
      have first := STune.Split.Control.memory_store_view source.machine size rt rn mode plain scalar q.val (Or.inl q.isLt)
      have second := STune.Split.Control.memory_store_view target.machine size rt rn mode plain scalar q.val (Or.inl q.isLt)
      simp only [SClean.Expressions.view,q.isLt,↓reduceDIte] at first second
      rw [first,second]
      exact related.values.1 q (memory_carry i j q.val bound next false size (Recipe.reg rt) (Recipe.reg rn) mode actual member (by intro impossible; cases impossible))
    | true =>
      have first := STune.Split.Control.memory_load_view source.machine size rt rn mode plain scalar q.val (Or.inl q.isLt)
      have second := STune.Split.Control.memory_load_view target.machine size rt rn mode plain scalar q.val (Or.inl q.isLt)
      simp only [SClean.Expressions.view,q.isLt,↓reduceDIte] at first second
      rw [first,second]
      by_cases hit : q.val = rt.val
      · rw [if_pos hit,if_pos hit]
        have ordinary := (Local.live_valid j q.val (Local.edge i j bound next).1 member).2
        exact reads rfl (hit ▸ ordinary)
      · rw [if_neg hit,if_neg hit]
        exact related.values.1 q (carry q.val member hit)
  · intro member
    have different : (32 : Nat) ≠ rt.val := by have := rt.isLt; omega
    have frame : ∀ state : Arm64.State,
        (Arm64.exec (.memory load size (Recipe.reg rt) (Recipe.reg rn) mode) state).flags = state.flags := by
      intro state
      apply SPromote.WordView.flagsWord_injective
      cases load with
      | false =>
        have value := STune.Split.Control.memory_store_view state size rt rn mode plain scalar 32 (Or.inr (Or.inl rfl))
        simpa only [SClean.Expressions.view,show ¬(32 : Nat) < 31 by decide,↓reduceDIte,↓reduceIte] using value
      | true =>
        have value := STune.Split.Control.memory_load_view state size rt rn mode plain scalar 32 (Or.inr (Or.inl rfl))
        simpa only [SClean.Expressions.view,show ¬(32 : Nat) < 31 by decide,↓reduceDIte,↓reduceIte,different] using value
    rw [frame,frame]
    exact related.values.2 (carry 32 member different)

end SShape.Split.Safety
