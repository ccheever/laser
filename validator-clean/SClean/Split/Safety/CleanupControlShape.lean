import SClean.Split.Safety.CleanupNoncallRow

/-!
[inferred] Decode the frozen control-map checks into actual optional target
instructions. Comparison deletion and unconditional folding remain distinct
cases whose predicates still need semantic proofs.
-- @ref LLP 0002.003#34-producers — expose checked relocation shapes without assuming a target path.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Position.target Position.point Position.kept

theorem cleanup_mapped_control (index : Nat) (bound : index < 8985) (instruction : Arm64.Instr)
    (actual : Position.source index = instruction)
    (kind : (match instruction with
      | .branch .. | .branchCond .. | .testBranch .. | .branchReg .. | .adr .. => True | _ => False)) :
    Position.kept index = true ∧ targetOption index = some (Position.relocate index instruction) := by
  have mapping := cleanup_control_mapping index bound instruction actual
  have parts : Position.kept index = true ∧ decide (Position.target (Position.point index) = Position.relocate index instruction) = true := by
    cases instruction <;> first | contradiction | exact (by simpa only [controlMapping,Bool.and_eq_true] using mapping)
  refine ⟨parts.1,?_⟩
  unfold targetOption
  rw [parts.1,if_pos rfl,of_decide_eq_true parts.2]

theorem cleanup_mapped_comparison (index : Nat) (bound : index < 8985) (width : Arm64.Width)
    (nonzero : Bool) (register : Arm64.Reg) (offset : Addr)
    (actual : Position.source index = .compareBranch width nonzero register offset) :
    (Position.kept index = false ∧ targetOption index = none) ∨
      (Position.kept index = true ∧ targetOption index = some (.compareBranch width nonzero register (Position.displacement index offset))) ∨
      (Position.kept index = true ∧ targetOption index = some (.branch false (Position.displacement index offset))) := by
  have mapping := cleanup_control_mapping index bound _ actual
  cases kept : Position.kept index with
  | false => exact Or.inl ⟨rfl,by simp only [targetOption,kept,Bool.false_eq_true,↓reduceIte]⟩
  | true =>
    change ((!Position.kept index || decide (Position.target (Position.point index) =
      .compareBranch width nonzero register (Position.displacement index offset))) ||
      decide (Position.target (Position.point index) = .branch false (Position.displacement index offset))) = true at mapping
    rw [kept] at mapping
    change (decide (Position.target (Position.point index) = .compareBranch width nonzero register (Position.displacement index offset)) ||
      decide (Position.target (Position.point index) = .branch false (Position.displacement index offset))) = true at mapping
    have choices := mapping
    simp only [Bool.or_eq_true] at choices
    rcases choices with left | right
    · exact Or.inr (Or.inl ⟨rfl,by simp only [targetOption,kept,↓reduceIte,of_decide_eq_true left]⟩)
    · exact Or.inr (Or.inr ⟨rfl,by simp only [targetOption,kept,↓reduceIte,of_decide_eq_true right]⟩)

theorem cleanup_target_noncall (index : Nat) (bound : index < 8985) (instruction : Arm64.Instr)
    (actual : Position.source index = instruction) (kind : ControlRows.NonCall instruction) :
    ∀ candidate ∈ (targetOption index).toList, ControlRows.NonCall candidate := by
  cases kind with
  | compare width nonzero register offset =>
    rcases cleanup_mapped_comparison index bound width nonzero register offset actual with deleted | retained | folded
    · rw [deleted.2]; intro candidate member; contradiction
    · rw [retained.2]; intro candidate member; have same := List.mem_singleton.mp member; subst candidate; exact .compare _ _ _ _
    · rw [folded.2]; intro candidate member; have same := List.mem_singleton.mp member; subst candidate; exact .branch _
  | branch offset | condition condition offset | test nonzero register bit offset | returned =>
    have mapping := cleanup_mapped_control index bound _ actual trivial
    rw [mapping.2]
    intro candidate member
    have same := List.mem_singleton.mp member
    subst candidate
    first | exact .branch _ | exact .condition _ _ | exact .test _ _ _ _ | exact .returned

end SClean.Split.Safety
