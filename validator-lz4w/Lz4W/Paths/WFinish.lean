import Lz4W.Paths.WLoop

/-! [observed] Wide-copy departure restores x2 to the logical end and tests
input availability before entering the next token or refused checkpoint.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — logical cursor restoration.
-/
namespace Lz4W.Paths.W
open Validator Arm64 Machine Split
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
attribute [local simp] fin0 fin1 fin2 fin3 fin4 fin5 fin6 fin7 fin8 fin9 fin10 fin12 fin16 fin17

def finishCopy (s : State) : State := execs [151,231,232,233] s

theorem finishCopy_properties (c : Context) (s : State) (pos : Nat)
    (hpc : s.pc = pc c 151) (h0 : s.x 0 = ptr c.args.src pos)
    (h1 : s.x 1 = ptr c.args.src c.args.n) (hb : pos ≤ c.args.n) :
    Trace c [151,231,232,233] s ∧
    (finishCopy s).pc = (if pos < c.args.n then pc c 19 else pc c 234) ∧
    (finishCopy s).mem = s.mem ∧ (finishCopy s).x 2 = s.x 10 ∧
    (∀ r : Fin 31, r.val ≠ 2 → (finishCopy s).x r = s.x r) := by
  have nw := c.contract.srcNoWrap
  unfold NoWrap at nw
  have compare : condition (addWithCarry (s.x 0) (~~~s.x 1) true).2 (3#4) = decide (pos < c.args.n) := by
    have hlo := condition_lo (s.x 0) (s.x 1)
    simp only [BitVec.ofNat_eq_ofNat] at hlo
    rw [hlo, h0, h1, ptr_toNat _ _ (by omega), ptr_toNat _ _ nw]
    simp only [Nat.add_lt_add_iff_left]
  refine ⟨?_, ?_, ?_, ?_, ?_⟩
  · simp [Trace, Machine.WordsSafe, and_assoc, words, code, AccessSafe, accesses, State.writeX, hpc,
      pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
  · simp [finishCopy, execs, Machine.execWords, State.writeX, hpc,
      pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
    by_cases more : pos < c.args.n <;>
      simp [more, BitVec.sub_eq_add_neg, BitVec.add_assoc, ← BitVec.ofNat_add]
    all_goals simp_all
  · simp [finishCopy, execs, Machine.execWords]
  · simp [finishCopy, execs, Machine.execWords, State.writeX]
  · intro r hr
    simp [finishCopy, execs, Machine.execWords, State.writeX, hr]

theorem finishCopy_segment (c : Context) (s : State) (hp : Placed c.base s.mem) (pos : Nat)
    (hpc : s.pc = pc c 151) (h0 : s.x 0 = ptr c.args.src pos)
    (h1 : s.x 1 = ptr c.args.src c.args.n) (hb : pos ≤ c.args.n) :
    Segment c s (finishCopy s) 4 :=
  trace_segment c _ s hp (finishCopy_properties c s pos hpc h0 h1 hb).1

theorem resume_head_at_end (src : ByteArray) (cap pos : Nat) (out : ByteArray)
    (lastMatch : Option Nat) (hp : src.size ≤ pos) :
    Abstract.resume src cap (Abstract.head pos out lastMatch) = none := by
  rw [Abstract.resume_head, Abstract.loop]
  simp [Abstract.turn, Abstract.head, Abstract.step, Abstract.walk, Nat.not_lt.mpr hp]

#print axioms finishCopy_properties
#print axioms finishCopy_segment
#print axioms resume_head_at_end
end Lz4W.Paths.W
