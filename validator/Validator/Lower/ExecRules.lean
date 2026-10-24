import Validator.Lower.Simulation

namespace Validator.Lower
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] model dispatcher equations.
@[simp] theorem exec_add (s : Arm64.State) (w : Arm64.Width) (sub flags : Bool) (d a : Arm64.Reg) (b : Arm64.Operand) :
    Arm64.exec (.addSub w sub flags d a b) s = { Arm64.execAdd s w sub flags d a b with pc := s.pc + 4 } := rfl

@[simp] theorem exec_logical (s : Arm64.State) (w : Arm64.Width) (op : Arm64.Logic) (inv : Bool) (d a : Arm64.Reg) (b : Arm64.Operand) :
    Arm64.exec (.logical w op inv d a b) s = { Arm64.execLogical s w op inv d a b with pc := s.pc + 4 } := rfl

@[simp] theorem exec_wide (s : Arm64.State) (w : Arm64.Width) (op : Arm64.MoveWide) (d : Arm64.Reg) (v : BitVec 16) (k : Nat) :
    Arm64.exec (.moveWide w op d v k) s = { Arm64.execMoveWide s w op d v k with pc := s.pc + 4 } := rfl

@[simp] theorem exec_bitfield (s : Arm64.State) (w : Arm64.Width) (sgn : Bool) (d a : Arm64.Reg) (r t : Nat) :
    Arm64.exec (.bitfield w sgn d a r t) s = { Arm64.execBitfield s w sgn d a r t with pc := s.pc + 4 } := rfl

@[simp] theorem exec_bit (s : Arm64.State) (w : Arm64.Width) (op : Arm64.BitOp) (d a : Arm64.Reg) :
    Arm64.exec (.bit w op d a) s = { Arm64.execBit s w op d a with pc := s.pc + 4 } := rfl

@[simp] theorem exec_memory (s : Arm64.State) (load : Bool) (size : Arm64.Size) (d a : Arm64.Reg) (mode : Arm64.Address) :
    Arm64.exec (.memory load size d a mode) s = { Arm64.execMemory s load size d a mode with pc := s.pc + 4 } := rfl

@[simp] theorem exec_movi (s : Arm64.State) (d : Arm64.Reg) (b : Byte) (small : Bool) :
    Arm64.exec (.vecMovi d b small) s = { Arm64.execVecMovi s d b small with pc := s.pc + 4 } := rfl

@[simp] theorem exec_dup (s : Arm64.State) (d a : Arm64.Reg) (index : Option Nat) :
    Arm64.exec (.vecDup d a index) s = { Arm64.execVecDup s d a index with pc := s.pc + 4 } := rfl

@[simp] theorem exec_tbl (s : Arm64.State) (d a b : Arm64.Reg) :
    Arm64.exec (.vecTbl d a b) s = { Arm64.execVecTbl s d a b with pc := s.pc + 4 } := rfl

@[simp] theorem exec_compare (s : Arm64.State) (op : Arm64.VecCmp) (d a : Arm64.Reg) (b : Option Arm64.Reg) :
    Arm64.exec (.vecCompare op d a b) s = { Arm64.execVecCompare s op d a b with pc := s.pc + 4 } := rfl

@[simp] theorem exec_vecLogical (s : Arm64.State) (op : Arm64.VecLogic) (d a b : Arm64.Reg) :
    Arm64.exec (.vecLogical op d a b) s = { Arm64.execVecLogical s op d a b with pc := s.pc + 4 } := rfl

@[simp] theorem exec_shrn (s : Arm64.State) (d a : Arm64.Reg) (k : Nat) :
    Arm64.exec (.vecShrn d a k) s = { Arm64.execVecShrn s d a k with pc := s.pc + 4 } := rfl

@[simp] theorem exec_toGP (s : Arm64.State) (w : Arm64.Width) (bits : Nat) (d a : Arm64.Reg) (i : Nat) :
    Arm64.exec (.vecToGP w bits d a i) s = { s.write w d ((Arm64.lane bits (s.readV a) i).setWidth w.bits) with pc := s.pc + 4 } := rfl

@[simp] theorem exec_select (s : Arm64.State) (d a b : Arm64.Reg) (cond : BitVec 4) :
    Arm64.exec (.select .x64 .csel d a b cond) s =
      { s.write .x64 d (if Arm64.condition s.flags cond then s.read .x64 a else s.read .x64 b)
        with pc := s.pc + 4 } := rfl

@[simp] theorem exec_literal (s : Arm64.State) (vec : Bool) (d : Arm64.Reg) (off : Addr) :
    Arm64.exec (.literal vec d off) s = { Arm64.execLiteral s vec d off with pc := s.pc + 4 } := rfl

@[simp] theorem exec_vecShift (s : Arm64.State) (left : Bool) (bits : Nat) (d a : Arm64.Reg) (k : Nat) :
    Arm64.exec (.vecShift left bits d a k) s = { Arm64.execVecShift s left bits d a k with pc := s.pc + 4 } := rfl

@[simp] theorem exec_vecExt (s : Arm64.State) (d a b : Arm64.Reg) (k : Nat) :
    Arm64.exec (.vecExt d a b k) s =
      { s.writeV d (((s.readV b ++ s.readV a) >>> (8*k)).setWidth 128) with pc := s.pc + 4 } := rfl

@[simp] theorem exec_branch (s : Arm64.State) (off : Addr) :
    Arm64.exec (.branch false off) s = {s with pc := s.pc+off} := rfl
@[simp] theorem exec_branchCond (s : Arm64.State) (c : BitVec 4) (off : Addr) :
    Arm64.exec (.branchCond c off) s =
      {s with pc := if Arm64.condition s.flags c then s.pc+off else s.pc+4} := rfl
@[simp] theorem exec_ret (s : Arm64.State) (r : Arm64.Reg) (ret : Bool) :
    Arm64.exec (.branchReg r ret) s = {s with pc := s.readX r} := rfl

#print axioms exec_select
#print axioms exec_add
#print axioms exec_logical
#print axioms exec_wide
#print axioms exec_bitfield
#print axioms exec_bit
#print axioms exec_memory
#print axioms exec_movi
#print axioms exec_dup
#print axioms exec_tbl
#print axioms exec_compare
#print axioms exec_vecLogical
#print axioms exec_shrn
#print axioms exec_toGP
end Validator.Lower
