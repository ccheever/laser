import SClean.Split.Safety.CleanupControlMembers

/-!
[inferred] Removed comparisons are actually untaken; comparisons rewritten
to unconditional branches are actually taken. Retained comparisons consume
the checked common operand before selecting the mapped target PC.
-- @ref LLP 0002.003#34-producers — interpret all three comparison cleanup cases on real machine values.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Demand.proposal Position.source Position.point Position.kept

theorem cleanup_removed_compare (run : Run) (node : CleanupNode) (source target : FragmentV1Machine.State)
    (width : Arm64.Width) (nonzero : Bool) (register : Fin 31) (offset : Addr)
    (actual : Position.source node.index = .compareBranch width nonzero (Recipe.reg register) offset)
    (nonlink : register.val ≠ 30) (values : Symbolic.Pair) (environment : Environment) (targetLive : List Nat)
    (related : JointRows.Related node.row.live targetLive values environment run.a.frames source.machine target.machine)
    (accepted : Symbolic.branchCheck node.index (.compareBranch width nonzero (Recipe.reg register) offset) none values = true) :
    (Word.exec (.compareBranch width nonzero (Recipe.reg register) offset) source).machine.pc = source.machine.pc+4 := by
  have effects := node.valid.checked
  rw [actual] at effects
  have needs := comparison_input node.row width nonzero register offset nonlink effects
  have untaken := ControlSelection.removed_compare (fun q => q ∈ node.row.live ∨ q = 33) values environment run.a.frames source.machine
    register width nonzero node.index offset related.1 (Or.inl needs) accepted
  change (Arm64.exec (.compareBranch width nonzero (Recipe.reg register) offset) source.machine).pc = _
  rw [untaken]

theorem cleanup_removed_compare_next (run : Run) (node : CleanupNode) (source target : FragmentV1Machine.State)
    (control : CleanupControl run node.context node.index source target) (width : Arm64.Width) (nonzero : Bool)
    (register : Fin 31) (offset : Addr) (actual : Position.source node.index = .compareBranch width nonzero (Recipe.reg register) offset)
    (nonlink : register.val ≠ 30) (kept : Position.kept node.index = false)
    (values : Symbolic.Pair) (environment : Environment) (targetLive : List Nat)
    (related : JointRows.Related node.row.live targetLive values environment run.a.frames source.machine target.machine)
    (accepted : Symbolic.branchCheck node.index (.compareBranch width nonzero (Recipe.reg register) offset) none values = true)
    (nextIndex : Nat) (nextBound : nextIndex < 8985)
    (nextPC : (Word.exec (.compareBranch width nonzero (Recipe.reg register) offset) source).machine.pc =
      BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*nextIndex)) :
    (node.context,nextIndex) ∈ node.row.successors ∧
      CleanupControl run node.context nextIndex (Word.exec (.compareBranch width nonzero (Recipe.reg register) offset) source) target := by
  have untaken := cleanup_removed_compare run node source target width nonzero register offset actual nonlink values environment targetLive related accepted
  have sequential := untaken.symm.trans nextPC
  have same := source_sequential_index _ source.machine node.index nextIndex node.codeBound nextBound control.sourcePC sequential
  have member := cleanup_same_context_member node (.compareBranch width nonzero (Recipe.reg register) offset) actual (.compare width nonzero _ offset)
    (by intro equal; cases equal) nextIndex (by
      change nextIndex ∈ (if Position.kept node.index then [node.index+1,(BitVec.ofNat 64 (4*node.index)+offset).toNat/4] else [node.index+1])
      rw [kept,same]
      exact List.mem_cons_self)
  have targetPC : target.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Position.point nextIndex) := by
    rw [same]
    exact control.targetPC.trans (ControlExecution.deleted run.a.imageBase node.index node.codeBound kept)
  exact ⟨member,cleanup_noncall_origin_edge run node source target control (.compareBranch width nonzero (Recipe.reg register) offset) none actual
    (.compare width nonzero _ offset) (by intro candidate present; contradiction) node.context nextIndex member nextPC targetPC⟩

theorem cleanup_unconditional_compare_next (run : Run) (node : CleanupNode) (source target : FragmentV1Machine.State)
    (control : CleanupControl run node.context node.index source target) (width : Arm64.Width) (nonzero : Bool)
    (register : Fin 31) (offset : Addr) (actual : Position.source node.index = .compareBranch width nonzero (Recipe.reg register) offset)
    (nonlink : register.val ≠ 30) (kept : Position.kept node.index = true)
    (values : Symbolic.Pair) (environment : Environment) (targetLive : List Nat)
    (related : JointRows.Related node.row.live targetLive values environment run.a.frames source.machine target.machine)
    (accepted : Symbolic.branchCheck node.index (.compareBranch width nonzero (Recipe.reg register) offset)
      (some (.branch false (Position.displacement node.index offset))) values = true)
    (nextIndex : Nat) (nextBound : nextIndex < 8985)
    (nextPC : (Word.exec (.compareBranch width nonzero (Recipe.reg register) offset) source).machine.pc =
      BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*nextIndex)) :
    (node.context,nextIndex) ∈ node.row.successors ∧
      CleanupControl run node.context nextIndex (Word.exec (.compareBranch width nonzero (Recipe.reg register) offset) source)
        (Word.exec (.branch false (Position.displacement node.index offset)) target) := by
  have effects := node.valid.checked
  rw [actual] at effects
  have needs := comparison_input node.row width nonzero register offset nonlink effects
  have taken := ControlSelection.unconditional_compare (fun q => q ∈ node.row.live ∨ q = 33) values environment run.a.frames source.machine
    register width nonzero node.index offset (Position.displacement node.index offset) related.1 (Or.inl needs) accepted
  have sourceNext : source.machine.pc+offset = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*nextIndex) := by
    change (Arm64.exec (.compareBranch width nonzero (Recipe.reg register) offset) source.machine).pc = _ at nextPC
    rw [taken] at nextPC
    exact nextPC
  have destination := relative_destination _ source.machine node.index nextIndex offset nextBound control.sourcePC sourceNext
  have member := cleanup_same_context_member node (.compareBranch width nonzero (Recipe.reg register) offset) actual (.compare width nonzero _ offset)
    (by intro equal; cases equal) nextIndex (by
      change nextIndex ∈ (if Position.kept node.index then [node.index+1,(BitVec.ofNat 64 (4*node.index)+offset).toNat/4] else [node.index+1])
      rw [kept]
      apply List.mem_cons_of_mem
      apply List.mem_singleton.mpr
      rw [destination]
      omega)
  have targetPC : (Word.exec (.branch false (Position.displacement node.index offset)) target).machine.pc =
      run.a.imageBase+BitVec.ofNat 64 (4*Position.point nextIndex) := by
    change target.machine.pc+Position.displacement node.index offset = _
    rw [control.targetPC]
    exact ControlExecution.relative run.a.imageBase node.index nextIndex offset nextBound destination
  exact ⟨member,cleanup_noncall_origin_edge run node source target control (.compareBranch width nonzero (Recipe.reg register) offset)
    (some (.branch false (Position.displacement node.index offset))) actual (.compare width nonzero _ offset)
    (by intro candidate present; have same := List.mem_singleton.mp present; subst candidate; exact .branch _)
    node.context nextIndex member nextPC targetPC⟩

