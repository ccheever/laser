import SDscan.Split.Quote.ScratchFrame

/-! [inferred] Compose the exhaustion frame across arbitrary checked quote
prefixes, followed by the exact refusal and caller recovery instructions.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — one pair of actual final states, including all recovered registers.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem scalar_ordinary_scratch : (one++ordinaryTail).all scratchCheck = true := by decide +kernel
theorem scalar_guard_scratch : (scalarPath [3669,3670]).all scratchCheck = true := by decide +kernel
theorem vector_region_scratch : (vectorPath (List.range 31 |>.map (4392+·))).all scratchCheck = true := by decide +kernel

theorem ordinaryRun_scratch (k : Nat) : (ordinaryRun k).all scratchCheck = true := by
  induction k with
  | zero => rfl
  | succ k ih =>
    rw [ordinaryRun,List.all_append,ih,scalar_ordinary_scratch]
    rfl

theorem vectorPath_scratch (indices : List Nat)
    (bounds : ∀ i ∈ indices, 4392 ≤ i ∧ i < 4423) :
    (vectorPath indices).all scratchCheck = true := by
  apply List.all_eq_true.mpr
  intro instruction member
  change instruction ∈ indices.map vector at member
  obtain ⟨i,indexMember,rfl⟩ := List.mem_map.mp member
  have bound := bounds i indexMember
  have here : i ∈ (List.range 31).map (4392+·) := by
    apply List.mem_map.mpr
    exact ⟨i-4392,List.mem_range.mpr (by omega),by omega⟩
  exact List.all_eq_true.mp vector_region_scratch (vector i)
    (show vector i ∈ vectorPath ((List.range 31).map (4392+·)) from List.mem_map.mpr ⟨i,here,rfl⟩)

theorem exhausted_paths_agree (s t : Arm64.State) (related : ExhaustAgree s t)
    (sourceCode targetCode : List Arm64.Instr)
    (sourceFrame : sourceCode.all scratchCheck = true)
    (targetFrame : targetCode.all scratchCheck = true)
    (openQuote : s.x 21 = 0#64) :
    HitAgree (execList (sourceCode++refusal++recovery) s)
      (execList (targetCode++refusal++recovery) t) := by
  have source := scratch_execute sourceCode sourceFrame s
  have target := scratch_execute targetCode targetFrame t
  have paired := source.symm.trans (related.trans target)
  have stillOpen : (execList sourceCode s).x 21 = 0#64 :=
    (source.gp 21 (by decide)).symm.trans openQuote
  have result := exhaustion_recovery _ _ paired stillOpen
  simpa only [List.append_assoc,execList_append] using result

#print axioms exhausted_paths_agree
end SDscan.Split.Quote
