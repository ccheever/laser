-- Counterexamples to the route specification do not depend on the body
-- result. Even an observationally redundant call has a specified route.
namespace Reject
open Laser.Values Caller
set_option maxRecDepth 8000
set_option maxHeartbeats 4000000

theorem changed (n : Nat) (k : Word) (h : n < 2^32)
    (bad : Direct.caller n (fun _ => k) ≠ Split.spec true true n (fun _ => k)) :
    ¬ Direct.ConnectedTo (Split.spec true true) :=
  fun good => bad (good.1 _ h _)

-- A caller can satisfy the original length premise but fail the frame.
example : ¬ accepts [.edit,.edit] 2 (.enter [⟨0,1⟩,⟨0,1⟩]) := by simp [accepts,separate]
example : ¬ accepts [.edit,.edit] 2 (.enter [⟨0,1⟩,⟨2,1⟩]) := by simp [accepts,separate]

end Reject
