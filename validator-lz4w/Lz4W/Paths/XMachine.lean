import Lz4W.Paths.XSemantic
import Validator.Lower.Conditions

/-! [observed] Scalar and pointer helpers added locally for slice X.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — exact extension instructions.
-/
namespace Lz4W.Paths.X
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

@[simp] theorem alu_subreg (s : State) (rd rn rm : Reg) :
    execAdd s .x64 true false rd rn (.shifted rm .lsl 0) =
      s.writeX rd (s.readX rn - s.readX rm) := by
  simp [execAdd, State.read, State.write, operand, shift, Width.bits, Lower.sub_value]

@[simp] theorem alu_addreg (s : State) (rd rn rm : Reg) :
    execAdd s .x64 false false rd rn (.shifted rm .lsl 0) =
      s.writeX rd (s.readX rn + s.readX rm) := by
  simp [execAdd, State.read, State.write, operand, shift, Width.bits, Lower.add_value]

@[simp] theorem alu_cmpreg (s : State) (rn rm : Reg) :
    execAdd s .x64 true true (31#5) rn (.shifted rm .lsl 0) =
      {s with flags := (addWithCarry (s.readX rn) (~~~(s.readX rm)) true).2} := by
  simp [execAdd, State.read, State.write, operand, shift, Width.bits, State.writeX]

@[simp] theorem alu_cmpbyte (s : State) :
    execAdd s .w32 true true (31#5) (12#5) (.imm (255#64)) =
      {s with flags := (addWithCarry ((s.x 12).setWidth 32) (~~~(255#32)) true).2} := by
  simp [execAdd, State.read, State.write, operand, Width.bits, State.writeX, State.readX]

@[simp] theorem memory_loadbyte (s : State) :
    execMemory s true .b (12#5) (0#5) (.post (1#64)) =
      (s.writeX 12 ((s.mem (s.x 0)).setWidth 64)).writeX 0 (s.x 0+1) true := by
  have he (b : Byte) : (0#0 ++ b) = b := BitVec.zero_width_append (0#0) b
  simp [execMemory, address, writeback, Size.bytes, State.readX, Mem.readLE, he]

@[simp] theorem exec_subreg (s : State) (rd rn rm : Reg) :
    exec (.addSub .x64 true false rd rn (.shifted rm .lsl 0)) s =
      {s.writeX rd (s.readX rn - s.readX rm) with pc := s.pc+4} := by
  simp [execAdd, State.read, State.write, operand, shift, Width.bits, Lower.sub_value]

@[simp] theorem exec_addreg (s : State) (rd rn rm : Reg) :
    exec (.addSub .x64 false false rd rn (.shifted rm .lsl 0)) s =
      {s.writeX rd (s.readX rn + s.readX rm) with pc := s.pc+4} := by
  simp [execAdd, State.read, State.write, operand, shift, Width.bits, Lower.add_value]

@[simp] theorem exec_cmpreg (s : State) (rn rm : Reg) :
    exec (.addSub .x64 true true (31#5) rn (.shifted rm .lsl 0)) s =
      {s with flags := (addWithCarry (s.readX rn) (~~~(s.readX rm)) true).2, pc := s.pc+4} := by
  simp [execAdd, State.read, State.write, operand, shift, Width.bits, State.writeX]

@[simp] theorem exec_cmpbyte (s : State) :
    exec (.addSub .w32 true true (31#5) (12#5) (.imm (255#64))) s =
      {s with flags := (addWithCarry ((s.x 12).setWidth 32) (~~~(255#32)) true).2, pc := s.pc+4} := by
  simp [execAdd, State.read, State.write, operand, Width.bits, State.writeX, State.readX]

@[simp] theorem condition_hs (a b : Addr) :
    condition (addWithCarry a (~~~b) true).2 (2#4) = decide (b.toNat ≤ a.toNat) := by
  simpa [condition, BitVec.le_def] using Lower.sub_carry a b

@[simp] theorem condition_hi (a b : Addr) :
    condition (addWithCarry a (~~~b) true).2 (8#4) = decide (b.toNat < a.toNat) := by
  simp [condition, Lower.sub_carry, Lower.sub_zero, BitVec.le_def]
  apply Bool.eq_iff_iff.mpr
  simp only [Bool.and_eq_true, decide_eq_true_eq, Bool.not_eq_true', beq_eq_false_iff_ne]
  constructor
  · rintro ⟨hle, hne⟩
    have hn : a.toNat ≠ b.toNat := fun he => hne (BitVec.eq_of_toNat_eq he)
    omega
  · intro hlt
    exact ⟨by omega, fun he => by rw [he] at hlt; omega⟩

@[simp] theorem condition_eq32 (a b : BitVec 32) :
    condition (addWithCarry a (~~~b) true).2 (0#4) = (a == b) := by
  change ((addWithCarry a (~~~b) true).1 == 0) = _
  have hv : (addWithCarry a (~~~b) true).1 = a-b := by
    simp [addWithCarry, BitVec.setWidth_add, BitVec.setWidth_setWidth_of_le,
      BitVec.sub_eq_add_neg, BitVec.neg_eq_not_add, BitVec.add_assoc]
  rw [hv]
  simp [BEq.beq, BitVec.sub_eq_iff_eq_add]

@[simp] theorem exec_loadbyte (s : State) :
    exec (.memory true .b (12#5) (0#5) (.post (1#64))) s =
      { (s.writeX 12 ((s.mem (s.x 0)).setWidth 64)).writeX 0 (s.x 0+1) true
        with pc := s.pc+4 } := by
  have he (b : Byte) : (0#0 ++ b) = b := by
    exact BitVec.zero_width_append (0#0) b
  simp [execMemory, address, writeback, Size.bytes, State.readX, Mem.readLE, he]

/-- [observed] Nat subtraction is legitimate only after the remaining bound is known. -/
theorem ptr_sub_ptr (base : Addr) (hi lo : Nat) (hb : hi < 2^64) (hl : lo ≤ hi) :
    ptr base hi - ptr base lo = BitVec.ofNat 64 (hi-lo) := by
  apply BitVec.sub_eq_iff_eq_add.mpr
  rw [ptr, ptr, ← BitVec.add_assoc, BitVec.add_comm (BitVec.ofNat 64 (hi-lo)) base,
    BitVec.add_assoc, ← BitVec.ofNat_add, Nat.sub_add_cancel hl]


theorem byte_widen (b : Byte) :
    b.setWidth 64 = BitVec.ofNat 64 b.toNat := by
  apply BitVec.eq_of_toNat_eq
  simp [BitVec.toNat_setWidth, Nat.mod_eq_of_lt (by have := b.isLt; omega)]

@[simp] theorem condition_eq255 (a : BitVec 32) :
    condition (addWithCarry a (4294967040#32) true).2 (0#4) = (a == (255#32)) :=
  condition_eq32 a (255#32)

@[simp] theorem fin31_seven : (7 : Fin 31).val = 7 := rfl
@[simp] theorem fin31_twelve : (12 : Fin 31).val = 12 := rfl
@[simp] theorem fin31_thirteen : (13 : Fin 31).val = 13 := rfl

@[simp] theorem byte_eq_255 (b : Nat) (hb : b < 256) :
    (BitVec.ofNat 32 b == (255#32)) = decide (b = 255) := by
  apply Bool.eq_iff_iff.mpr
  simp only [beq_iff_eq, decide_eq_true_eq, ← BitVec.toNat_inj, BitVec.toNat_ofNat]
  rw [Nat.mod_eq_of_lt (by omega)]

/-- [observed] A byte in the source snapshot has its exact machine value. -/
@[simp] theorem input_size (c : Context) : c.input.size = c.args.n := bytes_size _ _ _

theorem source_byte (c : Context) (s : State) (pos : Nat)
    (hs : bytes s.mem c.args.src c.args.n = c.input) (hp : pos < c.args.n) :
    (s.mem (ptr c.args.src pos)).toNat = (c.input[pos]'(by simpa using hp)).toNat := by
  have he := congrArg (fun b : ByteArray => b[pos]!) hs
  rw [getElem!_pos _ _ (by simpa using hp), getElem!_pos _ _ (by simpa using hp)] at he
  have hm := (s.mem (ptr c.args.src pos)).isLt
  simpa [bytes, ByteArray.getElem_eq_getElem_data, UInt8.toNat_ofNat,
    Nat.mod_eq_of_lt hm] using congrArg UInt8.toNat he

/-- [observed] Non-cursor registers survive the extension loop. -/
def ExtStable (s t : State) : Prop :=
  t.mem = s.mem ∧ ∀ r : Fin 31,
    r.val ≠ 0 → r.val ≠ 7 → r.val ≠ 12 → r.val ≠ 13 → r.val ≠ 14 → t.x r = s.x r

theorem extStable_refl (s : State) : ExtStable s s := ⟨rfl, by intros; rfl⟩

theorem extStable_trans {s t u : State} (h : ExtStable s t) (g : ExtStable t u) :
    ExtStable s u := ⟨g.1.trans h.1, fun r a b d e f => (g.2 r a b d e f).trans (h.2 r a b d e f)⟩

end Lz4W.Paths.X
