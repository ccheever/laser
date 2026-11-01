import Lz4W.Paths.WPrepare

/-! [observed] Each loop iteration establishes the first transfer before the
second load. This order covers the overlapping distances 16 through 31.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — sequential wide transfers.
-/
namespace Lz4W.Paths.W
open Validator Arm64 Machine Split
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

attribute [local simp] fin0 fin1 fin2 fin3 fin4 fin5 fin6 fin7 fin8 fin9 fin10 fin12 fin16 fin17

def iteration (s : State) : State := execs [149,150] (qcopy 1 (qcopy 0 s))

theorem iteration_properties (c : Context) (history : ByteArray) (distance length done : Nat)
    (s : State) (hp : Placed c.base s.mem) (hpc : s.pc = pc c 145)
    (hd : 16 ≤ distance) (hh : distance ≤ history.size) (remaining : done < length)
    (capacity : history.size + length + 32 ≤ c.args.cap)
    (h2 : s.x 2 = ptr c.args.dst (history.size + done))
    (h9 : s.x 9 = ptr c.args.dst (history.size + done - distance))
    (h10 : s.x 10 = ptr c.args.dst (history.size + length))
    (hb : bytes s.mem c.args.dst (history.size + done) = output history distance done) :
    Segment c s (iteration s) 6 ∧
    (iteration s).pc = (if done + 32 < length then pc c 145 else pc c 151) ∧
    (iteration s).x 2 = ptr c.args.dst (history.size + (done+32)) ∧
    (iteration s).x 9 = ptr c.args.dst (history.size + (done+32) - distance) ∧
    (∀ r : Fin 31, r.val ≠ 2 → r.val ≠ 9 → (iteration s).x r = s.x r) ∧
    bytes (iteration s).mem c.args.dst (history.size + (done+32)) = output history distance (done+32) := by
  have nw := c.contract.dstNoWrap
  unfold NoWrap at nw
  let u := qcopy 0 s
  let v := qcopy 1 u
  have first : Segment c s u 2 := qcopy_segment c s hp 145 0 (by decide) (by decide) hpc
    (history.size+done-distance) (history.size+done) h9 h2 (by omega) (by omega)
  have u2 : u.x 2 = ptr c.args.dst (history.size + (done+16)) := by
    simp [u, qcopy_x, h2, ptr, BitVec.ofNat_add, BitVec.add_assoc]
  have u9 : u.x 9 = ptr c.args.dst (history.size + (done+16) - distance) := by
    simp only [u, qcopy_x, h9]
    change ptr (ptr c.args.dst (history.size+done-distance)) 16 = _
    rw [ptr_ptr]
    congr 1
    omega
  have upc : u.pc = pc c 147 := by
    simp [u, qcopy_pc, hpc, pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
  have ubytes : bytes u.mem c.args.dst (history.size + (done+16)) = output history distance (done+16) := by
    simpa only [Nat.add_assoc] using qcopy_periodic history distance done s c.args.dst 0
      hd hh (by omega) h2 h9 hb
  have uimage := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint hp first.frame
  have second : Segment c u v 2 := qcopy_segment c u uimage 147 1 (by decide) (by decide) upc
    (history.size+(done+16)-distance) (history.size+(done+16)) u9 u2 (by omega) (by omega)
  have v2 : v.x 2 = ptr c.args.dst (history.size + (done+32)) := by
    simp [v, qcopy_x, u2, ptr, BitVec.ofNat_add, BitVec.add_assoc]
  have v9 : v.x 9 = ptr c.args.dst (history.size + (done+32) - distance) := by
    simp only [v, qcopy_x, u9]
    change ptr (ptr c.args.dst (history.size+(done+16)-distance)) 16 = _
    rw [ptr_ptr]
    congr 1
    omega
  have v10 : v.x 10 = ptr c.args.dst (history.size + length) := by
    simp [v, u, qcopy_x, h10]
  have vpc : v.pc = pc c 149 := by
    simp [v, qcopy_pc, upc, pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
  have vbytes : bytes v.mem c.args.dst (history.size+(done+32)) = output history distance (done+32) := by
    simpa only [Nat.add_assoc, Nat.reduceAdd] using qcopy_periodic history distance (done+16) u c.args.dst 1
      hd hh (by omega) u2 u9 ubytes
  have compare : condition (addWithCarry (v.x 2) (~~~v.x 10) true).2 3 = decide (done+32 < length) := by
    rw [condition_lo, v2, v10, ptr_toNat _ _ (by omega), ptr_toNat _ _ (by omega)]
    simp only [Nat.add_lt_add_iff_left]
  have tr : Trace c [149,150] v := by
    simp [Trace, Machine.WordsSafe, and_assoc, words, code, AccessSafe, accesses, vpc, pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
  have vimage := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint uimage second.frame
  have last := trace_segment c [149,150] v vimage tr
  have both := segment_trans c s u v 2 2 first second
  refine ⟨segment_trans c s v (iteration s) 4 2 both last, ?_, ?_, ?_, ?_, ?_⟩
  · change (execs [149,150] v).pc = _
    simp only [execs, Machine.execWords, at149, at150]
    rw [compare, vpc]
    by_cases h : done+32 < length <;>
      simp [h, pc, ptr, BitVec.sub_eq_add_neg, BitVec.add_assoc, ← BitVec.ofNat_add]
  · change v.x 2 = _
    exact v2
  · change v.x 9 = _
    exact v9
  · intro r hr2 hr9
    simp [iteration, execs, Machine.execWords, qcopy_x, hr2, hr9]
  · change bytes v.mem _ _ = _
    exact vbytes

/-- [observed] The loop stops at word 151 with at most 31 speculative bytes.
Its six-instruction iterations consume at least one remaining logical byte. -/
theorem wide_loop (c : Context) (history : ByteArray) (distance length done : Nat)
    (s : State) (hp : Placed c.base s.mem) (hpc : s.pc = pc c 145)
    (hd : 16 ≤ distance) (hh : distance ≤ history.size) (remaining : done < length)
    (capacity : history.size + length + 32 ≤ c.args.cap)
    (h2 : s.x 2 = ptr c.args.dst (history.size + done))
    (h9 : s.x 9 = ptr c.args.dst (history.size + done - distance))
    (h10 : s.x 10 = ptr c.args.dst (history.size + length))
    (hb : bytes s.mem c.args.dst (history.size + done) = output history distance done) :
    ∃ physical t k, length ≤ physical ∧ physical < length+32 ∧
      0 < k ∧ k ≤ 6*(length-done) ∧ Segment c s t k ∧ t.pc = pc c 151 ∧
      t.x 2 = ptr c.args.dst (history.size+physical) ∧
      t.x 9 = ptr c.args.dst (history.size+physical-distance) ∧
      (∀ r : Fin 31, r.val ≠ 2 → r.val ≠ 9 → t.x r = s.x r) ∧
      bytes t.mem c.args.dst (history.size+physical) = output history distance physical := by
  obtain ⟨seg, loc, outptr, readptr, keep, hist⟩ :=
    iteration_properties c history distance length done s hp hpc hd hh remaining capacity h2 h9 h10 hb
  by_cases more : done+32 < length
  · have image := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint hp seg.frame
    obtain ⟨physical, t, k, lower, upper, positive, budget, tail, location, dst, src, same, bytes⟩ :=
      wide_loop c history distance length (done+32) (iteration s) image
        (by simpa [more] using loc) hd hh more capacity outptr readptr
        (by rw [keep 10 (by decide) (by decide)]; exact h10) hist
    refine ⟨physical, t, 6+k, lower, upper, by omega, ?_,
      segment_trans c s (iteration s) t 6 k seg tail, location, dst, src, ?_, bytes⟩
    · omega
    · intro r h2 h9
      exact (same r h2 h9).trans (keep r h2 h9)
  · exact ⟨done+32, iteration s, 6, by omega, by omega, by decide, by omega,
      seg, by simpa [more] using loc, outptr, readptr, keep, hist⟩
termination_by length-done

#print axioms iteration_properties
#print axioms wide_loop
end Lz4W.Paths.W
