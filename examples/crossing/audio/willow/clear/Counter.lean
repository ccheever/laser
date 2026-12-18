-- @ref LLP 0049.019.004#carry-a-proof-across-schedules
import Path
open ArmBlock ArmBlock.Path Laser.Dispatch Laser.Portable
namespace Counter
def e : Env := ⟨64,fun _ => some 55,256⟩
def input (n : Nat) : State :=
  ⟨fun i => if i = 0 then 4100 else if i = 1 then n else 256,
    fun _ => ⟨1,2,3,4⟩,⟨true,true⟩,none⟩
def different (n : Nat) (exit : Exit) (s : State) (w : Writes) : Prop :=
  (match exit with | .ret _ => true | _ => false) = true ∧ s.r 0 = 0 ∧
  decide (s.result ≠ some (if n = 0 then 4294967295 else 0) ∨ w ≠ cells 4100 0 n) = true

def length : Nat := 32
theorem counterexample : Reaches words [] e 0 (input length) (different length) := by
  apply derive
  repeat' first | apply And.intro | rfl | decide +kernel
#print axioms counterexample
end Counter
