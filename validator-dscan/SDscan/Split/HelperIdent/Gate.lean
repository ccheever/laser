import SDscan.Split.HelperIdent.CallerHead
import SDscan.Split.HelperIdent.CallerTail
import SDscan.Split.HelperIdent.Trace

/-! [inferred] Complete contextual vendor caller transfer, including the
zero-prefix bypass, rejected byte path and accepted changed-helper call.
-- @ref LLP 0002.003#34-producers — discharge all paths to both caller joins.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 2000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

 theorem gate_transfer : GateTransfer := by
  intro run code source target pair tail
  by_cases zero : source.machine.x 11 = 0
  · obtain ⟨rest,result⟩ := gate_zero run code source target pair tail zero
    exact ⟨callerZeroCode,callerZeroCode,rest,2195,result⟩
  · obtain ⟨left,right,rest,accept,head⟩ := caller_head run code source target pair tail zero
    cases accept with
    | false =>
      have pair := gate_join run 2195 (by decide) _ _ head.paired head.roots head.sourcePC head.targetPC
      exact ⟨left,right,rest,2195,head.bridge.finish run code source target left right rest 2195 (by decide) pair head.positive⟩
    | true =>
      obtain ⟨nextLeft,nextRight,finish,result⟩ := caller_tail run rest (Word.execute left source) (Word.execute right target)
        head.paired head.bridge.sourceTail head.roots head.sourcePC head.targetPC (head.cursorBound rfl)
      have bridge := head.bridge.append run code source target left right rest nextLeft nextRight finish result.bridge
      have final : Pair run 2245 (Word.execute (left++nextLeft) source) (Word.execute (right++nextRight) target) := by
        simpa only [Word.execute_append] using result.pair
      refine ⟨left++nextLeft,right++nextRight,finish,2245,bridge.finish run code source target _ _ _ 2245 (by decide) final ?_⟩
      rw [List.length_append]
      have := head.positive
      omega

#print axioms gate_transfer
end SDscan.Split.HelperIdent.Contextual
