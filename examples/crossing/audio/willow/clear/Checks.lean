-- @ref LLP 0049.019.004#carry-a-nested-edit-to-paired-stores
import ClearMachine
open ArmBlock Laser.Portable

namespace Willow.Checks
def env : Env := ⟨64,fun _ => some 99,256⟩
def args (n : Nat) : State :=
  ⟨fun i => if i = 0 then 4100 else if i = 1 then 2^63+n else 256,
    fun i => if i = 1 then ⟨1,2,3,4⟩ else ⟨5,6,7,8⟩,⟨false,false⟩,none⟩

example : Placed env (args 65536) := by
  constructor
  · constructor <;> decide +kernel
  all_goals decide +kernel
example : Placed env (args 65537) := by
  constructor
  · constructor <;> decide +kernel
  all_goals decide +kernel
-- A pointer wrapping after the last cell is permitted. Moving the
-- buffer up one word would wrap a store. The result must be separate.
def moved (base : Nat) := (args 32).set 0 base
example : Placed env (moved (2^64-128)) := by
  constructor
  · constructor <;> decide +kernel
  all_goals decide +kernel
example : ¬Placed env (moved (2^64-124)) := by
  intro h
  have := (h.storage (by decide +kernel)).2.1
  exact (by decide +kernel : ¬((moved (2^64-124)).r 0 + 4*(moved (2^64-124)).low 1 ≤
    18446744073709551616)) this
example : ¬Placed env (moved 64) := by
  intro h
  have := (h.storage (by decide +kernel)).2.2.1
  simp [moved,State.set,env,State.low,args,W] at this
example : ¬Placed env (moved 160) := by
  intro h
  have := (h.storage (by decide +kernel)).2.2.2
  simp [moved,State.set,env,State.low,args,W] at this
example : ¬Edit.Slot env [(256,99)] := by
  intro h
  have := h.2.2 _ _ (List.mem_singleton_self _)
  contradiction
example : writes 4100 ((args 33).low 1) = [] ∧ Willow.output ((args 33).low 1) = 4294967295 :=
  by decide +kernel
example : frame.permits (.subs32 1 1 32) = true ∧
    {frame with flags := false}.permits (.subs32 1 1 32) = false ∧
    frame.permits (.subs32 2 1 32) = false := by decide +kernel
example : (next env 7 (args 32) (.pairStore 0 0 0 (.plus 0))).isNone := by rfl

-- STP q1,q2,[x0,#-32], LDUR q3,[x0,#-16]. The second instruction
-- must observe the second vector of the first store. Adjacent words survive.
def testWords : Words := [0xad3f0801,0x3cdf0003]
def log : Writes :=
  [(4068,1),(4072,2),(4076,3),(4080,4),(4084,5),(4088,6),(4092,7),(4096,8)]
example : Edit.Runs testWords env 0 (args 32) log 2 ((args 32).vec 3 ⟨5,6,7,8⟩) := by
  refine Edit.Runs.store (p:=4068) (d:=1) (b:=2) (a:=0) (off:=.minus 32) (w:=[])
    (by decide +kernel) rfl rfl rfl (by decide) ?_
  exact .plain (op:=.act (.loadQ 3 0 (.minus 16))) (to:=2)
    (t:=(args 32).vec 3 ⟨5,6,7,8⟩) (by decide +kernel) rfl .same
example : applyWrites env.read log 4064 = some 99 ∧ applyWrites env.read log 4100 = some 99 :=
  by decide +kernel

end Willow.Checks
