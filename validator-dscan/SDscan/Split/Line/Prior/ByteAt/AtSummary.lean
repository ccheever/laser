/- [observed] Local adaptation of the concurrent helper lane byte-at proof, 2026-10-31; checked independently in this directory. -/
import SDscan.Split.Line.Prior.ByteAt.AtParts

/-! [inferred] Full byte-at result and return are independent of stale
private homes. The explicit single-byte separation premise is discharged from
the actual caller's source/frame regions by contextual users.
-- @ref LLP 0002.003#34-producers — compose checked helper pieces without evaluating a complete trace.
-/
namespace SDscan.Split.Line.Prior.ByteAt
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 2000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def atInside (s : Arm64.State) : Bool := decide ((atIndex s).toNat < (atCapacity s).toNat)
def atSaved (s : Arm64.State) : Mem := s.mem.writeLE (s.x 6+2808) 8 (s.x 30)

theorem at_summary (s : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64)
    (separate : (atIndex s).toNat < (atCapacity s).toNat →
      ∀ j, j < 8 → atSource s+atIndex s ≠ s.x 6+2808+BitVec.ofNat 64 j) :
    (Lower.execList (atPath (atInside s)) s).x 0 = atResult s ∧
    (Lower.execList (atPath (atInside s)) s).mem =
      (atSaved s).writeLE (s.x 6+2288) 8 (atResult s) ∧
    (Lower.execList (atPath (atInside s)) s).pc = s.x 30 := by
  let head := Lower.execList atHead s
  have fields := at_head_fields s nowrap
  have six : head.x 6 = s.x 6 := by
    exact (fields.1 6).trans (by simp [show (6 : Fin 31).val = 6 from rfl])
  have nine : head.x 9 = atIndex s := by
    exact (fields.1 9).trans (by simp [show (9 : Fin 31).val = 9 from rfl])
  have source := frame_read_2808 s nowrap 2272 (by simp)
  simp only [show (2272 : Nat) ≠ 2808 by decide,↓reduceIte] at source
  have descriptor : atSource head = atSource s := by
    unfold atSource
    rw [six,fields.2.1]
    exact source
  have saved : head.mem = atSaved s := fields.2.1
  have finish (middle : Arm64.State) (m6 : middle.x 6 = s.x 6)
      (memory : middle.mem = atSaved s) (value : middle.x 10 = atResult s) :
      (Lower.execList atTail middle).x 0 = atResult s ∧
      (Lower.execList atTail middle).mem = (atSaved s).writeLE (s.x 6+2288) 8 (atResult s) ∧
      (Lower.execList atTail middle).pc = s.x 30 := by
    have result := at_tail_fields middle (by rw [m6]; exact nowrap)
    refine ⟨result.1.trans value,?_,?_⟩
    · rw [result.2.1,m6,memory,value]
    · rw [result.2.2,m6,memory]
      exact readLE_writeLE s.mem (s.x 6+2808) 8 (s.x 30) (by decide)
  unfold atPath
  rw [Lower.execList_append,Lower.execList_append]
  cases inside : atInside s with
  | false =>
    have outside : ¬ (atIndex s).toNat < (atCapacity s).toNat := by simpa only [atInside,decide_eq_false_iff_not] using inside
    simp only [inside,Bool.false_eq_true,↓reduceIte]
    have middle := at_zero_fields head
    apply finish (Lower.execList atZero head) (middle.2.2.1.trans six) (middle.2.1.trans saved)
    rw [middle.1,atResult,if_neg outside]
  | true =>
    have lower : (atIndex s).toNat < (atCapacity s).toNat := by simpa only [atInside,decide_eq_true_eq] using inside
    simp only [inside,↓reduceIte]
    have middle := at_read_fields head
    apply finish (Lower.execList atRead head) (middle.2.2.1.trans six) (middle.2.1.trans saved)
    rw [middle.1,atResult,if_pos lower,descriptor,nine,saved]
    congr 1
    apply readLE_writeLE_frame
    intro i ib j jb
    have zero : i = 0 := by omega
    subst i
    change atSource s+atIndex s+0#64 ≠ s.x 6+2808+BitVec.ofNat 64 j
    rw [BitVec.add_zero]
    exact separate lower j jb

#print axioms at_summary
end SDscan.Split.Line.Prior.ByteAt
