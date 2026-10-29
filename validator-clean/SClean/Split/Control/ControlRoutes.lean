import SClean.Split.Control.Relative
import SClean.Split.Control.Erased
import SClean.Split.Control.Returns

/-!
[inferred] Dispatch every non-call control form, including both comparison
rewrites, using actual branch selection and checked saved-link origins.
-- @ref LLP 0002.003#34-producers — combine syntax, live operands and graph successors for real control rows.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Demand.proposal Position.source Position.target Position.point Position.kept

theorem physical_register (register : Arm64.Reg) (bound : register.toNat < 30) :
    ∃ physical : Fin 31, Recipe.reg physical = register ∧ physical.val ≠ 30 := by
  refine ⟨⟨register.toNat,by omega⟩,?_,?_⟩
  · apply BitVec.eq_of_toNat_eq
    rw [Recipe.reg_toNat]
  · change register.toNat ≠ 30
    omega

theorem control_routes (run : Run) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (context index : Nat) (bound : index < 8985)
    (row : Demand.Row) (targetRow : TargetDemand.Row) (nextDemand : List Nat)
    (rowContext : row.context = context) (rowIndex : row.index = index)
    (pc : PCs run index sources target) (origins : Origins run context index sources target)
    (linkCheck : Links.rowCheck (Links.atRow context index) row = true)
    (instruction : Arm64.Instr) (source : Position.source index = instruction)
    (control : ControlRows.NonCall instruction) (valid : DemandSound.Valid row instruction)
    (targetDemand : TargetDemand.rowCheck row nextDemand targetRow (selected index) = true)
    (values : Symbolic.Pair) (meaning : Meaning run row.live targetRow.live values sources target)
    (accepted : Symbolic.branchCheck index instruction (selected index) values = true) :
    ((Routed run row (fun placement => Word.exec instruction (sources placement)) (optional (selected index) target) ∨
      Finished run (fun placement => Word.exec instruction (sources placement)) (optional (selected index) target)) ∧
      ∀ candidate ∈ (selected index).toList, ControlRows.NonCall candidate) := by
  cases control with
  | branch offset =>
    have selectedEq := (selected_branch index bound false offset source).2
    refine ⟨Or.inl (branch_route run sources target row index bound pc rowIndex offset source valid),?_⟩
    rw [selectedEq]
    intro candidate member
    cases List.mem_singleton.mp member
    exact .branch _
  | condition condition offset =>
    have selectedEq := (selected_condition index bound condition offset source).2
    have demand : TargetDemand.rowCheck row nextDemand targetRow
        (some (.branchCond condition (Position.displacement index offset))) = true := by
      simpa only [selectedEq] using targetDemand
    rw [selectedEq] at accepted
    change Symbolic.same (values.source 32) (values.target 32) = true at accepted
    have flags := flags_equal run sources target row targetRow nextDemand values meaning condition offset _ valid.checked demand accepted
    refine ⟨Or.inl (condition_route run sources target row index bound pc rowIndex condition offset source valid flags),?_⟩
    rw [selectedEq]
    intro candidate member
    cases List.mem_singleton.mp member
    exact .condition _ _
  | compare width nonzero register offset =>
    have shape := compare_shape index bound width nonzero register offset source
    obtain ⟨physical,rfl,ordinary⟩ := physical_register register shape.2.2
    rcases selected_compare index bound width nonzero (Recipe.reg physical) offset source with removed | retained | simplified
    · have branchCheck : Symbolic.branchCheck index (.compareBranch width nonzero (Recipe.reg physical) offset) none values = true := by
        simpa only [removed] using accepted
      refine ⟨Or.inl (erased_compare_route run sources target row targetRow values meaning index bound pc rowIndex
        width nonzero physical offset ordinary source valid removed branchCheck),?_⟩
      rw [removed]
      intro candidate member
      cases member
    · have demand : TargetDemand.rowCheck row nextDemand targetRow
          (some (.compareBranch width nonzero (Recipe.reg physical) (Position.displacement index offset))) = true := by
        simpa only [retained] using targetDemand
      have same : Symbolic.same (values.source physical.val) (values.target physical.val) = true := by
        rw [retained] at accepted
        simpa only [Symbolic.branchCheck,Recipe.reg_toNat] using accepted
      have registers := compare_equal run sources target row targetRow nextDemand values meaning
        width nonzero physical offset _ ordinary valid.checked demand same
      have reads : ∀ placement, (sources placement).machine.read width (Recipe.reg physical) = target.machine.read width (Recipe.reg physical) := by
        intro placement
        simp only [Arm64.State.read,Recipe.read_reg,registers placement]
      refine ⟨Or.inl (compare_route run sources target row index bound pc rowIndex width nonzero (Recipe.reg physical)
        offset source valid retained reads),?_⟩
      rw [retained]
      intro candidate member
      cases List.mem_singleton.mp member
      exact .compare _ _ _ _
    · have branchCheck : Symbolic.branchCheck index (.compareBranch width nonzero (Recipe.reg physical) offset)
          (some (.branch false (Position.displacement index offset))) values = true := by
        simpa only [simplified] using accepted
      refine ⟨Or.inl (simplified_compare_route run sources target row targetRow values meaning index bound pc rowIndex
        width nonzero physical offset ordinary source valid simplified branchCheck),?_⟩
      rw [simplified]
      intro candidate member
      cases List.mem_singleton.mp member
      exact .branch _
  | test nonzero register bit offset =>
    have shape := test_shape index bound nonzero register bit offset source
    obtain ⟨physical,rfl,ordinary⟩ := physical_register register shape.2.2
    have selectedEq := (selected_test index bound nonzero (Recipe.reg physical) bit offset source).2
    have demand : TargetDemand.rowCheck row nextDemand targetRow
        (some (.testBranch nonzero (Recipe.reg physical) bit (Position.displacement index offset))) = true := by
      simpa only [selectedEq] using targetDemand
    have same : Symbolic.same (values.source physical.val) (values.target physical.val) = true := by
      rw [selectedEq] at accepted
      simpa only [Symbolic.branchCheck,Recipe.reg_toNat] using accepted
    have registers := test_equal run sources target row targetRow nextDemand values meaning
      nonzero physical bit offset _ ordinary valid.checked demand same
    have reads : ∀ placement, (sources placement).machine.readX (Recipe.reg physical) = target.machine.readX (Recipe.reg physical) := by
      intro placement
      simp only [Recipe.read_reg,registers placement]
    refine ⟨Or.inl (test_route run sources target row index bound pc rowIndex nonzero (Recipe.reg physical) bit
      offset source valid reads),?_⟩
    rw [selectedEq]
    intro candidate member
    cases List.mem_singleton.mp member
    exact .test _ _ _ _
  | returned =>
    refine ⟨return_route run sources target context index bound row rowContext rowIndex source valid origins linkCheck,?_⟩
    rw [selected_return index bound 30 true source]
    intro candidate member
    cases List.mem_singleton.mp member
    exact .returned

#print axioms control_routes
end SClean.Split.Control
