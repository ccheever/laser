import SClean.PositionChecks

/-!
[inferred] The checked shrinking map covers every target instruction exactly
once among retained source sites; deleted source positions may coincide.
-- @ref LLP 0002.003#34-producers — derive whole-map laws from all bounded site checks.
-/
namespace SClean.PositionSound
open Validator Showcase.FragmentV1 Lower.FragmentV1
open Position
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] SPromote.Target.bundle Position.proposal

theorem source_blocks : SPromote.Target.bundle.code.size = 141 := by decide +kernel

theorem source_widths : (Array.range 141).all (fun b =>
    decide ((SPromote.Target.bundle.code[b]?.getD #[]).size = min 64 (8985-64*b))) = true := by decide +kernel

theorem row_checked (index : Nat) (bound : index < 8985) : rowCheck index = true := by
  run_tac Lean.logInfo "row checked: start"
  let block := index/64
  have blockBound : block < 141 := by dsimp [block]; omega
  run_tac Lean.logInfo "row checked: bounds"
  have shape := Array.all_eq_true.mp source_widths block (by simpa using blockBound)
  simp only [Array.getElem_range,decide_eq_true_eq] at shape
  have sourceBound : block < SPromote.Target.bundle.code.size := by rw [source_blocks]; exact blockBound
  run_tac Lean.logInfo "row checked: width lookup"
  have code := Array.getElem?_eq_getElem (xs := SPromote.Target.bundle.code) (i := block) sourceBound
  run_tac Lean.logInfo "row checked: size"
  have size : index%64 < (SPromote.Target.bundle.code[block]).size := by
    have width : (SPromote.Target.bundle.code[block]).size = min 64 (8985-64*block) := by
      simpa only [code,Option.getD_some] using shape
    rw [width]
    dsimp only [block]
    omega
  run_tac Lean.logInfo "row checked: block"
  have checked := Array.all_eq_true.mp PositionChecks.all_blocks block (by simpa using blockBound)
  rw [Array.getElem_range] at checked
  change (match SPromote.Target.bundle.code[block]? with
    | none => false
    | some instructions => (Array.range instructions.size).all (fun offset => rowCheck (64*block+offset))) = true at checked
  rw [code] at checked
  run_tac Lean.logInfo "row checked: row"
  have row := Array.all_eq_true.mp checked (index%64) (by simpa using size)
  rw [Array.getElem_range] at row
  have numeric : 64*block+index%64 = index := by dsimp [block]; omega
  run_tac Lean.logInfo "row checked: finish"
  change rowCheck (64*block+index%64) = true at row
  rw [numeric] at row
  exact row

theorem step (index : Nat) (bound : index < 8985) :
    point (index+1) = point index + if kept index then 1 else 0 := by
  have row := row_checked index bound
  simp only [rowCheck,Bool.and_eq_true,decide_eq_true_eq] at row
  exact row.1.1.2

theorem monotone (i j : Nat) (ordered : i ≤ j) (bound : j ≤ 8985) : point i ≤ point j := by
  induction ordered with
  | refl => exact Nat.le_refl _
  | @step j ordered ih =>
    have next := step j (by omega)
    have previous := ih (by omega)
    change point i ≤ point (j+1)
    split at next <;> omega

theorem retained_distinct (i j : Nat) (less : i < j) (bound : j ≤ 8985) (positive : kept i = true) :
    point i < point j := by
  have next := step i (by omega)
  rw [positive] at next
  have later := monotone (i+1) j less bound
  simp only [↓reduceIte] at next
  omega

theorem prefix_covered (stop : Nat) (bound : stop ≤ 8985) (target : Nat) (inside : target < point stop) :
    ∃ source, source < stop ∧ kept source = true ∧ point source = target := by
  induction stop with
  | zero => rw [PositionFacts.root] at inside; omega
  | succ stop ih =>
    change target < point (stop+1) at inside
    have growth := step stop (by omega)
    by_cases old : target < point stop
    · obtain ⟨source,before,retained,mapped⟩ := ih (by omega) old
      exact ⟨source,by omega,retained,mapped⟩
    · have retained : kept stop = true := by
        cases selected : kept stop with
        | true => rfl
        | false => simp only [selected,Bool.false_eq_true,↓reduceIte,Nat.add_zero] at growth; omega
      rw [retained] at growth
      simp only [↓reduceIte] at growth
      exact ⟨stop,by omega,retained,by omega⟩

theorem target_covered (target : Nat) (inside : target < 6027) :
    ∃ source, source < 8985 ∧ kept source = true ∧ point source = target := by
  apply prefix_covered 8985 (Nat.le_refl _) target
  rw [PositionFacts.finish]
  exact inside

#print axioms row_checked
#print axioms retained_distinct
#print axioms target_covered
end SClean.PositionSound
