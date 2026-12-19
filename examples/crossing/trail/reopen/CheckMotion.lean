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

-- @ref LLP 0049.017.011#restoring-room-after-a-pop
-- The same controls apply to either arrangement of pair and pop.
def pair := FirLoop.Trail.Feed.matchAt "pair"
def pop := FirLoop.Trail.Feed.matchAt "pop"
def batch := FirLoop.Trail.Feed.matchAt "batch"
def fromPC := pair.1
def toPC := pair.2

def expected (why : Reason) : List (Nat × Nat × Reason) :=
  let other := if pop.2 < pair.2 then [(batch.1,batch.2,Reason.different)] else []
  other ++ [(fromPC,toPC,why),(pop.1,pop.2,Reason.different)]

#guard decide (pending l r ps 16 = expected .different)
#guard Report.explain l (r.set toPC 0xd61f0000) ps 16 fromPC toPC ==
  s!"target unsupported operation at word {toPC}"
#guard Report.explain l (r.set toPC 0) ps 16 fromPC toPC == s!"target decode failed at word {toPC}"
#guard Report.issues l r [pair] 0 == [s!"{fromPC} -> {toPC}, source budget exhausted at word {fromPC}"]
#guard Report.issues l r [pair,(fromPC,toPC+1)] 16 == ["duplicate source boundary"]

theorem reverse : Valid r l (ps.map Prod.swap) := by align_blocks 16

theorem duplicate : ¬ Valid l r [pair,(fromPC,toPC+1)] :=
  fun h => (by decide +kernel : ¬ ([fromPC,fromPC] : List Nat).Nodup) h.1

theorem incomplete :
    pending l r [pair] 0 = [(fromPC,toPC,.sourceIncomplete)] ∧
    pending l (r.set toPC 0xd61f0000) ps 16 = expected .targetIncomplete ∧
    returns FareLoop.Trail.reader.words FareLoop.Trail.reader.words [(0,0)] = false := by
  decide +kernel

def e : Env := ⟨0,fun _ => none,12288⟩
def s : State :=
  ⟨fun i => if i = 9 then 8192 else if i = 10 then 2 else 7,
   fun _ => ⟨0,0,0,0⟩,⟨false,false⟩,none⟩

-- The two inputs cancel. Preserve the first write and advance by two.
def done : Post := fun j t w => j = 7 ∧ w = [(8192,7)] ∧ t.r 6 = 2

theorem missing :
    ¬ subgraph l (r.set (toPC+3) 0xd503201f) ps fromPC toPC 16 ∧
    ¬ subgraph l (r.set toPC 0x2a0903e6) ps fromPC toPC 16 ∧
    ¬ subgraph l (r.set (toPC+2) 0x54000060) ps fromPC toPC 16 := by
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

#print axioms reverse
#print axioms duplicate
#print axioms incomplete
#print axioms missing
end Motion
