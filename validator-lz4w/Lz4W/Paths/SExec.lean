import Lz4W.Paths.SWords
import Lz4W.Paths.SAbstract

/-! [observed] Machine effects of the shortcut's straight segments.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — word-level effects of the measured shortcut.
-/
namespace Lz4W.Paths.S
open Validator Arm64 Machine Split
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

abbrev literalWords : List Nat := [26,27,28,29,30,31]
def literalExec (s : State) : State := execWords literalWords s

def literalMem (s : State) : Mem :=
  s.mem.writeLE (s.x 2) 16 (s.mem.readLE (s.x 0) 16)

@[simp] theorem fin_literal_val (n : Nat) : (OfNat.ofNat n : Fin 31).val = n%31 := rfl

macro "s_effect" : tactic => `(tactic|
  simp [execWords, Machine.execWords, exec_memory_eq, execMemory, execAdd, execLogical, State.read,
    State.write, State.readX, State.writeX, State.readV, State.writeV,
    writeback, address, operand, Width.bits, Size.bytes, shift,
    Lower.add_value, Lower.sub_value, BitVec.add_assoc, BitVec.shiftLeft_zero, Fin.isValue, Fin.instOfNat, Fin.ofNat])

theorem literal_exec_mem (s : State) : (literalExec s).mem = literalMem s := by
  unfold literalExec literalWords literalMem
  s_effect

theorem literal_exec_pc (s : State) : (literalExec s).pc = s.pc + 24 := by
  unfold literalExec literalWords
  s_effect

theorem literal_exec_regs (s : State) :
    (literalExec s).x 0 = s.x 0 + s.x 7 + 2 ∧
    (literalExec s).x 2 = s.x 2 + s.x 7 ∧
    (literalExec s).x 8 = ((literalMem s).readLE (s.x 0 + s.x 7) 2).setWidth 64 ∧
    (literalExec s).x 12 = s.x 2 + s.x 7 - s.x 4 ∧
    (∀ r : Fin 31, r ≠ 0 → r ≠ 2 → r ≠ 8 → r ≠ 12 →
      (literalExec s).x r = s.x r) := by
  refine ⟨?_, ?_, ?_, ?_, ?_⟩
  · unfold literalExec literalWords; s_effect <;> rfl
  · unfold literalExec literalWords; s_effect <;> rfl
  · unfold literalExec literalWords literalMem; s_effect <;> rfl
  · unfold literalExec literalWords
    s_effect
    intro hn
    exact False.elim (hn rfl)
  · intro r h0 h2 h8 h12
    have hr0 : r.val ≠ 0 := fun he => h0 (Fin.ext he)
    have hr2 : r.val ≠ 2 := fun he => h2 (Fin.ext he)
    have hr8 : r.val ≠ 8 := fun he => h8 (Fin.ext he)
    have hr12 : r.val ≠ 12 := fun he => h12 (Fin.ext he)
    unfold literalExec literalWords
    s_effect
    simp_all

end Lz4W.Paths.S
