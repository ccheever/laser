import SClean.BorrowedReadCheck
import SClean.JointLoad
import SPromote.BorrowedFacts

/-!
[inferred] An unknown word load from an address-taken private cell has equal
actual values only after checking that cell's symbolic names. Source and
target demands make both interpretations available; no fresh load name is
used to justify its own value. Global checker acceptance is separate.
-- @ref LLP 0002.003#34-producers — discharge borrowed private-read equality from independently interpreted names.
-/
namespace SClean.BorrowedReadSound
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem byte_offsets : Demand.proposal.taken = SPromote.Context.proposal.taken := by decide +kernel

theorem from_row (values : Symbolic.Pair) (destination base : Fin 31) (offset : Addr)
    (target : Arm64.Instr) (out : List Nat) (nonframe : base.val ≠ 6)
    (demanded : destination.val ∈ out)
    (checked : BorrowedReadCheck.row (.memory true .x (Recipe.reg destination) (Recipe.reg base) (.offset offset))
      (some target) out values = true) :
    Demand.proposal.taken.all (fun cell => Symbolic.same (values.source (100000+cell)) (values.target (100000+cell))) = true := by
  have different : Recipe.reg base ≠ (6 : Arm64.Reg) := by
    intro equal
    have numeric := congrArg BitVec.toNat equal
    rw [Recipe.reg_toNat] at numeric
    exact nonframe numeric
  have nonframeBool : (Recipe.reg base != (6 : Arm64.Reg)) = true := bne_iff_ne.mpr different
  simpa only [BorrowedReadCheck.row,Recipe.reg_toNat,nonframeBool,
    List.contains_iff_mem.mpr demanded,Bool.true_and,↓reduceIte] using checked

theorem value (sourceRow targetRow : Demand.Row) (values : Symbolic.Pair)
    (environment : Environment) (frame : Addr) (source target : Arm64.State)
    (related : JointRows.Related sourceRow.live targetRow.live values environment frame source target)
    (destination base : Fin 31) (offset : Addr) (nonframe : base.val ≠ 6) (ordinary : destination.val ≠ 30)
    (sourceEffects : DemandSound.CheckedEffects sourceRow (.memory true .x (Recipe.reg destination) (Recipe.reg base) (.offset offset)))
    (targetEffects : DemandSound.CheckedEffects targetRow (.memory true .x (Recipe.reg destination) (Recipe.reg base) (.offset offset)))
    (sourceDemanded : destination.val ∈ sourceRow.out) (targetDemanded : destination.val ∈ targetRow.out)
    (checked : Demand.proposal.taken.all (fun cell => Symbolic.same (values.source (100000+cell)) (values.target (100000+cell))) = true)
    (cell : Nat) (member : cell ∈ Demand.proposal.taken)
    (sourceAddress : source.x base+offset = frame+BitVec.ofNat 64 cell)
    (targetAddress : target.x base+offset = frame+BitVec.ofNat 64 cell) :
    LoadInterpretation.value source .x base offset = LoadInterpretation.value target .x base offset := by
  have leftNeeds := UnknownDemand.load sourceRow .x destination base offset nonframe ordinary sourceEffects
  have rightNeeds := UnknownDemand.load targetRow .x destination base offset nonframe ordinary targetEffects
  have shared := List.all_eq_true.mp checked cell member
  have originalMember : cell ∈ SPromote.Context.proposal.taken := byte_offsets ▸ member
  obtain ⟨slot,cellEq,_fixed,_nonlink⟩ := SPromote.BorrowedFacts.slot cell originalMember
  have actual := JointValues.location sourceRow.live targetRow.live values environment frame source target related (100000+cell)
    (leftNeeds.2.2 rfl sourceDemanded cell member) (rightNeeds.2.2 rfl targetDemanded cell member)
    (by rw [cellEq]; simp [Interpretation.valid,SPromote.WordView.valid,slot.isLt]) shared
  rw [cellEq] at actual sourceAddress targetAddress
  have word : source.mem.readLE (frame+BitVec.ofNat 64 (8*slot.val)) 8 = target.mem.readLE (frame+BitVec.ofNat 64 (8*slot.val)) 8 := by
    simpa [Interpretation.view,show 100000+8*slot.val ≠ 33 by omega] using actual
  simp only [LoadInterpretation.value,sourceAddress,targetAddress,Arm64.Size.bytes,BitVec.setWidth_eq]
  exact word

#print axioms byte_offsets
#print axioms value
end SClean.BorrowedReadSound
