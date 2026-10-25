import Validator.Showcase.Fragment

/-!
[inferred] Additive layer: old syntax, semantics, and proofs are imported
unchanged. `base` embeds old instructions; new statements reuse their state.
The comments specify intended lowering, not a refinement theorem.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — conservative layer investment.
-/
namespace Validator.Showcase.FragmentExt

/-- [inferred] N=1 logical immediates: a rotated run of 1..63 ones in 64 bits.
This deliberately covers only that encodable subset, not repeated elements.
AND Xd,Xn,#imm uses immr=rotate and imms=onesMinusOne. -/
structure LogicalImm64 where
  onesMinusOne : Fin 63
  rotate : Fin 64
  deriving Repr

def LogicalImm64.value (a : LogicalImm64) : U64 :=
  ((1#64 <<< (a.onesMinusOne.val + 1)) - 1).rotateRight a.rotate.val

/-- [inferred] UMAXV B writes the maximum lane and clears all higher bits. -/
def umax (v : V128) : Byte :=
  (List.range 16).foldl (fun a i => if a < lane v i then lane v i else a) 0

inductive Instr where
  | base (i : Showcase.Instr)
  | vxor (d a b : VReg) -- EOR Vd.16B,Vn.16B,Vm.16B.
  | umax (d a : VReg) -- UMAXV Bd,Vn.16B; higher destination bits zero.
  | fmov32 (d : XReg) (a : VReg) -- FMOV Wd,Sn; low 32 bits, zero extended.
  | andImm (d a : XReg) (mask : LogicalImm64) -- One AND Xd,Xn,#imm.
  | vloadOffset (d : VReg) (a : XReg) (scaled : Fin 4096) -- LDR Qd,[Xa,#16*scaled].
  | cset32 (d : XReg) (c : Cond) -- CMP Wn,operand; CSET Wd,cond.
  deriving Repr

def Cond.eval32 (s : State) (c : Showcase.Cond) : Bool :=
  let a := (s.x c.lhs).setWidth 32
  let b := (c.rhs.eval s).setWidth 32
  match c.op with
  | .eq => a == b | .ne => a != b | .lo => a < b | .ls => a ≤ b

def Instr.eval (s : State) : Instr → State
  | .base i => i.eval s
  | .vxor d a b => s.setV d (s.v a ^^^ s.v b)
  | .umax d a => s.setV d ((FragmentExt.umax (s.v a)).setWidth 128)
  | .fmov32 d a => s.setX d (((s.v a).extractLsb' 0 32).setWidth 64)
  | .andImm d a mask => s.setX d (s.x a &&& mask.value)
  | .vloadOffset d a k => s.setV d (s.mem.readLE (s.x a + BitVec.ofNat 64 (16*k.val)) 16)
  | .cset32 d c => s.setX d (if Cond.eval32 s c then 1 else 0)

inductive Stmt where
  | base (p : Showcase.Stmt) -- Embed any existing program with its original semantics.
  | skip
  | inst (i : Instr)
  | seq (a b : Stmt)
  | ite (c : Showcase.Cond) (yes no : Stmt) -- CMP; B.cond, then structured arms.
  | bitIf (r : XReg) (bit : Fin 64) (yes no : Stmt) -- TBNZ; false arm; B; true arm.
  | doWhile (c : Showcase.Cond) (body : Stmt)
    -- Body; CMP; B.cond body. A terminal bitIf permits duplicating the latch
    -- into its arms, avoiding a join branch on the hot fall-through arm.
  deriving Repr

/-- [inferred] Fuel counts executed bottom-tested iterations. A doWhile always
executes its body once, including when the entry condition is false. An entry
guard is an ordinary ite. Exhaustion is none, never truncated success. -/
def exec : Nat → Stmt → State → Option State
  | f, .base p, s => Showcase.exec f p s
  | _, .skip, s => some s
  | _, .inst i, s => some (i.eval s)
  | f, .seq a b, s => (exec f a s).bind (exec f b)
  | f, .ite c a b, s => if c.eval s then exec f a s else exec f b s
  | f, .bitIf r k a b, s => if (s.x r).getLsbD k.val then exec f a s else exec f b s
  | 0, .doWhile .., _ => none
  | f+1, .doWhile c b, s => (exec f b s).bind fun t =>
      if c.eval t then exec f (.doWhile c b) t else some t
termination_by f stmt _ => (f, sizeOf stmt)

def block (xs : List Stmt) : Stmt := xs.foldr .seq .skip
def i (ins : Showcase.Instr) : Stmt := .inst (.base ins)
end Validator.Showcase.FragmentExt
