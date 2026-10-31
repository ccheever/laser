import SDscan.Split.HelperIdent.CallerAlpha
import SDscan.Split.HelperIdent.CallerAtComponents
import SDscan.Split.HelperIdent.CallerBoundary

/-! [inferred] Accepted predecessor bytes establish a strictly pre-EOF
helper cursor, using the actual byte-at result and the 64 LF padding bytes.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — derive the scan's numeric entry bound.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

 theorem at_result_byte (s : Arm64.State) : ((atResult s).setWidth 8).setWidth 64 = atResult s := by
  unfold atResult
  split
  · rw [BitVec.setWidth_setWidth_of_le _ (by decide : 8 ≤ 64),BitVec.setWidth_eq]
  · rfl

 theorem caller_letter_bound (run : Run 0) (called tested : FragmentV1Machine.State)
    (resources : AtResources run.a called) (context : SourceContext run called)
    (value : tested.machine.x 3 = atResult called.machine)
    (accepted : Contextual.callerLetter tested.machine = true) : (atIndex called.machine).toNat < run.a.n := by
  have letter : Validator.Showcase.Spec.letter ((atResult called.machine).setWidth 8) = true := by
    rw [Contextual.callerLetter,value,←at_result_byte called.machine,Alpha.byte_letter] at accepted
    exact accepted
  have inside : atInside called.machine = true := by
    by_cases lower : (atIndex called.machine).toNat < (atCapacity called.machine).toNat
    · simpa only [atInside,decide_eq_true_eq] using lower
    · rw [atResult,if_neg lower] at letter
      contradiction
  exact at_letter_before_end run.a resources.small called.machine (resources.source inside) resources.capacity context.padding letter

#print axioms caller_letter_bound
end SDscan.Split.HelperIdent
