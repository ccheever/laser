-- @ref LLP 0049.017.010.003#a-ranked-rule-at-loop-headers
import Rank
namespace ArmBlock.Path
open Laser.Portable

-- Consume a portable segment on each machine edge. Let different
-- branches spend different amounts of fuel and retain the exact bound.
def Source (e : Env) (s : Locals) (c : List Stmt) (limit : Nat) (log : Writes) (x : Nat) :=
  ∃ b, b ≤ limit ∧ run e.read b s c = prependWrites log (.value x)

namespace Source

theorem join (w v : Writes) (out : Outcome) :
    prependWrites w (prependWrites v out) = prependWrites (w++v) out := by
  induction w with
  | nil => rfl
  | cons p _ ih => cases p; exact congrArg _ ih

theorem follow {e : Env} {k s c w t more tailLimit v x limit}
    (start : walk e.read k s c = some (w,t,more))
    (tail : Source (Edit.replay e w) t more tailLimit v x)
    (room : tailLimit+k ≤ limit) :
    Source e s c limit (w++v) x := by
  obtain ⟨b,le,rest⟩ := tail
  refine ⟨b+k,by omega,?_⟩
  rw [transfer start]
  change prependWrites w (run (Edit.replay e w).read b t more) = _
  rw [rest,join]

theorem back {e : Env} {k s c w t more tailLimit v x limit}
    (start : walk e.read k s c = some (w,t,resume more))
    (tail : Source (Edit.replay e w) t more tailLimit v x)
    (room : tailLimit+k ≤ limit) :
    Source e s c limit (w++v) x := by
  refine follow start (tailLimit:=tailLimit) ?_ room
  obtain ⟨b,le,rest⟩ := tail
  exact ⟨b,le,(resume_run _ _ _ _).trans rest⟩

#print axioms back
end Source
end ArmBlock.Path
