import SClean.BorrowedReadSound
import SClean.TargetReadDemand
import SClean.TargetEffects

/-!
[inferred] The actual checked source/target rows discharge the two liveness
premises and the common-address premise of a borrowed word read. The read
certificate supplies private-word equality independently of fresh load names.
-- @ref LLP 0002.003#34-producers — compose checked row demand with concrete borrowed-load values.
-/
namespace SClean.BorrowedReadRows
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem value (sourceRow : Demand.Row) (targetRow : TargetDemand.Row) (next : List Nat)
    (values : Symbolic.Pair) (environment : Environment) (frame : Addr) (source target : Arm64.State)
    (related : JointRows.Related sourceRow.live targetRow.live values environment frame source target)
    (destination base : Fin 31) (offset : Addr) (nonframe : base.val ≠ 6) (ordinary : destination.val ≠ 30)
    (sourceEffects : DemandSound.CheckedEffects sourceRow (.memory true .x (Recipe.reg destination) (Recipe.reg base) (.offset offset)))
    (targetDemand : TargetDemand.rowCheck sourceRow next targetRow
      (some (.memory true .x (Recipe.reg destination) (Recipe.reg base) (.offset offset))) = true)
    (demanded : destination.val ∈ targetRow.out)
    (addressEqual : Symbolic.same (values.source base.val) (values.target base.val) = true)
    (checked : BorrowedReadCheck.row (.memory true .x (Recipe.reg destination) (Recipe.reg base) (.offset offset))
      (some (.memory true .x (Recipe.reg destination) (Recipe.reg base) (.offset offset))) targetRow.out values = true)
    (cell : Nat) (member : cell ∈ Demand.proposal.taken)
    (sourceAddress : source.x base+offset = frame+BitVec.ofNat 64 cell) :
    LoadInterpretation.value source .x base offset = LoadInterpretation.value target .x base offset := by
  obtain ⟨effect,targetEffects⟩ := TargetEffects.checked sourceRow next targetRow _ targetDemand
  have sourceDemanded := TargetReadDemand.source_result sourceRow next targetRow .x destination base offset nonframe targetDemand demanded
  have shared := BorrowedReadSound.from_row values destination base offset _ targetRow.out nonframe demanded checked
  have leftNeeds := UnknownDemand.load sourceRow .x destination base offset nonframe ordinary sourceEffects
  have rightNeeds := UnknownDemand.load (TargetEffects.row sourceRow targetRow effect) .x destination base offset nonframe ordinary targetEffects
  have equal := JointValues.register sourceRow.live targetRow.live values environment frame source target related base leftNeeds.1 rightNeeds.1 addressEqual
  have targetAddress : target.x base+offset = frame+BitVec.ofNat 64 cell := by rw [←equal]; exact sourceAddress
  exact BorrowedReadSound.value sourceRow (TargetEffects.row sourceRow targetRow effect) values environment frame source target related
    destination base offset nonframe ordinary sourceEffects targetEffects sourceDemanded demanded shared cell member sourceAddress targetAddress

#print axioms value
end SClean.BorrowedReadRows
