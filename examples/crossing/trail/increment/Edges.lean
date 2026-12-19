-- @ref LLP 0049.017.011#carrying-the-cache-through-every-edge
import Boundaries

namespace Edges
open ArmBlock Laser.Portable
set_option maxRecDepth 16384
set_option maxHeartbeats 18000000

-- Start at dispatch with a one-element prefix [44] and two free
-- slots. The first pair either pops the live top or cancels itself.
def mem (origin : Nat) (pop : Bool) : Env :=
  ⟨origin, fun p =>
    if p = 8192 then some 44
    else if p = 4096 then some (if pop then 44 else 55)
    else if 4100 ≤ p ∧ p ≤ 4116 ∧ p%4 = 0 then some 55
    else none, 12288⟩

def regs (n : Nat) : State :=
  ⟨fun i => [4096,n,8192,3,1,12288,0,0,0,8196,0,2][i]?.getD 777,
    fun _ => ⟨1,2,3,4⟩,⟨true,false⟩,none⟩

-- Stop at the actual paired load, even if the next branch pops
-- instead of reaching the label named "pair".
def load := Op.act (.loadWW 7 8 12 (.plus 0))
def hit : Trace.Cut := fun _ op => decide (op = load)
def usesLoad (ws : Words) (e : Env) (pc n : Nat) :=
  ∃ j t, Trace.First ws hit true e pc (regs n) [] j t ∧
    fetch ws j = some load ∧ t.r 12 = 4096

theorem loaded {ws e pc n}
    (ok : Trace.seek ws hit (fun _ _ t w => decide (w = [] ∧ t.r 12 = 4096))
      8 true e pc (regs n) [] = true) : usesLoad ws e pc n := by
  obtain ⟨j,t,w,path,h⟩ := Trace.sound ok
  obtain ⟨op,atPC,found⟩ := path.arrived
  simp only [hit,decide_eq_true_eq] at found
  simp only [decide_eq_true_eq,List.nil_append] at h
  exact ⟨j,t,h.1 ▸ path,found ▸ atPC,h.2⟩

def returnsWith (ws : Words) (e : Env) (pc n i count limit : Nat) (edits : Writes) :=
  ∃ t, Trace.First ws (Trace.label pc) false e pc (regs n) edits pc t ∧
    t.r 6 = i ∧ t.r 4 = count ∧ t.r 11 = limit

theorem back {ws e pc n i count limit edits}
    (ok : Trace.seek ws (Trace.label pc)
      (fun _ j t w => decide (j = pc ∧ t.r 6 = i ∧ t.r 4 = count ∧
        t.r 11 = limit ∧ w = edits)) 32 false e pc (regs n) [] = true) :
    returnsWith ws e pc n i count limit edits := by
  obtain ⟨_,t,_,path,h⟩ := Trace.sound ok
  simp only [decide_eq_true_eq,List.nil_append] at h
  obtain ⟨rfl,x,y,z,rfl⟩ := h
  exact ⟨t,path,x,y,z⟩

def examples (a : LinkedEntry) (lostPop lostPair excess uncapped : Words)
    (has : (a.location? "batch").isSome) :=
  let pc := (a.location? "batch").get has
  let pop := mem a.origin true
  let pair := mem a.origin false
  let one : Writes := [(8196,55)]
  usesLoad a.words pop pc 6 ∧ usesLoad a.words pair pc 6 ∧
    returnsWith a.words pop pc 6 1 0 4 [] ∧ returnsWith lostPop pop pc 6 1 0 2 [] ∧
    returnsWith a.words pair pc 6 2 1 4 one ∧ returnsWith lostPair pair pc 6 2 1 2 one ∧
    returnsWith excess pop pc 6 1 0 5 [] ∧
    returnsWith a.words pop pc 3 1 0 3 [] ∧ returnsWith uncapped pop pc 3 1 0 4 []

macro "check_updates" : tactic => `(tactic| (
  refine ⟨loaded ?_,loaded ?_,back ?_,back ?_,back ?_,back ?_,back ?_,back ?_,back ?_⟩
  all_goals decide +kernel))

open Difference in
theorem feed : examples Elm.Trail.writer lostPop lostPair excess uncapped
    (by decide +kernel) := by check_updates
open Difference in
theorem refill : examples Fir.Trail.writer lostPopAgain lostPairAgain excessAgain uncappedAgain
    (by decide +kernel) := by check_updates
#print axioms loaded
#print axioms back
#print axioms feed
#print axioms refill
end Edges
