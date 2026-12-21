-- @ref LLP 0049.017.014#chunk-contracts
import HandoffRun

namespace Handoff
open Arm Arm.Graph O2.ISA InPlace ReaderISA ReaderISA.Sample LaserP.Settlement
set_option maxHeartbeats 3600000
set_option maxRecDepth 18000

-- Both successful reads must return the specified non-sentinel
-- payload. A stale request at the same index intervenes.
def TwoReads (t : S) (i : I) (value : U) :=
  let d := rows 1
  value ≠ miss ∧ ∀ cpu prog, ∃ u v w,
    Turn d t (viewAt t 1) (uv (seed+1)) i value cpu prog u ∧
    Turn d t u.mem (uv seed) i miss u prog v ∧
    Turn d t v.mem (uv (seed+1)) i value v prog w ∧
    u.mem.read64 d.out = w.mem.read64 d.out ∧ v.mem.read64 d.out = miss

def result (t : S) := snap demo t (rows 1).x (rows 1).y

theorem twice {t : S} (reads : Reads _ demo t (result t))
    {i : I} {v : U} (ok : v ≠ miss) (hit : ∀ m, expected (rows 1) (result t) m i = v) :
    TwoReads t i v := by
  unfold TwoReads
  intro d
  refine ⟨ok,?_⟩
  intro cpu prog
  let map : Places := fun j => if j = 0 then place d else ⟨8192,12288,1⟩
  obtain ⟨u,r,w,a,b,c,e⟩ := equalReads reads (result t) (map:=map) rfl i i cpu prog
  rw [show (Trial.plan Instance.q.p [0]).pcs.length = 1 from rfl,hit] at a c
  exact ⟨u,r,w,a,b,c,e⟩

-- The bit for register 255 is live on entry and dead across
-- this instruction. Read its word in the two 32-byte regions.
theorem bothRegions : ∃ t,
    Observation.Returned (Trial.plan Instance.q.p [0]) (Trial.entry Instance.q.p [0] none)
      t (rows 1).x (rows 1).y ∧ TwoReads t 7 2147483648 ∧ TwoReads t 15 0 := by
  obtain ⟨t,out,_,_,reads⟩ := highBit
  refine ⟨t,out,?_⟩
  obtain ⟨_,_,_,u,_,_,mem,_,_,_,valid,_⟩ := out
  have one := Observe.isolate Instance.answer [Instance.q.p] [] Instance.q.p Instance.q.pcs
    Instance.valid.cv (Observe.sound _ _ _ Instance.accepted)
  have data := Observe.uniqueBytes valid one
  change Graph.bytes u (rows 1).x (rows 1).y 1 = Instance.answer.extract 64 128 at data
  have same : Graph.bytes t (rows 1).x (rows 1).y 1 = Instance.answer.extract 64 128 := by
    rw [← data]
    unfold Graph.bytes byteOf
    rw [mem]
  have pair : (result t).pair = Receipt.pack (Publication.splitPair 1 (Instance.answer.extract 64 128)) := by
    rw [← same]
    rfl
  refine ⟨twice reads (by decide) ?_,twice reads (by decide) ?_⟩
  all_goals
    intro m
    rw [expected,unpack pair]
    rfl

theorem changedView {n : Nat} {t z : S} {i : Nat} (size : n ≤ 2^23)
    (hi : i < 32*n) (changed : byteOf z (rows n).y i ≠ byteOf t (rows n).y i) :
    viewAt z n ≠ viewAt t n := by
  intro eq
  have hz := (Handoff.ready z size).second.data i hi
  rw [eq] at hz
  exact changed (hz.symm.trans ((Handoff.ready t size).second.data i hi))

theorem firstAcross : viewAt ⟨fun _ => 0, fun p => if p = (rows 1).y then 1 else 0⟩ 1 ≠
    viewAt ⟨fun _ => 0, fun _ => 0⟩ 1 :=
  changedView (i:=0) (by decide) (by decide) (by decide)

#print axioms changedView
#print axioms firstAcross
#print axioms twice
#print axioms bothRegions
end Handoff
