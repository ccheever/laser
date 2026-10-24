import Validator.Core

namespace Validator.Arm64

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] explicit machine state is the trusted boundary.
abbrev Reg := BitVec 5

inductive Width where
  | w32 | x64
  deriving Repr, BEq, DecidableEq

def Width.bits : Width → Nat | .w32 => 32 | .x64 => 64

structure Flags where
  n : Bool := false
  z : Bool := false
  c : Bool := false
  v : Bool := false
  deriving Repr, BEq, DecidableEq, Inhabited

structure State where
  x : Fin 31 → BitVec 64 := fun _ => 0
  sp : BitVec 64 := 0
  pc : BitVec 64 := 0
  flags : Flags := {}
  v : Fin 32 → BitVec 128 := fun _ => 0
  mem : Mem := fun _ => 0

def State.readX (s : State) (r : Reg) (sp := false) : BitVec 64 :=
  if h : r.toNat < 31 then s.x ⟨r.toNat, h⟩ else if sp then s.sp else 0

def State.writeX (s : State) (r : Reg) (value : BitVec 64) (sp := false) : State :=
  if _h : r.toNat < 31 then { s with x := fun i => if i.val = r.toNat then value else s.x i }
  else if sp then { s with sp := value } else s

def State.readV (s : State) (r : Reg) : BitVec 128 := s.v ⟨r.toNat, r.isLt⟩
def State.writeV (s : State) (r : Reg) (value : BitVec 128) : State :=
  { s with v := fun i => if i.val = r.toNat then value else s.v i }

def State.read (s : State) (w : Width) (r : Reg) (sp := false) : BitVec w.bits :=
  (s.readX r sp).setWidth w.bits

def State.write (s : State) (w : Width) (r : Reg) (value : BitVec w.bits) (sp := false) : State :=
  s.writeX r (value.setWidth 64) sp

inductive Shift where
  | lsl | lsr | asr | ror
  deriving Repr, BEq, DecidableEq
inductive Extend where
  | uxtb | uxth | uxtw | uxtx | sxtb | sxth | sxtw | sxtx
  deriving Repr, BEq, DecidableEq
inductive Operand where
  | imm (value : BitVec 64)
  | shifted (rm : Reg) (shift : Shift) (amount : Nat)
  | extended (rm : Reg) (extend : Extend) (amount : Nat)
  deriving Repr, BEq, DecidableEq
inductive Logic where
  | and | orr | eor | ands
  deriving Repr, BEq, DecidableEq
inductive MoveWide where
  | movn | movz | movk
  deriving Repr, BEq, DecidableEq
inductive BitOp where
  | rbit | clz | rev
  deriving Repr, BEq, DecidableEq
inductive Select where
  | csel | csinc | csinv | csneg
  deriving Repr, BEq, DecidableEq
inductive Size where
  | b | h | w | x | q
  deriving Repr, BEq, DecidableEq

def Size.bytes : Size → Nat | .b => 1 | .h => 2 | .w => 4 | .x => 8 | .q => 16
inductive Address where
  | offset (imm : BitVec 64)
  | reg (rm : Reg) (extend : Extend) (amount : Nat)
  | pre (imm : BitVec 64)
  | post (imm : BitVec 64)
  deriving Repr, BEq, DecidableEq
inductive VecLogic where
  | and | orr | eor | bic | orn | not
  deriving Repr, BEq, DecidableEq
inductive VecCmp where
  | eq | hi | hs
  deriving Repr, BEq, DecidableEq
inductive Reduction where
  | add | umax | umin
  deriving Repr, BEq, DecidableEq

/-- [inferred] Constructors keep encoded operands visible to downstream proofs.
Well-formedness restrictions belong to decode; exec is total even on handmade terms. -/
inductive Instr where
  | addSub (w : Width) (sub flags : Bool) (rd rn : Reg) (rhs : Operand)
  | logical (w : Width) (op : Logic) (invert : Bool) (rd rn : Reg) (rhs : Operand)
  | moveWide (w : Width) (op : MoveWide) (rd : Reg) (imm : BitVec 16) (shift : Nat)
  | bitfield (w : Width) (signed : Bool) (rd rn : Reg) (immr imms : Nat)
  | shiftVar (w : Width) (op : Shift) (rd rn rm : Reg)
  | multiply (w : Width) (sub : Bool) (rd rn rm ra : Reg)
  | adr (page : Bool) (rd : Reg) (offset : BitVec 64)
  | branch (link : Bool) (offset : BitVec 64)
  | branchCond (cond : BitVec 4) (offset : BitVec 64)
  | compareBranch (w : Width) (nonzero : Bool) (rt : Reg) (offset : BitVec 64)
  | testBranch (nonzero : Bool) (rt : Reg) (bit : Nat) (offset : BitVec 64)
  | branchReg (rn : Reg) (ret : Bool)
  | condCompare (w : Width) (sub : Bool) (rn : Reg) (rhs : Operand) (cond nzcv : BitVec 4)
  | select (w : Width) (op : Select) (rd rn rm : Reg) (cond : BitVec 4)
  | bit (w : Width) (op : BitOp) (rd rn : Reg)
  | memory (load : Bool) (size : Size) (rt rn : Reg) (addr : Address)
  | pair (load : Bool) (w : Width) (rt rt2 rn : Reg) (addr : Address)
  | literal (vector : Bool) (rt : Reg) (offset : BitVec 64)
  | vecMovi (rd : Reg) (imm : BitVec 8) (dOnly : Bool)
  | vecDup (rd rn : Reg) (index : Option Nat)
  | vecTbl (rd table indices : Reg)
  | vecCompare (op : VecCmp) (rd rn : Reg) (rm : Option Reg)
  | vecLogical (op : VecLogic) (rd rn rm : Reg)
  | vecShift (left : Bool) (elementBits : Nat) (rd rn : Reg) (amount : Nat)
  | vecShrn (rd rn : Reg) (amount : Nat)
  | vecReduce (op : Reduction) (rd rn : Reg)
  | vecToGP (w : Width) (elementBits : Nat) (rd rn : Reg) (index : Nat)
  | vecIns (elementBits : Nat) (rd rn : Reg) (index : Nat)
  | vecExt (rd rn rm : Reg) (offset : Nat)
  deriving Repr, BEq, DecidableEq

end Validator.Arm64
