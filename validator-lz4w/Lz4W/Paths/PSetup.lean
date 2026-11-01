import Lz4W.Paths.PScalar

/-! [inferred] P's capacity and small-offset dispatch words. Scratch flags
and registers at entry remain arbitrary; each guard is derived from the
frozen route's arithmetic premises.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — generic and shortcut small-copy entries.
-/
namespace Lz4W.Paths.P
open Validator Arm64 Machine Split
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000

def headWords : List Nat := [136,137,138,139,140,141,142,143,144]

theorem head_setup (c : Context) (s : State) (start len off : Nat)
    (hp : Placed c.base s.mem) (hpc : s.pc = pc c 136)
    (capacity : c.args.cap ≤ Lz4Spec.maxBytes) (small : off < 16)
    (margin : start + len + 32 ≤ c.args.cap)
    (h2 : s.x 2 = ptr c.args.dst start) (h3 : s.x 3 = ptr c.args.dst c.args.cap)
    (h7 : s.x 7 = BitVec.ofNat 64 len) (h8 : s.x 8 = BitVec.ofNat 64 off) :
    let t := execWords headWords s
    Segment c s t 9 ∧ t.pc = pc c 152 ∧ t.mem = s.mem ∧
      t.x 10 = ptr c.args.dst (start + len) ∧ t.x 2 = s.x 2 ∧
      t.x 9 = s.x 9 ∧ t.x 8 = s.x 8 ∧ Stable s t := by
  have cap64 : c.args.cap < 2^64 := by unfold Lz4Spec.maxBytes at capacity; omega
  have len64 : len < 2^64 := by omega
  have sub1 := ptr_sub_ptr c.args.dst c.args.cap start (by omega)
  have sub2 : BitVec.ofNat 64 (c.args.cap - start) - BitVec.ofNat 64 len =
      BitVec.ofNat 64 (c.args.cap - start - len) :=
    BitVec.ofNat_sub_ofNat_of_le _ _ len64 (by omega)
  simp only [ptr] at sub1
  have lenNat : (BitVec.ofNat 64 len).toNat = len := by simp [Nat.mod_eq_of_lt len64]
  have spaceNat : (BitVec.ofNat 64 (c.args.cap - start)).toNat = c.args.cap - start := by
    simp [Nat.mod_eq_of_lt (show c.args.cap - start < 2^64 by omega)]
  have reserveNat : (BitVec.ofNat 64 (c.args.cap - start - len)).toNat = c.args.cap - start - len := by
    simp [Nat.mod_eq_of_lt (show c.args.cap - start - len < 2^64 by omega)]
  have offNat : (BitVec.ofNat 32 off).toNat = off := by
    simp [Nat.mod_eq_of_lt (show off < 2^32 by omega)]
  have guard1 : condition (Machine.cmpFlags (BitVec.ofNat 64 len) (BitVec.ofNat 64 (c.args.cap - start))) 8 = false := by
    simp only [BitVec.ofNat_eq_ofNat]
    rw [Machine.cmp_hi, lenNat, spaceNat]
    exact decide_eq_false (by omega)
  have guard2 : condition (Machine.cmpFlags (BitVec.ofNat 64 (c.args.cap - start - len)) 32) 3 = false := by
    simp only [BitVec.ofNat_eq_ofNat]
    rw [Machine.cmp_lo, reserveNat]
    exact decide_eq_false (by change ¬_ < 32; omega)
  have guard3 : condition (Machine.cmpFlags ((BitVec.ofNat 64 off).setWidth 32) 16) 3 = true := by
    simp only [BitVec.ofNat_eq_ofNat, BitVec.setWidth_ofNat_of_le (v := 32) (w := 64) (by decide)]
    rw [Machine.cmp_lo32, offNat]
    exact decide_eq_true (by exact small)
  simp only [BitVec.ofNat_eq_ofNat, BitVec.setWidth_ofNat_of_le (v := 32) (w := 64) (by decide)] at guard1 guard2 guard3
  have trace : WordTrace c headWords s := by
    simp +decide [headWords, WordTrace, Machine.WordsSafe, and_assoc, State.writeX, hpc, h2, h3, h7, h8,
      sub1, sub2, guard1, guard2, guard3, AccessSafe,
      pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
  refine ⟨segment_execWords c headWords s hp trace, ?_, ?_, ?_, ?_, ?_, ?_, ?_⟩
  · simp +decide [headWords, execWords, Machine.execWords, State.writeX, hpc, h2, h3, h7, h8,
      sub1, sub2, guard1, guard2, guard3, pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add] <;> omega
  · simp +decide [headWords, execWords, Machine.execWords, State.writeX]
  · simp +decide [headWords, execWords, Machine.execWords, State.writeX, h2, h7,
      ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
  · simp +decide [headWords, execWords, Machine.execWords, State.writeX]
  · simp +decide [headWords, execWords, Machine.execWords, State.writeX]
  · simp +decide [headWords, execWords, Machine.execWords, State.writeX]
  · intro r hr
    have r10 : r.val ≠ 10 := by omega
    have r12 : r.val ≠ 12 := by omega
    simp +decide [headWords, execWords, Machine.execWords, State.writeX, r10, r12]

def smallTestWords : List Nat := [152,153,154,155,156]

theorem small_test (c : Context) (s : State) (start len off : Nat)
    (hp : Placed c.base s.mem) (hpc : s.pc = pc c 152)
    (capacity : c.args.cap ≤ Lz4Spec.maxBytes) (margin : start + len + 16 ≤ c.args.cap)
    (h3 : s.x 3 = ptr c.args.dst c.args.cap) (h10 : s.x 10 = ptr c.args.dst (start + len))
    (h8 : s.x 8 = BitVec.ofNat 64 off) (ho : off < 16) :
    let t := execWords smallTestWords s
    Segment c s t 5 ∧ t.pc = pc c (if 8 ≤ off then 183 else 157) ∧ t.mem = s.mem ∧
      (∀ r : Fin 31, r.val ≠ 12 → t.x r = s.x r) := by
  have cap64 : c.args.cap < 2^64 := by unfold Lz4Spec.maxBytes at capacity; omega
  have sub := ptr_sub_ptr c.args.dst c.args.cap (start + len) (by omega)
  simp only [ptr] at sub
  have reserveNat : (BitVec.ofNat 64 (c.args.cap - (start + len))).toNat = c.args.cap - (start + len) := by
    simp [Nat.mod_eq_of_lt (show c.args.cap - (start + len) < 2^64 by omega)]
  have offNat : (BitVec.ofNat 32 off).toNat = off := by
    simp [Nat.mod_eq_of_lt (show off < 2^32 by omega)]
  have guard : condition (Machine.cmpFlags (BitVec.ofNat 64 (c.args.cap - (start + len))) 16) 3 = false := by
    simp only [BitVec.ofNat_eq_ofNat]
    rw [Machine.cmp_lo, reserveNat]
    exact decide_eq_false (by change ¬_ < 16; omega)
  have offsetGuard : condition (Machine.cmpFlags ((BitVec.ofNat 64 off).setWidth 32) 8) 2 = decide (8 ≤ off) := by
    simp only [BitVec.ofNat_eq_ofNat, BitVec.setWidth_ofNat_of_le (v := 32) (w := 64) (by decide)]
    rw [Machine.cmp_hs32, offNat]
    rfl
  simp only [BitVec.ofNat_eq_ofNat, BitVec.setWidth_ofNat_of_le (v := 32) (w := 64) (by decide)] at guard offsetGuard
  have trace : WordTrace c smallTestWords s := by
    simp +decide [smallTestWords, WordTrace, Machine.WordsSafe, and_assoc, State.writeX, hpc, h3, h10, h8,
      sub, guard, AccessSafe, pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
  refine ⟨segment_execWords c smallTestWords s hp trace, ?_, ?_, ?_⟩
  · by_cases wide : 8 ≤ off <;>
      simp +decide [smallTestWords, execWords, Machine.execWords, State.writeX, hpc, h3, h10, h8,
        sub, guard, offsetGuard, wide, pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add] <;> omega
  · simp +decide [smallTestWords, execWords, Machine.execWords, State.writeX]
  · intro r hr
    simp +decide [smallTestWords, execWords, Machine.execWords, State.writeX, hr]

end Lz4W.Paths.P
