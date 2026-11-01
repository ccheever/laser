import Lz4W.Paths.XTrace

/-! [observed] One extension iteration, including both early refusal edges.
[observed] These symbolic traces retain explicit bit-vector literals; folding
raw flags into the shared constructor keeps the comparison rules in that form.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — the literal and match instruction orders differ.
-/
namespace Lz4W.Paths.X
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def loopWord (mat : Bool) : Nat := if mat then 125 else 53
def readyWord (mat : Bool) : Nat := if mat then 136 else 64

def truncTrace (mat : Bool) : List Nat := if mat then [125,126] else [53,54]
def overTrace (mat : Bool) : List Nat :=
  if mat then [125,126,127,128,129] else [53,54,55,56,57,58]
def byteOverTrace (mat : Bool) : List Nat :=
  if mat then [125,126,127,128,129,130,131,132] else [53,54,55,56,57,58,59,60]
def fullTrace (mat : Bool) : List Nat :=
  if mat then [125,126,127,128,129,130,131,132,133,134,135]
  else [53,54,55,56,57,58,59,60,61,62,63]

structure ExtRegs (c : Context) (mat : Bool) (pos total rem : Nat) (s : State) : Prop where
  location : s.pc = pc c (loopWord mat)
  cursor : s.x 0 = ptr c.args.src pos
  ending : s.x 1 = ptr c.args.src c.args.n
  total : s.x 7 = BitVec.ofNat 64 total
  remaining : s.x 13 = BitVec.ofNat 64 rem
  image : Placed c.base s.mem

/-- [observed] Exhaustion checks branch before the byte load. -/
theorem iteration_truncated (c : Context) (mat : Bool) (total rem : Nat) (s : State)
    (h : ExtRegs c mat c.args.n total rem s) :
    ∃ t, Segment c s t 2 ∧ ExtStable s t ∧ t.pc = pc c 234 := by
  let t := execTrace (truncTrace mat) s
  have ht : TraceOk c (truncTrace mat) s := by
    cases mat <;>
      simp +contextual [-BitVec.ofNat_eq_ofNat, ← Machine.cmpFlags_eq, alu_cmpreg, alu_subreg, alu_addreg, alu_cmpbyte, memory_loadbyte, TraceOk, Machine.WordsSafe, and_assoc, truncTrace, xWords, xInstr, h.location, loopWord,
        h.cursor, h.ending, h.image, exec_cmpreg, Lower.exec_branchCond,
        State.readX, AccessSafe, accesses, pc, ptr, BitVec.add_assoc,
        ← BitVec.ofNat_add] at *
  refine ⟨t, ?_, ?_, ?_⟩
  · cases mat <;> simpa [t, truncTrace] using trace_segment c (truncTrace _) s ht
  · cases mat <;>
      simp +contextual [-BitVec.ofNat_eq_ofNat, ← Machine.cmpFlags_eq, alu_cmpreg, alu_subreg, alu_addreg, alu_cmpbyte, memory_loadbyte, t, truncTrace, execTrace, Machine.execWords, xInstr, ExtStable, State.readX,
        Lower.exec_branchCond]
  · cases mat <;>
      simp +contextual [-BitVec.ofNat_eq_ofNat, ← Machine.cmpFlags_eq, alu_cmpreg, alu_subreg, alu_addreg, alu_cmpbyte, memory_loadbyte, t, truncTrace, execTrace, Machine.execWords, xInstr, Lower.exec_branchCond,
        State.readX, h.cursor, h.ending, h.location, loopWord,
        pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add] at *

/-- [observed] A present source byte is inside the exact input extent. -/
theorem iteration_source_bounds (c : Context) (pos : Nat) (hp : pos < c.args.n) :
    (¬(ptr c.args.src c.args.n).toNat ≤ (ptr c.args.src pos).toNat) ∧
    (∀ j, j < 1 → Contains c.args.src c.args.n (ptr (ptr c.args.src pos) j)) := by
  have hn := c.contract.srcNoWrap
  constructor
  · rw [ptr_toNat _ _ hn, ptr_toNat _ _ (by unfold NoWrap at hn; omega)]
    omega
  · exact contains_range _ _ _ _ hn (by omega)

