import SClean.AssignmentInterpretation

/-!
[inferred] Non-link control changes only PC and therefore preserves every
interpreted scalar/private value, including flags, SP, and saved link words.
-- @ref LLP 0002.003#34-producers — separate data interpretation from branch selection and map relocation.
-/
namespace SClean.RegisterControl
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation
open Expressions (Term)
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

def supported : Instr → Bool
  | .branch false _ | .branchCond .. | .compareBranch .. | .testBranch .. | .branchReg .. => true
  | _ => false

theorem view (frame : Addr) (state : Arm64.State) (instruction : Instr) (eligible : supported instruction = true) :
    Interpretation.view frame (Arm64.exec instruction state) = Interpretation.view frame state := by
  cases instruction with
  | branch link offset => cases link <;> first | rfl | contradiction
  | branchCond condition offset | compareBranch width nonzero register offset | testBranch nonzero register bit offset | branchReg register returned => rfl
  | _ => contradiction

theorem represents (tracked : Nat → Prop) (values : Nat → Term) (environment : Environment) (frame : Addr) (state : Arm64.State)
    (instruction : Instr) (eligible : supported instruction = true) (holds : Represents tracked values environment frame state) :
    Represents tracked values environment frame (Arm64.exec instruction state) := by
  intro q member allowed
  rw [view frame state instruction eligible]
  exact holds q member allowed

theorem pool_pointer (state : Arm64.State) (base : Addr) (index offsetByte : Nat) (offset : Addr)
    (pc : state.pc = base+BitVec.ofNat 64 (4*index))
    (literal : (BitVec.ofNat 64 (4*index)+offset).toNat = offsetByte) :
    state.pc+offset = base+BitVec.ofNat 64 offsetByte := by
  have bits := congrArg (BitVec.ofNat 64) literal
  rw [BitVec.ofNat_toNat,BitVec.setWidth_eq] at bits
  rw [pc,BitVec.add_assoc,bits]

#print axioms represents
#print axioms pool_pointer
end SClean.RegisterControl
