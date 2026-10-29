import SClean.JointRows

/-!
[inferred] Successful ordinary symbolic execution is sequential in the real
ISA. Together with the checked shrinking map, retained and erased ordinary
rows both reach the next mapped PC.
-- @ref LLP 0002.003#34-producers — connect ordinary live-value rows to actual position-map advancement.
-/
namespace SClean.OrdinaryPC
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem scalar (instruction : Instr) (values : Nat → Term) (action : Scalar.Action)
    (compiled : Scalar.compile instruction values = some action) : Recipe.sequential instruction = true := by
  cases instruction <;> simp only [Scalar.compile] at compiled <;> first | contradiction | rfl

theorem ordinary (instruction : Instr) (values next : Nat → Term)
    (checked : Symbolic.ordinary instruction values = some next) : Recipe.sequential instruction = true := by
  unfold Symbolic.ordinary at checked
  split at checked
  · rfl
  · unfold Symbolic.executeScalar at checked
    cases compiled : Scalar.compile instruction values with
    | none => simp only [compiled] at checked; contradiction
    | some action => exact scalar instruction values action compiled

theorem target (base : Addr) (index : Nat) (instruction : Option Instr) (values next : Nat → Term) (state : Arm64.State)
    (bound : index < 8985) (pc : state.pc = base+BitVec.ofNat 64 (4*Position.point index))
    (shape : instruction.isSome = Position.kept index)
    (checked : Symbolic.optional instruction values = some next) :
    (JointInterpretation.optional instruction state).pc = base+BitVec.ofNat 64 (4*Position.point (index+1)) := by
  cases instruction with
  | none =>
    have removed : Position.kept index = false := shape.symm
    exact pc.trans (ControlExecution.deleted base index bound removed)
  | some instruction =>
    have retained : Position.kept index = true := shape.symm
    change (Arm64.exec instruction state).pc = _
    rw [Recipe.sequential_pc instruction state (ordinary instruction values next checked),pc]
    exact ControlExecution.sequential base index bound retained

#print axioms ordinary
#print axioms target
end SClean.OrdinaryPC
