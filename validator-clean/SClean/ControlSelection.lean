import SClean.ControlExecution
import SClean.JointValues

/-!
[inferred] Interpret the control certificate's operand equalities and literal
comparisons in the actual ISA. These lemmas cover removed comparisons and
comparisons replaced by unconditional branches, as well as retained branch
predicates. They do not assume that certificate acceptance is a simulation.
-- @ref LLP 0002.003#34-producers — discharge actual branch selection from interpreted checked terms.
-/
namespace SClean.ControlSelection
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem flags (sourceLive targetLive : List Nat) (values : Symbolic.Pair)
    (environment : Environment) (frame : Addr) (source target : Arm64.State)
    (related : JointRows.Related sourceLive targetLive values environment frame source target)
    (sourceMember : 32 ∈ sourceLive) (targetMember : 32 ∈ targetLive)
    (same : Symbolic.same (values.source 32) (values.target 32) = true) :
    source.flags = target.flags := by
  apply ValueInterpretation.flags frame source target
  exact JointValues.location sourceLive targetLive values environment frame source target related
    32 sourceMember targetMember (by decide +kernel) same

theorem comparison (sourceLive targetLive : List Nat) (values : Symbolic.Pair)
    (environment : Environment) (frame : Addr) (source target : Arm64.State)
    (related : JointRows.Related sourceLive targetLive values environment frame source target)
    (r : Fin 31) (sourceMember : r.val ∈ sourceLive) (targetMember : r.val ∈ targetLive)
    (same : Symbolic.same (values.source r.val) (values.target r.val) = true)
    (width : Arm64.Width) (nonzero : Bool) :
    ((source.read width (Recipe.reg r) != 0) == nonzero) =
      ((target.read width (Recipe.reg r) != 0) == nonzero) := by
  have equal := JointValues.register sourceLive targetLive values environment frame source target related r sourceMember targetMember same
  simp only [Arm64.State.read,Recipe.read_reg,equal]

theorem test (sourceLive targetLive : List Nat) (values : Symbolic.Pair)
    (environment : Environment) (frame : Addr) (source target : Arm64.State)
    (related : JointRows.Related sourceLive targetLive values environment frame source target)
    (r : Fin 31) (sourceMember : r.val ∈ sourceLive) (targetMember : r.val ∈ targetLive)
    (same : Symbolic.same (values.source r.val) (values.target r.val) = true)
    (bit : Nat) (nonzero : Bool) :
    ((source.readX (Recipe.reg r)).getLsbD bit == nonzero) =
      ((target.readX (Recipe.reg r)).getLsbD bit == nonzero) := by
  have equal := JointValues.register sourceLive targetLive values environment frame source target related r sourceMember targetMember same
  simp only [Recipe.read_reg,equal]

theorem literal (tracked : Nat → Prop) (values : Nat → Term) (environment : Environment)
    (frame : Addr) (source : Arm64.State) (r : Fin 31) (value : Addr)
    (holds : Represents tracked values environment frame source) (member : tracked r.val)
    (named : values r.val = .literal value) : source.x r = value := by
  have actual := holds r.val member (by simp [valid,SPromote.WordView.valid,r.isLt])
  rw [named] at actual
  simpa [Term.eval,Interpretation.view,SPromote.WordView.view,r.isLt,
    show r.val ≠ 33 by have := r.isLt; omega] using actual.symm

theorem removed_compare (tracked : Nat → Prop) (values : Symbolic.Pair) (environment : Environment)
    (frame : Addr) (source : Arm64.State) (r : Fin 31) (width : Arm64.Width) (nonzero : Bool)
    (index : Nat) (offset : Addr) (holds : Represents tracked values.source environment frame source)
    (member : tracked r.val)
    (accepted : Symbolic.branchCheck index (.compareBranch width nonzero (Recipe.reg r) offset) none values = true) :
    Arm64.exec (.compareBranch width nonzero (Recipe.reg r) offset) source = {source with pc := source.pc+4} := by
  simp only [Symbolic.branchCheck,Recipe.reg_toNat] at accepted
  cases named : values.source r.val <;> simp only [named] at accepted
  case input => contradiction
  case apply => contradiction
  case literal value =>
    exact ControlExecution.compare_not_taken source width nonzero r offset value
      (literal tracked values.source environment frame source r value holds member named) (of_decide_eq_true accepted)

theorem unconditional_compare (tracked : Nat → Prop) (values : Symbolic.Pair) (environment : Environment)
    (frame : Addr) (source : Arm64.State) (r : Fin 31) (width : Arm64.Width) (nonzero : Bool)
    (index : Nat) (offset relocated : Addr) (holds : Represents tracked values.source environment frame source)
    (member : tracked r.val)
    (accepted : Symbolic.branchCheck index (.compareBranch width nonzero (Recipe.reg r) offset) (some (.branch false relocated)) values = true) :
    Arm64.exec (.compareBranch width nonzero (Recipe.reg r) offset) source = {source with pc := source.pc+offset} := by
  simp only [Symbolic.branchCheck,Recipe.reg_toNat] at accepted
  cases named : values.source r.val <;> simp only [named] at accepted
  case input => contradiction
  case apply => contradiction
  case literal value =>
    exact ControlExecution.compare_taken source width nonzero r offset value
      (literal tracked values.source environment frame source r value holds member named) (of_decide_eq_true accepted)

#print axioms flags
#print axioms comparison
#print axioms test
#print axioms removed_compare
#print axioms unconditional_compare
end SClean.ControlSelection
