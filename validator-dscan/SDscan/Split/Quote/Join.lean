import SDscan.Split.Quote.Classify
import SDscan.Split.Quote.Scalar

/-! [inferred] The nonzero-mask join deliberately keeps the scalar byte load
and compare. The hit prefix does not rely on the quote predicate or LF absence.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — preserve x4, x22, cursor and flags at the real join.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower
open SShape.Split.Memory.Classifiers
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def joined (s : Arm64.State) (distance : Addr) : Arm64.State :=
  let cursor := s.x 11+distance
  let byte := (s.mem (s.x 1+cursor)).setWidth 64
  let t := (((s.writeX 4 byte).writeX 22 byte).writeX 0 (cursor+1)).writeX 11 (cursor+1)
  {t with flags := quoteFlags byte 34, pc := s.pc+BitVec.ofInt 64 (-2940)}

 theorem hit_join (s : Arm64.State)
    (inside : s.x 11+((s.x 0).reverse.clz >>> 2) < s.x 9) :
    execList hit s = joined s ((s.x 0).reverse.clz >>> 2) := by
  have ge : (s.x 9).ule (s.x 11+((s.x 0).reverse.clz >>> 2)) = false := by
    simp only [BitVec.ule_eq_decide,decide_eq_false_iff_not,BitVec.le_def,BitVec.lt_def] at inside ⊢
    omega
  simp +instances [hit, vectorPath, vector, regions, execList,
    exec_sub, SShape.Split.Memory.Classifiers.exec_add, stackOperand, condition2, ge,
    Arm64.execBit, Arm64.execMemory, Arm64.execLogical, Arm64.address, Arm64.extend,
    Arm64.writeback, Arm64.Size.bytes, Arm64.State.read, Arm64.State.readX,
    Arm64.State.write, Arm64.Width.bits, Arm64.operand, Arm64.shift,
    Arm64.State.writeX, joined, quoteFlags, read_byte,
    BitVec.zero_width_append, BitVec.add_assoc, BitVec.ctz_eq_reverse_clz]

  funext i
  by_cases h11 : i.val = 11 <;> by_cases h0 : i = 0 <;> simp [h11,h0]

#print axioms hit_join
end SDscan.Split.Quote
