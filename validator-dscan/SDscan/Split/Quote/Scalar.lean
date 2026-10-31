import SDscan.Split.Quote.Code
import SShape.Split.Memory.Classifiers

/-! [inferred] The scalar one-byte prefix and ordinary-byte backedge are
interpreted on arbitrary state. They include LF in the ordinary-byte case.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain the exact scalar delimiter dispatch.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower
open SShape.Split.Memory.Classifiers
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

abbrev quoteFlags := SShape.Split.Memory.Classifiers.flags

def sourcePointer (s : Arm64.State) : Addr := s.mem.readLE (s.x 6+0x47c8) 8
def sourceByte (s : Arm64.State) : Addr := (s.mem (sourcePointer s+s.x 11)).setWidth 64

theorem read_byte (m : Mem) (a : Addr) :
    (m.readLE a 1).setWidth 64 = (m a).setWidth 64 := by
  change ((0#0 ++ m a).setWidth 64) = (m a).setWidth 64
  exact congrArg (BitVec.setWidth 64) (BitVec.zero_width_append 0#0 (m a))

def afterOne (s : Arm64.State) : Arm64.State :=
  let cursor := s.x 11+1
  let t := ((((s.writeX 1 (sourcePointer s)).writeX 4 (sourceByte s)).writeX 22 (sourceByte s)).writeX 0 cursor).writeX 11 cursor
  {t with flags := quoteFlags (sourceByte s) 34, pc := s.pc+32}

 theorem scalar_one_eq (s : Arm64.State) (guard : s.x 11 < s.x 9) :
    execList one s = afterOne s := by
  have ge : (s.x 9).ule (s.x 11) = false := by
    simp [BitVec.ule_eq_decide, BitVec.le_def, BitVec.lt_def] at guard ⊢
    omega
  simp +instances [one, scalarPath, scalar, regions, execList,
    exec_sub, SShape.Split.Memory.Classifiers.exec_add, stackOperand, condition2, ge,
    Arm64.execMemory, Arm64.execLogical, Arm64.address, Arm64.extend,
    Arm64.writeback, Arm64.Size.bytes, Arm64.State.read, Arm64.State.readX,
    Arm64.State.write, Arm64.Width.bits, Arm64.operand, Arm64.shift,
    Arm64.State.writeX, afterOne, sourcePointer, sourceByte, quoteFlags,
    read_byte, BitVec.add_assoc]

 theorem scalar_ordinary (s : Arm64.State)
    (notQuote : s.x 4 ≠ 34#64) (notEscape : s.x 22 ≠ 92#64) :
    execList ordinaryTail {s with flags := quoteFlags (s.x 4) 34} =
      {s with flags := quoteFlags (s.x 22) 92,pc := s.pc-32} := by
  simp +instances [ordinaryTail, scalarPath, scalar, regions, execList,
    exec_sub, stackOperand, condition1, notQuote, notEscape,
    Arm64.State.read, Arm64.State.readX, Arm64.State.write,
    Arm64.State.writeX, Arm64.Width.bits, Arm64.operand, Arm64.shift,
    quoteFlags, BitVec.add_assoc, BitVec.ofNat_eq_ofNat]
  bv_omega

def afterOrdinary (s : Arm64.State) : Arm64.State :=
  {afterOne s with flags := quoteFlags (sourceByte s) 92,pc := s.pc}

 theorem scalar_ordinary_eq (s : Arm64.State) (guard : s.x 11 < s.x 9)
    (notQuote : sourceByte s ≠ 34#64) (notEscape : sourceByte s ≠ 92#64) :
    execList (one++ordinaryTail) s = afterOrdinary s := by
  rw [execList_append,scalar_one_eq s guard]
  have byte : (afterOne s).x 4 = sourceByte s := rfl
  have remembered : (afterOne s).x 22 = sourceByte s := rfl
  have ready : afterOne s = {afterOne s with flags := quoteFlags ((afterOne s).x 4) 34} := by
    rw [byte]
    rfl
  have result := scalar_ordinary (afterOne s) (by rw [byte]; exact notQuote)
    (by rw [remembered]; exact notEscape)
  rw [←ready] at result
  rw [result]
  rw [remembered]
  change {afterOne s with flags := quoteFlags (sourceByte s) 92,pc := (s.pc+32)-32} = _
  rw [BitVec.add_sub_cancel]
  rfl

#print axioms scalar_ordinary_eq
#print axioms scalar_one_eq
#print axioms scalar_ordinary
end SDscan.Split.Quote
