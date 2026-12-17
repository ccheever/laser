-- @ref LLP 0049.006#load-order — cross the early branch with a single load.
open Laser.Values Block
def move : Block.Pins := []
set_option maxHeartbeats 6000000
set_option maxRecDepth 6000
theorem crossed : Evidence Replacement.Direct.trial Reordered.Replacement.Direct.trial
    (bindings Replacement.Direct.trial move)
    (propose (image Replacement.Direct.trial) (image Reordered.Replacement.Direct.trial) Replacement.Direct.trial.output) := by
  check_blocks Replacement.Direct.trial Reordered.Replacement.Direct.trial move
theorem moved : Reordered.Replacement.Direct.AllInputs := Block.transfer Shared.verified crossed
theorem reaches : Reordered.Replacement.Direct.ConnectedTo (Split.spec false false) := Block.connected outer crossed
#print axioms moved
#print axioms reaches
-- Even when both loads would be permitted, grant only the right.
namespace OnZero
open Laser.Values Arm Block

def only (right : Nat) : Access := fun write p => write = false ∧ p = right

theorem order (s : Arm.State) (lr : s.lr = .outside) (ok : s.ok)
    (distinct : (s.x 0).toNat ≠ (s.x 1).toNat) (zero : s.h.atByte (s.x 1).toNat = 0#64) :
    Arm.meets (image Reordered.Replacement.Direct.trial) (only (s.x 1).toNat) 0 (.done (word 0) s.h) 5 (.target 4) s ∧
    ¬ Arm.meets (image Replacement.Direct.trial) (only (s.x 1).toNat) 0 (.done (word 0) s.h) 5 (.target 4) s := by
  generalize a : image Reordered.Replacement.Direct.trial = after
  generalize b : image Replacement.Direct.trial = before
  cbv at a b
  rw [←a,←b]
  clear a b
  simp [Arm.meets,Arm.step,Arm.State.set,put,ok,lr,only,zero,distinct]
end OnZero
#print axioms OnZero.order
