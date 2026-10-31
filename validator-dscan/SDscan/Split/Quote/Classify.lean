import SDscan.Split.Quote.Mask
import SDscan.Split.Quote.Code

/-! [inferred] Interpret the exact nine-word vector classification block on
arbitrary machine state. The result uses the unaligned memory load directly.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — connect the classifier to ISA execution.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

 theorem setup_constants (s : Arm64.State) :
    (execList setup s).v 1 = splat 34 ∧
    (execList setup s).v 2 = splat 92 ∧
    (execList setup s).v 3 = splat 10 := by
  rw [setup_eq]
  simp +instances [execList, movi_value,
    Arm64.execMemory, Arm64.address, Arm64.writeback, Arm64.State.write,
    Arm64.State.writeX, Arm64.State.writeV, Arm64.Width.bits,
    show (3 : Fin 32).val = 3 from rfl]

 theorem classify_mask (s : Arm64.State)
    (quote : s.v 1 = splat 34) (escape : s.v 2 = splat 92) (lf : s.v 3 = splat 10) :
    (execList classify s).x 0 = mask (s.mem.readLE (s.x 1+s.x 11) 16) := by
  rw [classify_eq]
  simp +instances (maxSteps := 100000) [execList,
    compare_value, shrn_value, Arm64.execVecLogical,
    Arm64.execMemory, Arm64.address, Arm64.writeback, Arm64.lane,
    Arm64.State.readV, Arm64.State.writeV, Arm64.State.readX,
    Arm64.State.writeX, Arm64.State.read, Arm64.State.write,
    Arm64.Width.bits, Arm64.execAdd, Arm64.operand, Arm64.shift,
    add_value, quote, escape, lf, mask, stopVector,
    BitVec.extractLsb'_setWidth_of_le]

 theorem classify_frame (s : Arm64.State) :
    (execList classify s).mem = s.mem ∧
    (execList classify s).flags = s.flags ∧
    (execList classify s).sp = s.sp ∧
    (execList classify s).pc = s.pc+36 ∧
    (∀ r : Fin 31, r ≠ 0 → r ≠ 8 → (execList classify s).x r = s.x r) ∧
    (∀ r : Fin 32, r ≠ 0 → r ≠ 4 → r ≠ 5 → (execList classify s).v r = s.v r) := by
  refine ⟨rfl,rfl,rfl,?_,?_,?_⟩
  · change s.pc+4+4+4+4+4+4+4+4+4 = s.pc+36
    bv_omega
  · intro r h0 h8
    have z : r.val ≠ 0 := fun h => h0 (Fin.ext h)
    have e : r.val ≠ 8 := fun h => h8 (Fin.ext h)
    change (if r.val = 0 then _ else if r.val = 8 then _ else s.x r) = s.x r
    simp only [z,e,ite_false]
  · intro r h0 h4 h5
    have z : r.val ≠ 0 := fun h => h0 (Fin.ext h)
    have f : r.val ≠ 4 := fun h => h4 (Fin.ext h)
    have e : r.val ≠ 5 := fun h => h5 (Fin.ext h)
    change (if r.val = 0 then _ else if r.val = 0 then _ else
      if r.val = 0 then _ else if r.val = 0 then _ else
      if r.val = 5 then _ else if r.val = 4 then _ else
      if r.val = 0 then _ else s.v r) = s.v r
    simp only [z,f,e,ite_false]

#print axioms classify_mask
#print axioms classify_frame
end SDscan.Split.Quote
