-- @ref LLP 0049.019.004#connect-the-portable-loop
-- Compiled only on the changed K comparison with the original words.
import Linked
open Line.Search ArmBlock Laser.Dispatch
namespace Counterexample

def tie : Input where
  env := ⟨0,fun p => if p = 4096 then some 7 else none,1024⟩
  base := 4096
  cap := 1
  n := 1
  x := 7
  a := fun _ => 7
  e := fun k => 7*k
  cap32 := by decide
  used32 := by decide
  pos32 := by decide
  origin := by decide
  aligned := by decide
  extent := by decide
  slot := by decide
  apart := by decide

def start : State where
  r := fun r => match r with
    | 0 => 4096 | 1 | 2 => 1 | 3 => 7 | 4 => 1024 | _ => 0
  v := fun _ => ⟨0,0,0,0⟩
  f := ⟨false,false⟩
  result := none

theorem different :
    runSource (restrict tie) start 110 = .value 0 ∧
    ∃ t, Runs words (restrict tie) 0 start 96 t ∧ fetch words 96 = some .ret ∧
      t.r 0 = 0 ∧ t.result = some 1 ∧ clobbers.kept start t := by
  have args : Args tie start := ⟨rfl,rfl,rfl,rfl,rfl,rfl⟩
  have ready : Ready tie := by
    refine ⟨by decide,?_,by decide,?_⟩
    · intro n h
      change n ≤ 1 at h
      rcases show n=0 ∨ n=1 by omega with rfl|rfl <;> rfl
    · intro j h
      change j < 1 at h
      rw [show j=0 by omega]
      rfl
  exact ⟨by decide +kernel, boundedHit args (fun _ => ready)⟩
#print axioms different
end Counterexample
