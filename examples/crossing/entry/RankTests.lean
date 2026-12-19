-- @ref LLP 0049.017.010.003#a-ranked-rule-at-loop-headers
import Rank
namespace ArmBlock.Path.Loop.Tests
open Laser.Portable

-- Two unconditional jumps. Even making both headers "exits" and
-- accepting every outcome cannot discharge the uphill edge.
def cycle : Words := [0x14000001,0x17ffffff]
def phases : Loop Nat where
  headers := [0,1]
  exits := [0,1]
  pc := id
  rank := fun i => 1-i
  live := fun i _ _ => i < 2
  goal := fun _ _ _ _ _ => True

example (e : Env) (s : State) : phases.nextGoal 0 e (.cut 1) s [] := by
  simp [nextGoal,phases]

def env : Env := ⟨0,fun _ => some 3,800⟩
def start : State := ⟨fun _ => 0,fun _ => ⟨0,0,0,0⟩,⟨false,false⟩,none⟩

theorem noCycle : ¬ phases.Closed cycle := by
  intro h
  obtain ⟨_,post,⟨fuel,path⟩,next⟩ := h 1 env start (by simp [phases])
  have taken : post (.cut 0) start [] := by
    change wp (decodeAll cycle) [0,1,0,1] post (fuel+1) false env 1 start [] at path
    conv at path in decodeAll _ => cbv
    cases fuel <;> simp [wp,step,change,ordinary,ArmBlock.next] at path
    exact path
  have jumped : Edit.Runs cycle env 1 start [] 0 start :=
    .plain (op:=.jump 0) (by decide +kernel) rfl .same
  have := next _ _ _ taken jumped
  simp [nextGoal,phases] at this

-- A transition requires the NEW value in memory and both edits in
-- order, even when omitting the first leaves the same final memory.
def overwrite (expected : Nat) (log : Writes) : Loop Nat where
  headers := [0]
  exits := []
  pc := fun _ => 0
  rank := id
  live := fun _ e _ => e.read 400 = some expected
  goal := fun i _ _ _ w => w = if i = 0 then [(400,9)] else log

theorem exactLog (expected : Nat) (log : Writes) :
    (overwrite expected log).nextGoal 1 env (.cut 0) start [(400,7)] ↔
    expected = 7 ∧ log = [(400,7),(400,9)] := by
  simp [nextGoal,overwrite,Edit.replay,applyWrites,update,eq_comm]
  exact fun _ => ⟨fun h => h (.ret 1) start,fun h _ _ => h⟩

#print axioms noCycle
#print axioms exactLog
end ArmBlock.Path.Loop.Tests
