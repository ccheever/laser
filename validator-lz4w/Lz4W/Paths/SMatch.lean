import Lz4W.Paths.SExec
import Lz4W.Paths.SData

/-! [observed] Sequential 8+8+2 machine transfers and their confined accesses.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — sequential 8+8+2 transfers at offsets 8-17.
-/
namespace Lz4W.Paths.S
open Validator Arm64 Machine Split
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 3000000
set_option linter.unusedSimpArgs false

abbrev matchWords : List Nat := [44,45,46,47,48,49,50,51]
def matchExec (s : State) : State := execWords matchWords s

theorem match_mem (s : State) (dst : Addr) (n off : Nat)
    (h2 : s.x 2 = ptr dst n) (h9 : s.x 9 = ptr dst (n-off)) :
    (matchExec s).mem = matchMem18 s.mem dst n off := by
  unfold matchExec matchWords matchMem18
  s_effect
  simp only [h2, h9, ← ptr_ptr]
  rfl

theorem match_pc (s : State) : (matchExec s).pc = s.pc + 0xffffffffffffff9c := by
  unfold matchExec matchWords
  s_effect

theorem match_regs (s : State) : (matchExec s).x 2 = s.x 10 ∧
    (∀ r : Fin 31, r ≠ 2 → r ≠ 12 → r ≠ 13 → (matchExec s).x r = s.x r) := by
  constructor
  · unfold matchExec matchWords
    s_effect
  · intro r h2 h12 h13
    have hr2 : r.val ≠ 2 := fun he => h2 (Fin.ext he)
    have hr12 : r.val ≠ 12 := fun he => h12 (Fin.ext he)
    have hr13 : r.val ≠ 13 := fun he => h13 (Fin.ext he)
    unfold matchExec matchWords
    s_effect
    simp_all

theorem match_segment (c : Context) (s : State) (n off : Nat)
    (hp : Placed c.base s.mem) (loc : s.pc = pc c 44)
    (h2 : s.x 2 = ptr c.args.dst n) (h9 : s.x 9 = ptr c.args.dst (n-off))
    (hc : n+18 ≤ c.args.cap) : Segment c s (matchExec s) 8 := by
  apply words_segment c matchWords s hp
  change WordsSafe c [44,45,46,47,48,49,50,51] s
  simp only [WordsSafe, Machine.WordsSafe, and_assoc]
  refine ⟨by decide, loc, ?_, by decide, ?_, ?_, by decide, ?_, ?_,
    by decide, ?_, ?_, by decide, ?_, ?_, by decide, ?_, ?_,
    by decide, ?_, ?_, by decide, ?_, ?_, trivial⟩
  · apply access_memory_dst c.args _ true .x 12 9 (.offset 0) (n-off)
    · simpa [address, State.readX] using h9
    · exact c.contract.dstNoWrap
    · change n-off+8 ≤ c.args.cap; omega
  · s_effect; rw [loc]; simp [pc, ptr, BitVec.add_assoc]
  · apply access_memory_dst c.args _ false .x 12 2 (.offset 0) n
    · s_effect; exact h2
    · exact c.contract.dstNoWrap
    · change n+8 ≤ c.args.cap; omega
  · s_effect; rw [loc]; simp [pc, ptr, BitVec.add_assoc]
  · apply access_memory_dst c.args _ true .x 13 9 (.offset 8) (n-off+8)
    · s_effect
      rw [h9]
      exact ptr_ptr c.args.dst (n-off) 8
    · exact c.contract.dstNoWrap
    · change n-off+8+8 ≤ c.args.cap; omega
  · s_effect; rw [loc]; simp [pc, ptr, BitVec.add_assoc]
  · apply access_memory_dst c.args _ false .x 13 2 (.offset 8) (n+8)
    · s_effect
      rw [h2]
      exact ptr_ptr c.args.dst n 8
    · exact c.contract.dstNoWrap
    · change n+8+8 ≤ c.args.cap; omega
  · s_effect; rw [loc]; simp [pc, ptr, BitVec.add_assoc]
  · apply access_memory_dst c.args _ true .h 12 9 (.offset 16) (n-off+16)
    · s_effect
      rw [h9]
      exact ptr_ptr c.args.dst (n-off) 16
    · exact c.contract.dstNoWrap
    · change n-off+16+2 ≤ c.args.cap; omega
  · s_effect; rw [loc]; simp [pc, ptr, BitVec.add_assoc]
  · apply access_memory_dst c.args _ false .h 12 2 (.offset 16) (n+16)
    · s_effect
      rw [h2]
      exact ptr_ptr c.args.dst n 16
    · exact c.contract.dstNoWrap
    · change n+16+2 ≤ c.args.cap; omega
  · s_effect; rw [loc]; simp [pc, ptr, BitVec.add_assoc]
  · exact access_none rfl
  · s_effect; rw [loc]; simp [pc, ptr, BitVec.add_assoc]
  · exact access_none rfl

end Lz4W.Paths.S
