import SPromote.InstanceCall
import SPromote.InstanceReturn
import SPromote.ExactPure
import SPromote.InstanceAdr
import SPromote.PrivateForm
import SPromote.InstanceMemory
import SPromote.PrimitiveMemory

/-!
[inferred] One source instruction expands to one target word, saves then BL,
or RET then reloads. These are proof witnesses over the unchanged point map.
-- @ref LLP 0002.003#118-s4-the-route — describe the exact target execution chunks used by trace simulation.
-/
namespace SPromote.Chunk
open Validator Showcase.FragmentV1 Lower.FragmentV1 CopyMachine

inductive Code (context index : Nat) : List Arm64.Instr → Prop where
  | single (notCall : Static.isCall (Context.sourceInstruction index) = false) : Code context index [Target.instructionAt (Target.point index)]
  | call (offset : Addr) (actual : Context.sourceInstruction index = .branch true offset) : Code context index (InstanceCall.code index)
  | resume (parent call : Nat) (actual : Context.sourceInstruction index = .branchReg 30 true)
      (selected : (Context.frame context).parent = some (parent,call)) :
      Code context index (Target.instructionAt (Target.point index)::(Transfers.reloads call).map Copy.instruction)

theorem nonempty (context index : Nat) (instructions : List Arm64.Instr) (chunk : Code context index instructions) : 0 < instructions.length := by
  cases chunk with
  | single notCall => simp
  | call offset actual => simp [InstanceCall.code]
  | resume parent call actual selected => simp

def Result (frame code host : Addr) (source : FragmentV1Machine.State) (target : FragmentV1Machine.State) : Prop :=
  (∃ context index, SuccessorBounds.Valid context index ∧ Boundary.Related frame code host context index source target) ∨
    Boundary.Returned frame code host source target

end SPromote.Chunk
