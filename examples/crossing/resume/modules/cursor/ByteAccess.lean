-- @ref LLP 0049.017.010.001#byte-inputs-and-register-schedules
import ArmEdit
namespace ArmBlock.ByteAccess
open Laser.Portable
set_option maxHeartbeats 800000

-- Memory is a little-endian word projection. Only the addressed byte
-- needs permission. Do not model an unaligned or widened machine read.
def atByte (e : Env) (p : Nat) : Option Nat :=
  (e.read (4*(p/4))).map fun cell => (cell >>> (8*(p%4))) % 256

abbrev Permission := Nat → Nat → Prop

-- Reuse ordinary edit execution and wide publication without giving
-- untyped word proofs a path through a byte read. A permission relates
-- the decoded base register to the actual byte address, before wrapping.
inductive Run (ws : Words) (allow : Permission) :
    Env → Nat → State → Writes → Nat → State → Prop where
  | finish {e pc s x u} :
      Wide.End ws e pc s x (fun t => t = u) → Run ws allow e pc s [] x u
  | block {e pc s w to t more x u} :
      Edit.Runs ws e pc s w to t →
      Run ws allow (Edit.replay e w) to t more x u →
      Run ws allow e pc s (w++more) x u
  | read {e pc s a b d p v w x u} :
      fetch ws pc = some (.loadByte d a b) → s.result = none →
      s.r a + s.r b = p → p < 2^64 → allow a p → atByte e p = some v →
      Run ws allow e (pc+1) (s.set d v) w x u →
      Run ws allow e pc s w x u

theorem Run.kept {ws f allow e pc s w x u} (ok : Frame.check f ws = true)
    (r : Run ws allow e pc s w x u) : f.kept s u := by
  induction r with
  | finish last =>
    obtain ⟨_,_,_,_,_,_,_,_,_,endRun,_,_,_,rfl⟩ := last
    have kept := Edit.preserved ok endRun
    exact kept
  | block before _ ih => exact (Edit.preserved ok before).chain ih
  | read code _ _ _ _ _ _ ih =>
    exact (scalarSet (Frame.permission ok code) _).chain ih

theorem Run.step {ws allow e pc s op to t w x u}
    (code : fetch ws pc = some op) (go : next e pc s op = some (to,t))
    (tail : Run ws allow e to t w x u) : Run ws allow e pc s w x u :=
  .block (.plain code go .same) tail

end ArmBlock.ByteAccess
