import Lz4W.Paths.XIteration

/-! [observed] The frozen cuts initialize the shared extension-loop registers.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — literal word 52 and match words 123–124.
-/
namespace Lz4W.Paths.X
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def entryWord (mat : Bool) : Nat := if mat then 123 else 52
def initialTotal (mat : Bool) : Nat := if mat then 19 else 15
def setupTrace (mat : Bool) : List Nat := if mat then [123,124] else [52]

/-- [observed] Capacity subtraction is proved from the invariant's exact cursors. -/
theorem setup_run (c : Context) (mat : Bool) (pos out : Nat) (s : State)
    (hpc : s.pc = pc c (entryWord mat)) (himage : Placed c.base s.mem)
    (hcur : s.x 0 = ptr c.args.src pos) (hend : s.x 1 = ptr c.args.src c.args.n)
    (hout : s.x 2 = ptr c.args.dst out) (hcap : s.x 3 = ptr c.args.dst c.args.cap)
    (hsize : out ≤ c.args.cap) (hlimit : c.args.cap < 2^64)
    (hlit : mat = false → s.x 7 = 15) :
    ∃ u, Segment c s u (setupTrace mat).length ∧ ExtStable s u ∧
      ExtRegs c mat pos (initialTotal mat) (c.args.cap-out) u := by
  let u := execTrace (setupTrace mat) s
  have ht : TraceOk c (setupTrace mat) s := by
    cases mat <;> simp only [setupTrace, Bool.false_eq_true, Bool.true_eq, ↓reduceIte] <;>
      simp only [TraceOk, Machine.WordsSafe, and_assoc] <;>
      simp [-BitVec.ofNat_eq_ofNat, xWords, xInstr, hpc, entryWord, himage,
        execMoveWide, State.write, Width.bits, State.writeX, AccessSafe, accesses,
        pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
  have hstable : ExtStable s u := by
    cases mat <;> simp only [u, setupTrace, Bool.false_eq_true, Bool.true_eq, ↓reduceIte] <;>
      simp only [execTrace, Machine.execWords] <;>
      simp +contextual [-BitVec.ofNat_eq_ofNat, xInstr, ExtStable, execMoveWide,
        State.write, Width.bits, State.writeX, State.readX]
  have hsub := ptr_sub_ptr c.args.dst c.args.cap out hsize
  refine ⟨u, trace_segment c _ s ht, hstable, ?_⟩
  constructor
  · cases mat <;> simp only [u, setupTrace, Bool.false_eq_true, Bool.true_eq, ↓reduceIte] <;>
      simp only [execTrace, Machine.execWords] <;>
      simp [-BitVec.ofNat_eq_ofNat, xInstr, execMoveWide, State.write, Width.bits,
        State.writeX, hpc, entryWord, loopWord, pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
  · cases mat <;> simp only [u, setupTrace, Bool.false_eq_true, Bool.true_eq, ↓reduceIte] <;>
      simp only [execTrace, Machine.execWords] <;>
      simp [-BitVec.ofNat_eq_ofNat, xInstr, execMoveWide, State.write, Width.bits,
        State.writeX, hcur]
  · exact (hstable.2 1 (by decide) (by decide) (by decide) (by decide) (by decide)).trans hend
  · cases mat <;> simp only [u, setupTrace, Bool.false_eq_true, Bool.true_eq, ↓reduceIte] <;>
      simp only [execTrace, Machine.execWords] <;>
      simp [-BitVec.ofNat_eq_ofNat, xInstr, execMoveWide, State.write, Width.bits,
        State.writeX, initialTotal, hlit]
  · cases mat <;> simp only [u, setupTrace, Bool.false_eq_true, Bool.true_eq, ↓reduceIte] <;>
      simp only [execTrace, Machine.execWords] <;>
      simpa [-BitVec.ofNat_eq_ofNat, xInstr, execMoveWide, State.write, Width.bits,
        State.writeX, State.readX, hout, hcap] using hsub
  · rw [hstable.1]
    exact himage

end Lz4W.Paths.X
