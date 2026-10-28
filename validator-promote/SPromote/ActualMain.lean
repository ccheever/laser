import SPromote.RewriteSound
import SPromote.AbstractRows

/-!
[inferred] Exact main-word lookup follows the checked original source row.
-- @ref LLP 0002.003#118-s4-the-route — expose literal target words independently of semantic execution proofs.
-/
namespace SPromote.ActualMain
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem noncall (index : Nat) (bound : index < 8967) (notCall : Static.isCall (Context.sourceInstruction index) = false) :
    Target.instructionAt (Target.point index) = TargetCheck.relocated index (Target.point index) (TargetCheck.expected (Context.sourceInstruction index)) := by
  obtain ⟨raw,instruction,key,actual,rawShape,rawSuccessors,rawCall,shape,rewrite,constants⟩ := AbstractRows.exists_row index bound
  subst instruction
  have empty := (RewriteSound.noncall raw _ rewrite (rawCall.trans notCall)).1
  have main := RewriteSound.main raw _ rewrite
  rw [key] at empty main
  simpa only [empty,List.length_nil,Nat.add_zero] using main

theorem call (index : Nat) (bound : index < 8967) (offset : Addr) (actual : Context.sourceInstruction index = .branch true offset) :
    Target.instructionAt (Target.point index+(Target.callAt index).length) =
      .branch true (TargetCheck.relocatedOffset index (Target.point index+(Target.callAt index).length) offset) := by
  obtain ⟨raw,instruction,key,rawActual,rawShape,rawSuccessors,rawCall,shape,rewrite,constants⟩ := AbstractRows.exists_row index bound
  rw [actual] at rawActual
  subst instruction
  have main := RewriteSound.main raw _ rewrite
  rw [key] at main
  exact main

end SPromote.ActualMain