/-- [observed] An already oversized accumulator refuses without wrapping its sum. -/
theorem iteration_over (c : Context) (mat : Bool) (pos total rem : Nat) (s : State)
    (h : ExtRegs c mat pos total rem s) (hp : pos < c.args.n)
    (htotal : total < 2^64) (hrem : rem < 2^64) (hover : rem < total) :
    ∃ t k, 0 < k ∧ k ≤ 8 ∧ Segment c s t k ∧ ExtStable s t ∧ t.pc = pc c 234 := by
  obtain ⟨hsrc, hsafe⟩ := iteration_source_bounds c pos hp
  simp [ptr, BitVec.toNat_add, BitVec.toNat_ofNat] at hsrc hsafe
  have hsrcNo := Nat.not_le.mpr hsrc
  let t := execTrace (overTrace mat) s
  have ht : TraceOk c (overTrace mat) s := by
    cases mat <;> simp only [overTrace, Bool.false_eq_true, Bool.true_eq, ↓reduceIte] <;>
      simp only [TraceOk, Machine.WordsSafe, and_assoc] <;>
      simp +contextual [-BitVec.ofNat_eq_ofNat, ← Machine.cmpFlags_eq, xWords, xInstr,
        h.location, loopWord, h.cursor, h.ending, h.total, h.remaining, h.image,
        State.readX, State.writeX, AccessSafe, accesses, address, Size.bytes,
        hsrc, hsrcNo, hsafe, BitVec.toNat_ofNat, Nat.mod_eq_of_lt htotal,
        Nat.mod_eq_of_lt hrem, hover, pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
  refine ⟨t, (overTrace mat).length, ?_, ?_, trace_segment c _ _ ht, ?_, ?_⟩
  · cases mat <;> decide
  · cases mat <;> decide
  · cases mat <;> simp only [t, overTrace, Bool.false_eq_true, Bool.true_eq, ↓reduceIte] <;>
      simp only [execTrace, Machine.execWords] <;>
      simp +contextual [-BitVec.ofNat_eq_ofNat, ← Machine.cmpFlags_eq, xInstr, ExtStable,
        State.readX, State.writeX]
  · cases mat <;> simp only [t, overTrace, Bool.false_eq_true, Bool.true_eq, ↓reduceIte] <;>
      simp only [execTrace, Machine.execWords] <;>
      simp +contextual [-BitVec.ofNat_eq_ofNat, ← Machine.cmpFlags_eq, xInstr,
        h.location, loopWord, h.cursor, h.ending, h.total, h.remaining,
        State.readX, State.writeX, hsrc, hsrcNo, BitVec.toNat_ofNat,
        Nat.mod_eq_of_lt htotal, Nat.mod_eq_of_lt hrem, hover,
        pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]

/-- [observed] A byte that exceeds remaining capacity branches before addition. -/
theorem iteration_byte_over (c : Context) (mat : Bool) (pos total rem b : Nat) (s : State)
    (h : ExtRegs c mat pos total rem s) (hp : pos < c.args.n)
    (hrem : rem < 2^64) (hwithin : total ≤ rem) (hover : rem-total < b)
    (hbyte : (s.mem (ptr c.args.src pos)).setWidth 64 = BitVec.ofNat 64 b)
    (hb : b < 256) :
    ∃ t, Segment c s t 8 ∧ ExtStable s t ∧ t.pc = pc c 234 := by
  obtain ⟨hsrc, hsafe⟩ := iteration_source_bounds c pos hp
  simp [ptr, BitVec.toNat_add, BitVec.toNat_ofNat] at hsrc hsafe
  simp only [ptr] at hbyte
  have hsrcNo := Nat.not_le.mpr hsrc
  have htlt : total < 2^64 := by omega
  have hblt : b < 2^64 := by omega
  have hrest : rem-total < 2^64 := by omega
  have hnot : ¬rem < total := by omega
  have hsub := BitVec.ofNat_sub_ofNat_of_le (w := 64) rem total htlt hwithin
  let t := execTrace (byteOverTrace mat) s
  have ht : TraceOk c (byteOverTrace mat) s := by
    cases mat <;> simp only [byteOverTrace, Bool.false_eq_true, Bool.true_eq, ↓reduceIte] <;>
      simp only [TraceOk, Machine.WordsSafe, and_assoc] <;>
      simp +contextual [-BitVec.ofNat_eq_ofNat, ← Machine.cmpFlags_eq, xWords, xInstr,
        h.location, loopWord, h.cursor, h.ending, h.total, h.remaining, h.image,
        State.readX, State.writeX, AccessSafe, accesses, address, Size.bytes,
        hsrc, hsrcNo, hsafe, hbyte, hsub, hnot,
        BitVec.toNat_ofNat, Nat.mod_eq_of_lt htlt, Nat.mod_eq_of_lt hrem,
        Nat.mod_eq_of_lt hblt, Nat.mod_eq_of_lt hrest, hover,
        pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
  refine ⟨t, ?_, ?_, ?_⟩
  · cases mat <;> simpa [t, byteOverTrace] using trace_segment c (byteOverTrace _) s ht
  · cases mat <;> simp only [t, byteOverTrace, Bool.false_eq_true, Bool.true_eq, ↓reduceIte] <;>
      simp only [execTrace, Machine.execWords] <;>
      simp +contextual [-BitVec.ofNat_eq_ofNat, ← Machine.cmpFlags_eq, xInstr, ExtStable, State.readX, State.writeX]
  · cases mat <;> simp only [t, byteOverTrace, Bool.false_eq_true, Bool.true_eq, ↓reduceIte] <;>
      simp only [execTrace, Machine.execWords] <;>
      simp +contextual [-BitVec.ofNat_eq_ofNat, ← Machine.cmpFlags_eq, xInstr,
        h.location, loopWord, h.cursor, h.ending, h.total, h.remaining,
        State.readX, State.writeX, hsrc, hsrcNo, hbyte, hsub, hnot,
        BitVec.toNat_ofNat, Nat.mod_eq_of_lt htlt, Nat.mod_eq_of_lt hrem,
        Nat.mod_eq_of_lt hblt, Nat.mod_eq_of_lt hrest, hover,
        pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]

/-- [observed] Every in-capacity extension byte takes eleven actual instructions. -/
theorem iteration_full (c : Context) (mat : Bool) (pos total rem b : Nat) (s : State)
    (h : ExtRegs c mat pos total rem s) (hp : pos < c.args.n)
    (hrem : rem < 2^64) (hwithin : total+b ≤ rem)
    (hbyte : (s.mem (ptr c.args.src pos)).setWidth 64 = BitVec.ofNat 64 b)
    (hb : b < 256) :
    ∃ t, Segment c s t 11 ∧ ExtStable s t ∧
      t.x 0 = ptr c.args.src (pos+1) ∧ t.x 7 = BitVec.ofNat 64 (total+b) ∧
      t.x 13 = BitVec.ofNat 64 rem ∧
      t.pc = if b = 255 then pc c (loopWord mat) else pc c (readyWord mat) := by
  obtain ⟨hsrc, hsafe⟩ := iteration_source_bounds c pos hp
  simp [ptr, BitVec.toNat_add, BitVec.toNat_ofNat] at hsrc hsafe
  simp only [ptr] at hbyte
  have hsrcNo := Nat.not_le.mpr hsrc
  have htlt : total < 2^64 := by omega
  have hblt : b < 2^64 := by omega
  have hrest : rem-total < 2^64 := by omega
  have hnot : ¬rem < total := by omega
  have hnbyte : ¬rem-total < b := by omega
  have hsub := BitVec.ofNat_sub_ofNat_of_le (w := 64) rem total htlt (by omega)
  let t := execTrace (fullTrace mat) s
  have ht : TraceOk c (fullTrace mat) s := by
    cases mat <;> simp only [fullTrace, Bool.false_eq_true, Bool.true_eq, ↓reduceIte] <;>
      simp only [TraceOk, Machine.WordsSafe, and_assoc] <;>
      simp +contextual [-BitVec.ofNat_eq_ofNat, ← Machine.cmpFlags_eq, xWords, xInstr,
        h.location, loopWord, h.cursor, h.ending, h.total, h.remaining, h.image,
        State.readX, State.writeX, AccessSafe, accesses, address, Size.bytes,
        hsrc, hsrcNo, hsafe, hbyte, hsub, hnot, hnbyte,
        BitVec.toNat_ofNat, Nat.mod_eq_of_lt htlt, Nat.mod_eq_of_lt hrem,
        Nat.mod_eq_of_lt hblt, Nat.mod_eq_of_lt hrest,
        pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
  refine ⟨t, ?_, ?_, ?_, ?_, ?_, ?_⟩
  · cases mat <;> simpa [t, fullTrace] using trace_segment c (fullTrace _) s ht
  · cases mat <;> simp only [t, fullTrace, Bool.false_eq_true, Bool.true_eq, ↓reduceIte] <;>
      simp only [execTrace, Machine.execWords] <;>
      simp +contextual [-BitVec.ofNat_eq_ofNat, ← Machine.cmpFlags_eq, xInstr, ExtStable, State.readX, State.writeX]
  · cases mat <;> simp only [t, fullTrace, Bool.false_eq_true, Bool.true_eq, ↓reduceIte] <;>
      simp only [execTrace, Machine.execWords] <;>
      simp [-BitVec.ofNat_eq_ofNat, ← Machine.cmpFlags_eq, xInstr, State.readX, State.writeX, h.cursor,
        ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
  · cases mat <;> simp only [t, fullTrace, Bool.false_eq_true, Bool.true_eq, ↓reduceIte] <;>
      simp only [execTrace, Machine.execWords] <;>
      simp [-BitVec.ofNat_eq_ofNat, ← Machine.cmpFlags_eq, xInstr, State.readX, State.writeX, h.total, h.cursor,
        hbyte, ptr, ← BitVec.ofNat_add]
  · cases mat <;> simp only [t, fullTrace, Bool.false_eq_true, Bool.true_eq, ↓reduceIte] <;>
      simp only [execTrace, Machine.execWords] <;>
      simp [-BitVec.ofNat_eq_ofNat, ← Machine.cmpFlags_eq, xInstr, State.readX, State.writeX, h.remaining]
  · cases mat <;> simp only [t, fullTrace, Bool.false_eq_true, Bool.true_eq, ↓reduceIte] <;>
      simp only [execTrace, Machine.execWords] <;>
      simp [-BitVec.ofNat_eq_ofNat, ← Machine.cmpFlags_eq, xInstr,
        h.location, loopWord, readyWord, h.cursor, h.ending, h.total, h.remaining,
        State.readX, State.writeX, hsrc, hsrcNo, hbyte, hsub, hnot, hnbyte, byte_eq_255 b hb,
        BitVec.toNat_ofNat, Nat.mod_eq_of_lt htlt, Nat.mod_eq_of_lt hrem,
        Nat.mod_eq_of_lt hblt, Nat.mod_eq_of_lt hrest,
        pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]

end Lz4W.Paths.X