theorem cleanup_comparison_next (run : Run) (node : CleanupNode) (source target : FragmentV1Machine.State)
    (control : CleanupControl run node.context node.index source target) (width : Arm64.Width) (nonzero : Bool)
    (register : Fin 31) (offset : Addr) (actual : Position.source node.index = .compareBranch width nonzero (Recipe.reg register) offset)
    (nonlink : register.val ≠ 30) (kept : Position.kept node.index = true)
    (targetRow : TargetDemand.Row) (nextDemand : List Nat) (values : Symbolic.Pair) (environment : Environment)
    (related : JointRows.Related node.row.live targetRow.live values environment run.a.frames source.machine target.machine)
    (demand : TargetDemand.rowCheck node.row nextDemand targetRow
      (some (.compareBranch width nonzero (Recipe.reg register) (Position.displacement node.index offset))) = true)
    (accepted : Symbolic.branchCheck node.index (.compareBranch width nonzero (Recipe.reg register) offset)
      (some (.compareBranch width nonzero (Recipe.reg register) (Position.displacement node.index offset))) values = true)
    (nextIndex : Nat) (nextBound : nextIndex < 8985)
    (nextPC : (Word.exec (.compareBranch width nonzero (Recipe.reg register) offset) source).machine.pc =
      BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*nextIndex)) :
    (node.context,nextIndex) ∈ node.row.successors ∧
      CleanupControl run node.context nextIndex (Word.exec (.compareBranch width nonzero (Recipe.reg register) offset) source)
        (Word.exec (.compareBranch width nonzero (Recipe.reg register) (Position.displacement node.index offset)) target) := by
  have sourceEffects := node.valid.checked
  rw [actual] at sourceEffects
  obtain ⟨effect,targetEffects⟩ := TargetEffects.checked node.row nextDemand targetRow _ demand
  have sourceNeeds := comparison_input node.row width nonzero register offset nonlink sourceEffects
  have targetNeeds := comparison_input (TargetEffects.row node.row targetRow effect) width nonzero register (Position.displacement node.index offset) nonlink targetEffects
  have names : Symbolic.same (values.source register.val) (values.target register.val) = true := by
    simpa only [Symbolic.branchCheck,Recipe.reg_toNat] using accepted
  have predicate := ControlSelection.comparison node.row.live targetRow.live values environment run.a.frames source.machine target.machine related
    register sourceNeeds targetNeeds names width nonzero
  have mapped := cleanup_selected_pc run node.index nextIndex source.machine target.machine offset
    ((source.machine.read width (Recipe.reg register) != 0) == nonzero) node.codeBound nextBound kept control.sourcePC control.targetPC nextPC
  have targetPC : (Word.exec (.compareBranch width nonzero (Recipe.reg register) (Position.displacement node.index offset)) target).machine.pc =
      run.a.imageBase+BitVec.ofNat 64 (4*Position.point nextIndex) := by
    change (if ((target.machine.read width (Recipe.reg register) != 0) == nonzero) then
      target.machine.pc+Position.displacement node.index offset else target.machine.pc+4) = _
    rw [←predicate]
    exact mapped
  have indices := cleanup_conditional_successor _ node.index nextIndex source.machine offset
    ((source.machine.read width (Recipe.reg register) != 0) == nonzero) node.codeBound nextBound control.sourcePC nextPC
  have member := cleanup_same_context_member node (.compareBranch width nonzero (Recipe.reg register) offset) actual (.compare width nonzero _ offset)
    (by intro equal; cases equal) nextIndex (by
      change nextIndex ∈ (if Position.kept node.index then [node.index+1,(BitVec.ofNat 64 (4*node.index)+offset).toNat/4] else [node.index+1])
      rw [kept]
      exact indices)
  exact ⟨member,cleanup_noncall_origin_edge run node source target control (.compareBranch width nonzero (Recipe.reg register) offset)
    (some (.compareBranch width nonzero (Recipe.reg register) (Position.displacement node.index offset))) actual (.compare width nonzero _ offset)
    (by intro candidate present; have same := List.mem_singleton.mp present; subst candidate; exact .compare _ _ _ _)
    node.context nextIndex member nextPC targetPC⟩

end SClean.Split.Safety
