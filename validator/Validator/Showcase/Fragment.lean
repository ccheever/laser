import Validator.Core

/-!
[observed] Shared memory is exactly `Validator.Mem` (Core.lean).
[inferred] This deep embedding deliberately exposes register transfers; expression
operands are registers/immediates, never arbitrary expressions. The comments on
constructors specify intended Arm64 lowering, not an already proved lowering.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — register-level IR.
-/
namespace Validator.Showcase

abbrev U64 := BitVec 64
abbrev V128 := BitVec 128
abbrev XReg := Fin 24
abbrev VReg := Fin 24

/-- [inferred] Low lane first; a semantic helper, not an IR instruction. -/
def pack (w : Nat) : (n : Nat) → (Nat → BitVec w) → BitVec (n * w)
  | 0, _ => (0#0).cast (by simp)
  | n + 1, f => (f n ++ pack w n f).cast (by simp [Nat.succ_mul, Nat.add_comm])

def lane (v : V128) (i : Nat) : Byte := v.extractLsb' (8 * i) 8

def splat (b : Byte) : V128 := pack 8 16 (fun _ => b)
def mapBytes (f : Byte → Byte) (v : V128) : V128 := pack 8 16 (fun i => f (lane v i))
def zipBytes (f : Byte → Byte → Byte) (v w : V128) : V128 :=
  pack 8 16 (fun i => f (lane v i) (lane w i))
def truthByte (b : Bool) : Byte := if b then 255 else 0

def tbl (table indices : V128) : V128 := mapBytes (fun i =>
  if i.toNat < 16 then lane table i.toNat else 0) indices

/-- [inferred] Per-byte USHR; shift zero lowers to a vector MOV. -/
def vshr (v : V128) (k : Nat) : V128 := mapBytes (fun b => b >>> k) v

/-- [inferred] EXT Vd.16B,Vn.16B,Vm.16B,#k, low lane first. -/
def vext (a b : V128) (k : Nat) : V128 := pack 8 16 (fun i =>
  if i+k < 16 then lane a (i+k) else lane b (i+k-16))

def veq : V128 → V128 → V128 := zipBytes (fun a b => truthByte (a == b))
def vgt : V128 → V128 → V128 := zipBytes (fun a b => truthByte (b < a))
def vge : V128 → V128 → V128 := zipBytes (fun a b => truthByte (b ≤ a))

/-- [inferred] Exact SHRN Vd.8B,Vn.8H,#4, then FMOV Xd,Dd: each even byte
contributes its high nibble, each odd byte its low nibble. For comparison
results (00/FF) this is four identical bits per original byte. -/
def shrn4 (v : V128) : U64 := pack 4 16 (fun i =>
  (lane v i).extractLsb' (if i % 2 = 0 then 4 else 0) 4)

inductive Arg where
  | reg (r : XReg) -- MOV alias, or directly use the register operand.
  | imm (v : BitVec 12) -- Encodable CMP/ADD immediate; MOVZ for a register operand.
  deriving Repr

inductive IntOp where
  | add | sub | and | or | xor -- ADD, SUB, AND, ORR, EOR.
  deriving Repr
inductive Cmp where
  | eq | ne | lo | ls -- CMP followed by EQ, NE, LO, LS condition.
  deriving Repr
structure Cond where
  op : Cmp
  lhs : XReg
  rhs : Arg
  deriving Repr
inductive VecOp where
  | eq | gt | ge | and | or | bic -- CMEQ, CMHI, CMHS, AND, ORR, BIC (.16B).
  deriving Repr
inductive Width where
  | b | w | x -- LDRB/STRB; LDR/STR W; LDR/STR X.
  deriving Repr

inductive Instr where
  | mov (d : XReg) (s : Arg) -- MOV register or MOVZ (12-bit immediate).
  | movWide (d : XReg) (v : BitVec 16) (shift : Fin 4) -- MOVZ Xd,#v,LSL #(16*shift).
  | bin (op : IntOp) (d a : XReg) (b : Arg) -- One op; logical immediates may need MOVZ+op.
  | lsl (d a : XReg) (k : Fin 64) -- LSL #k.
  | lsr (d a : XReg) (k : Fin 64) -- LSR #k.
  | ctz (d a : XReg) -- RBIT; CLZ, including ctz(0)=64.
  | select (d : XReg) (c : Cond) (a b : XReg) -- CMP; CSEL.
  | load (width : Width) (d a : XReg) -- LDR[B] [Xa], zero extension.
  | store (width : Width) (s a : XReg) -- STR[B] [Xa], low bits only.
  | vload (d : VReg) (a : XReg) -- LDR Qd,[Xa].
  | vstore (s : VReg) (a : XReg) -- STR Qs,[Xa].
  | splat (d : VReg) (b : Byte) -- MOVI Vd.16B,#b.
  | dup (d : VReg) (r : XReg) -- DUP Vd.16B,Wn (low byte).
  | vbin (op : VecOp) (d a b : VReg) -- one NEON instruction.
  | vnot (d a : VReg) -- NOT Vd.16B,Vn.16B.
  | tbl (d table indices : VReg) -- TBL Vd.16B,{Vt.16B},Vi.16B.
  -- [inferred] Conservative additions for the S1 variant; LDR Q literal reads
  -- a 16-byte constant in the image, USHR and EXT each lower to one NEON op.
  -- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — lane shifts and tables.
  | umov (d : XReg) (a : VReg) (index : Fin 16) -- UMOV Wd,Va.B[index], zero extended.
  | vconst (d : VReg) (v : V128) -- LDR Qd, PC-relative constant in the image.
  | vshr (d a : VReg) (k : Fin 8) -- USHR Vd.16B,Vn.16B,#k (MOV when zero).
  | vext (d a b : VReg) (k : Fin 16) -- EXT Vd.16B,Vn.16B,Vm.16B,#k.
  | shrn (d : XReg) (a : VReg) -- SHRN #4; FMOV Xd,Dtmp (temporary vector).
  deriving Repr

inductive Stmt where
  | skip -- no instructions.
  | inst (i : Instr)
  | seq (a b : Stmt) -- concatenation.
  | ite (c : Cond) (yes no : Stmt) -- CMP; B.cond, labels (possibly B).
  | while (c : Cond) (body : Stmt) -- header CMP; B.cond; body; B header.
  deriving Repr

structure State where
  x : XReg → U64
  v : VReg → V128
  mem : Mem

def State.setX (s : State) (r : XReg) (v : U64) : State :=
  { s with x := fun i => if i = r then v else s.x i }
def State.setV (s : State) (r : VReg) (v : V128) : State :=
  { s with v := fun i => if i = r then v else s.v i }
def Arg.eval (s : State) : Arg → U64
  | .reg r => s.x r
  | .imm v => v.setWidth 64

def Cond.eval (s : State) (c : Cond) : Bool :=
  let a := s.x c.lhs
  let b := c.rhs.eval s
  match c.op with
  | .eq => a == b | .ne => a != b | .lo => a < b | .ls => a ≤ b

def IntOp.eval : IntOp → U64 → U64 → U64
  | .add => (· + ·) | .sub => (· - ·) | .and => (· &&& ·)
  | .or => (· ||| ·) | .xor => (· ^^^ ·)
def VecOp.eval : VecOp → V128 → V128 → V128
  | .eq => veq | .gt => vgt | .ge => vge
  | .and => (· &&& ·) | .or => (· ||| ·) | .bic => fun a b => a &&& ~~~b

def Width.bytes : Width → Nat | .b => 1 | .w => 4 | .x => 8

def Instr.eval (s : State) : Instr → State
  | .mov d a => s.setX d (a.eval s)
  | .movWide d v k => s.setX d (v.setWidth 64 <<< (16*k.val))
  | .bin op d a b => s.setX d (op.eval (s.x a) (b.eval s))
  | .lsl d a k => s.setX d (s.x a <<< k.val)
  | .lsr d a k => s.setX d (s.x a >>> k.val)
  | .ctz d a => s.setX d (s.x a).ctz
  | .select d c a b => s.setX d (if c.eval s then s.x a else s.x b)
  | .load width d a => s.setX d ((s.mem.readLE (s.x a) width.bytes).setWidth 64)
  | .store width r a => { s with mem := s.mem.writeLE (s.x a) width.bytes ((s.x r).setWidth (8 * width.bytes)) }
  | .vload d a => s.setV d (s.mem.readLE (s.x a) 16)
  | .vstore r a => { s with mem := s.mem.writeLE (s.x a) 16 (s.v r) }
  | .splat d b => s.setV d (Showcase.splat b)
  | .dup d r => s.setV d (Showcase.splat ((s.x r).extractLsb' 0 8))
  | .vbin op d a b => s.setV d (op.eval (s.v a) (s.v b))
  | .vnot d a => s.setV d (~~~s.v a)
  | .tbl d t i => s.setV d (Showcase.tbl (s.v t) (s.v i))
  | .umov d a index => s.setX d ((lane (s.v a) index.val).setWidth 64)
  | .vconst d v => s.setV d v
  | .vshr d a k => s.setV d (Showcase.vshr (s.v a) k.val)
  | .vext d a b k => s.setV d (Showcase.vext (s.v a) (s.v b) k.val)
  | .shrn d a => s.setX d (shrn4 (s.v a))

/-- [inferred] Fuel counts loop unfoldings per active loop, not straight-line
instructions. Sequence and branch preserve fuel; a true while decrements it.
`none` means fuel exhaustion, never a successful truncated execution. -/
def exec : Nat → Stmt → State → Option State
  | _, .skip, s => some s
  | _, .inst i, s => some (i.eval s)
  | f, .seq a b, s => (exec f a s).bind (exec f b)
  | f, .ite c a b, s => if c.eval s then exec f a s else exec f b s
  | f, .while c b, s =>
    if c.eval s then match f with
      | 0 => none
      | f + 1 => (exec f b s).bind (exec f (.while c b))
    else some s
termination_by f stmt _ => (f, sizeOf stmt)

/-- [inferred] A list here is build-time syntax, not an allocation in the IR. -/
def block (xs : List Stmt) : Stmt := xs.foldr .seq .skip
end Validator.Showcase
