import SClean.Split.Memory.Cleanup.OriginsPaired
import SClean.Split.Memory.Cleanup.LiveOperands

/-!
[inferred] Indirect stores preserve saved pointers using the actual source
access classification and interpreted common address. Removed loads preserve
the target origin facts without executing a target instruction.
-- @ref LLP 0002.003#34-producers — protect saved-link origins across unknown-memory symbolic rows.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem unknown_target (index : Nat) (after : List Nat) (load : Bool) (size : Size) (input base : Fin 31)
    (offset : Addr) (nonframe : base.val ≠ 6) (scalar : size ≠ .q)
    (values result : Symbolic.Pair) (candidate : Instr)
    (checked : Symbolic.step index after (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset))
      (some candidate) values = some result) : candidate = .memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset) := by
  have notBase : Recipe.reg base ≠ (6 : Reg) := by intro same; exact nonframe (by simpa [Recipe.reg_toNat] using congrArg BitVec.toNat same)
  simp only [Symbolic.step,Recipe.reg_toNat] at checked
  rw [if_neg notBase,if_pos ⟨input.isLt,base.isLt,scalar⟩] at checked
  split at checked
  · assumption
  · contradiction

theorem unknown_origins (run : Run) (source target : FragmentV1Machine.State) (context index : Nat)
    (pair : MachinePair run context index source target) (row : Demand.Row) (targetRow : TargetDemand.Row)
    (nextDemand : List Nat) (load : Bool) (size : Size) (input base : Fin 31) (offset : Addr)
    (nonframe : base.val ≠ 6) (ordinary : input.val ≠ 30) (scalar : size ≠ .q)
    (next : Option Instr) (values result : Symbolic.Pair)
    (meaning : Meaning run.a.frames (sourcePool run.base) (targetPool run.a) row.live targetRow.live values source.machine target.machine)
    (sourceDemand : Demand.rowCheck row (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) = true)
    (targetDemand : TargetDemand.rowCheck row nextDemand targetRow next = true)
    (names : (Links.atRow context index).known.all (fun pair => SPromote.OriginShape.allowed pair.1) = true)
    (scope : SPromote.AccessClass.Primitive run.a.frames (BitVec.ofNat 64 run.base) SPromote.Context.proposal.taken
      (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source)
    (edge : Links.edgeCheck (Links.atRow context index) row (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) = true)
    (checked : Symbolic.step index row.out (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) next values = some result)
    (successor : Nat × Nat) (member : successor ∈ (Demand.Row.successors row)) :
    (Links.atRow successor.1 successor.2).reachable = true ∧
      LinksSound.Holds (ControlExecution.origin (BitVec.ofNat 64 run.base) (run.target.machine.x 30)) run.a.frames
        (Links.atRow successor.1 successor.2) (Arm64.exec (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source.machine) ∧
      LinksSound.Holds (ControlExecution.targetOrigin run.a.imageBase (run.target.machine.x 30)) run.a.frames
        (Links.atRow successor.1 successor.2) (JointInterpretation.optional next target.machine) := by
  have classified := SPromote.PrimitiveMemory.classified run.a.frames (BitVec.ofNat 64 run.base) SPromote.Context.proposal.taken
    source load size input base offset nonframe scope
  have sourceEffects := (DemandSound.valid row _ sourceDemand).checked
  cases next with
  | none =>
    cases load with
    | false =>
      have notBase : Recipe.reg base ≠ (6 : Reg) := by intro same; exact nonframe (by simpa [Recipe.reg_toNat] using congrArg BitVec.toNat same)
      simp only [Symbolic.step,Recipe.reg_toNat] at checked
      rw [if_neg notBase,if_pos ⟨input.isLt,base.isLt,scalar⟩] at checked
      contradiction
    | true =>
      have left := SPromote.OriginMemory.load _ run.a.frames _ source.machine size input base offset scalar ordinary names pair.sourceOrigins
      apply JointOrigins.edge _ _ run.a.frames _ row _ _ _ edge ?_ ?_ successor member
      · intro q tag known
        rw [LinksSound.after,SPromote.OriginMemory.after _ _ true size input base offset ordinary q] at known
        exact left q tag known
      · intro q tag known
        rw [LinksSound.after,SPromote.OriginMemory.after _ _ true size input base offset ordinary q] at known
        exact pair.targetOrigins q tag known
  | some candidate =>
    have same := unknown_target index row.out load size input base offset nonframe scalar values result candidate checked
    subst candidate
    have unchanged : LinksSound.Holds (ControlExecution.origin (BitVec.ofNat 64 run.base) (run.target.machine.x 30)) run.a.frames (Links.atRow context index)
        (Arm64.exec (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source.machine) ∧
      LinksSound.Holds (ControlExecution.targetOrigin run.a.imageBase (run.target.machine.x 30)) run.a.frames (Links.atRow context index)
        (Arm64.exec (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) target.machine) := by
      cases load with
      | true => exact ClassifiedOrigins.load _ _ run.a.frames _ source.machine target.machine size input base offset scalar ordinary names pair.sourceOrigins pair.targetOrigins
      | false =>
        have operands := store_operands row targetRow nextDemand values result index (sourcePool run.base) (targetPool run.a) run.a.frames
          source.machine target.machine size input base offset nonframe ordinary scalar meaning sourceEffects _ targetDemand checked
        exact ClassifiedOrigins.store _ _ run.a.frames (BitVec.ofNat 64 run.base) _ source.machine target.machine size input base offset scalar
          run.entry.frameNoWrap names classified operands.2.1 pair.sourceOrigins pair.targetOrigins
    exact ClassifiedOrigins.edge _ _ run.a.frames _ row _ _ load size input base offset ordinary edge unchanged.1 unchanged.2 successor member

#print axioms unknown_origins
end SClean.Split.Memory.Cleanup
