-- @ref LLP 0049.019.004#carry-a-proof-across-schedules
import Checks
open ArmBlock ArmBlock.Path Laser.Portable
namespace Willow.Checks
def accepts : Post := fun _ _ _ => True
def pre (ws : Words) (cuts : List Nat) (fuel : Nat) (p : Post) :=
  wp (decodeAll ws) cuts p fuel false env 0 (args 32) []

-- Neither the starting cut nor a missing successor grants progress.
-- A real self-edge reaches a cut but does not establish termination.
example : ¬pre [0x14000000] [0] 1 accepts := fun h => h
example : ¬pre [0x14000000] [] 4 accepts := fun h => h
example : ¬pre [0x14000001] [1] 2 accepts := fun h => h
example : ¬pre [0xffffffff] [] 2 accepts := fun h => h
example : pre [0x14000000] [0] 2 (fun x _ _ => x = .cut 0) := by rfl
example : ¬pre [0x14000000] [0] 2 (fun x _ _ => x = .ret 0) := by
  intro h
  exact Exit.noConfusion (show Exit.cut 0 = .ret 0 from h)
example : pre [0x14000001,0xd65f03c0] [1] 2 (fun x _ _ => x = .ret 1) := by rfl

-- A cut before a failing load is an obligation to resume there.
-- A request for that same cut on entry cannot discharge the obligation.
def miss : Words := [0x14000001,0xb9400003,0xd65f03c0]
def unreadable := {env with read := fun _ => none}
example : Reaches miss [1] unreadable 0 (args 32) (fun x _ _ => x = .cut 1) := by
  apply derive
  rfl
example : ¬wp (decodeAll miss) [1] accepts 3 false unreadable 1 (args 32) [] := fun h => h
example : ¬wp (decodeAll miss) [] accepts 3 false unreadable 0 (args 32) [] := fun h => h
example : ¬pre [0x14000000] [0] 2 (fun _ t _ => t.low 1 < (args 32).low 1) :=
  fun h => (Nat.lt_irrefl _) h

-- The same eight writes and the same final edit memory. A consumer
-- observes 5 only when it reads the lane after the store.
def observed (x : Nat) : Post := fun exit t w =>
  exit = .ret 2 ∧ w = log ∧ (t.v 3).a = x

example : Reaches (testWords ++ [0xd65f03c0]) [] env 0 (args 32) (observed 5) := by
  apply derive
  exact ⟨rfl,rfl,by decide,rfl,rfl,rfl⟩
def early : Words := [0x3cdf0003,0xad3f0801,0xd65f03c0]
example : Reaches early [] env 0 (args 32) (observed 99) := by
  apply derive
  exact ⟨rfl,rfl,by decide,rfl,rfl,rfl⟩
example : ¬pre early [] 3 (observed 5) := by
  intro h
  exact (by decide : (99 : Nat) ≠ 5) h.2.2.2.2.2

end Willow.Checks
