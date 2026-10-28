import SClean.RegisterControl
import SClean.JointRows
import SClean.PartialAssignment

/-!
[inferred] Control rows carry all scalar outputs; calls assign only the
separate LR names. Branch selection and mapped PC facts are separate from
this value-interpretation theorem.
-- @ref LLP 0002.003#34-producers — compose data liveness across actual control instructions.
-/
namespace SClean.ControlRows
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

inductive NonCall : Instr → Prop where
  | branch (offset) : NonCall (.branch false offset)
  | condition (condition offset) : NonCall (.branchCond condition offset)
  | compare (width nonzero register offset) : NonCall (.compareBranch width nonzero register offset)
  | test (nonzero register bit offset) : NonCall (.testBranch nonzero register bit offset)
  | returned : NonCall (.branchReg 30 true)

theorem no_definitions (row : Demand.Row) (instruction : Instr) (control : NonCall instruction)
    (valid : DemandSound.CheckedEffects row instruction) : row.definitions = [] := by
  have computed := valid.effect
  cases control
  all_goals
    change some (SPromote.Static.Effects.mk _ []) = some ⟨row.uses,row.definitions⟩ at computed
    exact (congrArg SPromote.Static.Effects.definitions (Option.some.inj computed)).symm

theorem call_definitions (row : Demand.Row) (offset : Addr)
    (valid : DemandSound.CheckedEffects row (.branch true offset)) : row.definitions = [] := by
  have computed := valid.effect
  change some (SPromote.Static.Effects.mk [6] []) = some ⟨row.uses,row.definitions⟩ at computed
  exact (congrArg SPromote.Static.Effects.definitions (Option.some.inj computed)).symm

theorem carried (row : Demand.Row) (instruction : Instr) (valid : DemandSound.CheckedEffects row instruction)
    (empty : row.definitions = []) : ∀ q ∈ row.out, q ∈ row.live := by
  intro q member
  exact (valid.carry q member).resolve_left (by rw [empty]; simp)

theorem supported (instruction : Instr) (control : NonCall instruction) : RegisterControl.supported instruction = true := by
  cases control <;> rfl

theorem noncall (row : Demand.Row) (instruction : Instr) (control : NonCall instruction)
    (values : Nat → Term) (environment : Environment) (frame : Addr) (state : Arm64.State)
    (valid : DemandSound.CheckedEffects row instruction)
    (holds : Represents (fun q => q ∈ row.live ∨ q = 33) values environment frame state) :
    Represents (fun q => q ∈ row.out ∨ q = 33) values environment frame (Arm64.exec instruction state) := by
  apply RegisterControl.represents (fun q => q ∈ row.out ∨ q = 33) values environment frame state instruction (supported instruction control)
  intro q member allowed
  exact holds q (member.elim (fun present => Or.inl (carried row instruction valid (no_definitions row instruction control valid) q present)) Or.inr) allowed

#print axioms noncall
end SClean.ControlRows
