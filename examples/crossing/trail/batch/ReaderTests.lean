-- @ref LLP 0049.017.011#moving-data-across-branches
import Early

namespace ReaderTests
open ArmBlock Region
set_option maxHeartbeats 6000000
set_option maxRecDepth 16384

abbrev l := FareLoop.Trail.reader.words
abbrev r := Early.Trail.reader.words
abbrev ps := Early.Trail.Fare.schedule

#guard decide (pending l r ps 24 = [(24,24,.different),(41,41,.different)])

-- Replay from a valid ABI entry on n zeroes. The input ends exactly
-- after the last load. Obtain the actual vector mask and register bank.
def e (n : Nat) : Env :=
  ⟨0,fun a => if 8192 ≤ a ∧ a < 8192+4*n ∧ a%4 = 0 then some 0 else none,12288⟩
def entry (n : Nat) : State :=
  ⟨fun i => [8192,n,n,12288][i]?.getD 0,fun _ => ⟨0,0,0,0⟩,⟨false,false⟩,none⟩

def start (n pc : Nat) : Trace.Test :=
  fun _ i s w => decide (i = pc ∧ s.r 2 = n ∧ s.r 4 = 0 ∧ w = [])

theorem reach (n pc : Nat)
    (ok : Trace.seek l (Trace.label pc) (start n pc) 32 true (e n) 0 (entry n) [] = true) :
    ∃ s, Edit.Runs l (e n) 0 (entry n) [] pc s ∧ s.r 2 = n ∧ s.r 4 = 0 := by
  obtain ⟨i,t,w,f,h⟩ := Trace.sound ok
  simp only [start,decide_eq_true_eq,List.nil_append] at h
  obtain ⟨rfl,a,b,rfl⟩ := h
  exact ⟨t,f.run,a,b⟩

-- Look ONLY at the successor. Both loops must go to reduction.
def done : Post := fun j _ _ => j = 47

theorem guards :
    ¬ subgraph l (r.set 26 0x6b04005f) ps 24 24 24 ∧
    ¬ subgraph l (r.set 43 0x6b04005f) ps 41 41 24 ∧
    ¬ subgraph l (r.set 45 0x6b02005f) ps 41 41 24 := by
  -- Compare with cursor instead of threshold, or clobber flags
  -- with CMP w2,w2 after the threshold comparison.
  refine ⟨?_,?_,?_⟩
  all_goals
    unfold subgraph
    conv in tree _ _ _ _ => cbv
    conv in tree _ _ _ _ => cbv
    intro bad
  · obtain ⟨s,_,len,zero⟩ := reach 16 24 (by decide +kernel)
    have h := bad (e 16) s done
    simp [Tree.run,Path.step,Path.change,Path.ordinary,next,exec,State.low,
      State.flags,State.set,State.vec,Operand.get,len,zero,done,clip] at h
    revert h
    decide +kernel
  all_goals
    obtain ⟨s,_,len,zero⟩ := reach 4 41 (by decide +kernel)
    have h := bad (e 4) s done
    simp [Tree.run,Path.step,Path.change,Path.ordinary,next,exec,State.low,
      State.flags,State.set,State.vec,Operand.get,len,zero,done,clip] at h
    revert h
    decide +kernel

#print axioms guards
end ReaderTests
