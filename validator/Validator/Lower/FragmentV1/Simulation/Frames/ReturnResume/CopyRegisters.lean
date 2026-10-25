import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.RegisterData

/-!
[inferred] Result-copy scratch is x0/x16/x17. Every other register except a
direct allocated destination is preserved by the actual compact recipe.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — separate scratch writes from caller allocation updates.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
open Showcase.FragmentV1 Recipe
set_option backward.isDefEq.respectTransparency false

theorem copyResult_other (s : Arm64.State) (result : Nat) (layout : FunctionFrame) (home : Home)
    (q : Fin 31) (scalar : home.ty ≠ .lane128) (nonzero : q ≠ 0) (nonpointer : q ≠ 16) (nonscratch : q ≠ 17)
    (nondestination : home.indirect = false → home.register ≠ some q) :
    (Lower.execList (copyResult result layout home) s).x q = s.x q := by
  unfold copyResult
  rw [Lower.execList_append]
  let loaded := Lower.execList (compactMemoryAt true .x 0 6 result) s
  have loadOther : loaded.x q = s.x q := compactMemoryAt_load_other _ _ _ _ _ _ (by decide) nonzero nonscratch
  change (Lower.execList (compactWriteHome layout home 0) loaded).x q = _
  unfold compactWriteHome
  cases indirect : home.indirect with
  | true =>
    simp only [ite_true, Lower.execList_append]
    rw [compactMemoryAt_store_other _ _ _ _ _ _ (scalarSize_ne_q _ scalar) nonscratch,
      compactMemoryAt_load_other _ _ _ _ _ _ (by decide) nonpointer nonscratch]
    exact loadOther
  | false =>
    simp only [Bool.false_eq_true, ite_false]
    cases register : home.register with
    | none =>
      rw [compactMemoryAt_store_other _ _ _ _ _ _ (scalarSize_ne_q _ scalar) nonscratch]
      exact loadOther
    | some r =>
      have different : q ≠ r := by
        intro equal
        exact nondestination indirect (by simpa only [equal] using register)
      simpa only [Lower.execList, List.foldl_cons, List.foldl_nil, move_correct, write_reg_other _ _ _ _ different] using loadOther

theorem copyResult_register_initialized (result : Nat) (layout : FunctionFrame) (home : Home)
    (s : FragmentV1Machine.State) (r : Fin 31) (direct : home.indirect = false)
    (register : home.register = some r) :
    (Word.execute (copyResult result layout home) s).initialized = s.initialized := by
  apply execute_no_stores
  intro instruction member state
  simp only [copyResult, compactWriteHome, direct, Bool.false_eq_true, ite_false, register,
    List.mem_append, List.mem_singleton] at member
  rcases member with loaded | moved
  · exact compactLoad_no_stores 0 6 result instruction loaded state
  · subst instruction
    rfl

#print axioms copyResult_other
end Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
