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
-- @ref LLP 0049.017.011#carrying-the-cache-through-every-edge
-- Even a postcondition ignoring the successor distinguishes these
-- changes. The full transfer theorem still checks every successor.
def done : Post := fun _ t w => w = [(8192,7)] ∧ t.r 6 = 2

-- Preserve the branch displacement when the cancel block grows.
def flipped := r.set (toPC+2) ((r[toPC+2]?.getD 0) ^^^ 1)
#guard (match fetch r (toPC+2), fetch flipped (toPC+2) with
  | some (.branch .ne j), some (.branch .eq k) => j == k
  | _,_ => false)

theorem missing :
    ¬ subgraph l (r.set (toPC+3) 0xd503201f) ps fromPC toPC 16 ∧
    ¬ subgraph l (r.set toPC 0x2a0903e6) ps fromPC toPC 16 ∧
    ¬ subgraph l flipped ps fromPC toPC 16 := by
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
  all_goals simp [Edit.pairW] at claim

-- A control-only error. Both stores and the packet can agree
-- while a jump lands on the wrong continuation.
def tailPC := (FirLoop.Trail.writer.location? "both").get (by decide +kernel) + 3
def entryPC := (FirLoop.Trail.Feed.matchAt "test").2
def redirected := r.set tailPC (0x14000000 + ((2^26 + entryPC - tailPC) % 2^26))
#guard fetch r tailPC == some (.jump batch.2)
#guard fetch redirected tailPC == some (.jump entryPC)

def distinct : State := { s with r := fun i => if i = 8 then 8 else s.r i }

theorem wrongExit : ¬ subgraph l redirected ps fromPC toPC 16 := by
  unfold subgraph
  conv in tree _ _ _ _ => cbv
  conv in tree _ _ _ _ => cbv
  intro bad
  have claim := bad e distinct (fun j _ _ => j = batch.2)
  simp [Tree.run,Path.step,Path.change,Path.ordinary,next,exec,Addr.get,
    State.low,State.flags,State.set,Operand.get,distinct,s,X] at claim
  exact (by decide +kernel : entryPC ≠ batch.2) (claim (by decide +kernel))

#print axioms wrongExit

#print axioms reverse
#print axioms duplicate
#print axioms incomplete
#print axioms missing
end Motion
