import SPromote.InstancePure

/-!
[inferred] The checked target word of an ALU row is exactly its unchanged
source instruction; no generated producer equality is assumed.
-- @ref LLP 0002.003#118-s4-the-route — execute the actual target lookup in the ALU instance.
-/
namespace SPromote.ExactPure
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem unchanged (index point : Nat) (instruction : Arm64.Instr) (eligible : PureSound.supported instruction = true) :
    TargetCheck.relocated index point (TargetCheck.expected instruction) = instruction := by
  cases instruction <;> simp only [PureSound.supported] at eligible <;> first | contradiction | rfl

theorem execute (frame code host : Addr) (context index : Nat) (source target : FragmentV1Machine.State)
    (contextBound : context < Context.frames.size)
    (lower : (Context.frame context).entry ≤ index) (upper : index < (Context.frame context).stop)
    (eligible : PureSound.supported (Context.sourceInstruction index) = true)
    (related : Boundary.Related frame code host context index source target) :
    Boundary.Related frame code host context (index+1)
      (Word.exec (Context.sourceInstruction index) source) (Word.exec (Target.instructionAt (Target.point index)) target) := by
  have sourceBound : index < 8967 := by have := (FrameKeys.source_bound context contextBound).2; omega
  obtain ⟨raw,instruction,key,actual,rawShape,rawSuccessors,rawCall,shape,rewrite,constants⟩ := AbstractRows.exists_row index sourceBound
  subst instruction
  have notCall : raw.call = false := rawCall.trans (CheckedEdges.pure_not_call _ eligible)
  have empty := (RewriteSound.noncall raw _ rewrite notCall).1
  have main := RewriteSound.main raw _ rewrite
  rw [key] at empty main
  rw [empty,List.length_nil,Nat.add_zero,unchanged index _ _ eligible] at main
  rw [main]
  exact InstancePure.execute frame code host context index source target contextBound lower upper eligible related

#print axioms execute
end SPromote.ExactPure
