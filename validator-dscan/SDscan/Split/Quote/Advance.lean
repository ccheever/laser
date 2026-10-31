import SDscan.Split.Quote.Join

/-! [inferred] The zero-mask path advances by sixteen and tests the logical
limit before another load. Exhaustion may leave a different dead cursor.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — account for each exact backedge and exhaustion branch.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower
open SShape.Split.Memory.Classifiers
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

 theorem zero_advance (s : Arm64.State) (zero : s.x 0 = 0#64) :
    execList advance s =
      {s.writeX 11 (s.x 11+16) with
        flags := quoteFlags (s.x 11+16) (s.x 9),
        pc := if (s.x 11+16) < s.x 9 then s.pc-36 else s.pc+16} := by
  simp +instances [advance, vectorPath, vector, regions, execList,
    exec_sub, SShape.Split.Memory.Classifiers.exec_add, stackOperand, condition3, zero,
    Arm64.State.read, Arm64.State.readX, Arm64.State.write,
    Arm64.State.writeX, Arm64.Width.bits, Arm64.operand, Arm64.shift,
    quoteFlags, BitVec.add_assoc, BitVec.ule_eq_decide, BitVec.le_def, BitVec.lt_def]
  split <;> bv_omega

 theorem guard_exhausted (s : Arm64.State) (done : s.x 9 ≤ s.x 11) :
    execList (vectorPath [4392,4393]) s =
      {s with flags := quoteFlags (s.x 11) (s.x 9), pc := s.pc-2692} := by
  have ge : (s.x 9).ule (s.x 11) = true := by
    simpa only [BitVec.ule_eq_decide,decide_eq_true_eq,BitVec.le_def] using done
  simp +instances [vectorPath, vector, regions, execList,
    exec_sub, stackOperand, condition2, ge,
    Arm64.State.read, Arm64.State.readX, Arm64.State.write,
    Arm64.State.writeX, Arm64.Width.bits, Arm64.operand, Arm64.shift,
    quoteFlags, BitVec.add_assoc]
  bv_omega

#print axioms zero_advance
#print axioms guard_exhausted
end SDscan.Split.Quote
