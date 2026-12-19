-- @ref LLP 0049.017.011#moving-data-across-branches
import FirLoop
import FareLoop
namespace Motion
open ArmBlock Region
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

abbrev l := ElmLoop.Trail.writer.words
abbrev r := FirLoop.Trail.writer.words
abbrev ps := FirLoop.Trail.Feed.schedule

#guard decide (pending l r ps 16 = [(19,19,.different)])
#guard Report.issues l (r.set 19 0xd61f0000) ps 16 ==
  ["19 -> 19, target unsupported operation at word 19"]
#guard Report.issues l (r.set 19 0) ps 16 == ["19 -> 19, target decode failed at word 19"]
#guard Report.issues l r [(19,19)] 0 == ["19 -> 19, source budget exhausted at word 19"]
#guard Report.issues l r [(19,19),(19,20)] 16 == ["duplicate source boundary"]

theorem reverse : Valid r l (ps.map Prod.swap) := by align_blocks 16

theorem duplicate : ¬ Valid l r [(19,19),(19,20)] :=
  fun h => (by decide +kernel : ¬ ([19,19] : List Nat).Nodup) h.1

theorem incomplete :
    pending l r [(19,19)] 0 = [(19,19,.sourceIncomplete)] ∧
    pending l (r.set 19 0xd61f0000) [(19,19),(10,10)] 16 =
      [(19,19,.targetIncomplete),(10,10,.sourceIncomplete)] ∧
    returns FareLoop.Trail.reader.words FareLoop.Trail.reader.words [(0,0)] = false := by
  decide +kernel

def e : Env := ⟨0,fun _ => none,12288⟩
def s : State :=
  ⟨fun i => if i = 9 then 8192 else if i = 10 then 2 else 7,
   fun _ => ⟨0,0,0,0⟩,⟨false,false⟩,none⟩

-- The two inputs cancel. Preserve the first write and advance by two.
def done : Post := fun j t w => j = 10 ∧ w = [(8192,7)] ∧ t.r 6 = 2

theorem missing :
    ¬ subgraph l (r.set 22 0xd503201f) ps 19 19 16 ∧
    ¬ subgraph l (r.set 19 0x2a0903e6) ps 19 19 16 ∧
    ¬ subgraph l (r.set 21 0x54000060) ps 19 19 16 := by
  -- NOP for store, copy x9's low half for the count, invert B.NE.
  refine ⟨?_,?_,?_⟩
  all_goals
    unfold subgraph
    conv in tree _ _ _ _ => cbv
    conv in tree _ _ _ _ => cbv
    intro bad
    have claim := bad e s done
    simp [Tree.run,Path.step,Path.change,Path.ordinary,next,exec,Addr.get,
      State.low,State.flags,State.set,Operand.get,s,done] at claim
  simp [Edit.pairW] at claim

#print axioms reverse
#print axioms duplicate
#print axioms incomplete
#print axioms missing
end Motion
