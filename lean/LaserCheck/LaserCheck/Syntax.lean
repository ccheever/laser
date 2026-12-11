-- Laser v2 Edge-2 Mechanized Checker: Core Syntax & Witness Types (`LLP 0018.000 §1.3`, `LLP 0019.000 §1.1`).
-- Strictly pure Lean 4.36.0 core (zero external dependencies, zero `@[extern]`/`@[implemented_by]`).
--
-- Phase 5 (`.lsrw v2`):
-- - Module-unique intrinsic `SiteId`s assigned once on `TypedIR` (disjoint across functions!).
-- - Explicit `FnIr.locals` & `FnIr.lenLocals` so `envWellTyped` covers all params & locals.
-- - `CStmt.havoc` for total `TypedIR -> CheckIr` lowering (every write in `collect_modified_vars`
--   either lowers faithfully or emits an explicit bounded havoc!).
-- - Pure oracle-indexed evaluation support (`Oracle`).
--
-- @ref LLP 0019.000#11-step-50--oracle-indexed-big-step-soundness-over-checkir--co-evolved-checkerproducer — CheckIr v2 syntax

namespace LaserCheck

abbrev VarId := Nat
abbrev SiteId := Nat
abbrev FnIdx := Nat
abbrev CutId := Nat

inductive ScalarTy where
  | u8 | u32 | i32 | u64 | i64
  deriving Repr, BEq, DecidableEq

def ScalarTy.minVal : ScalarTy → Int
  | .u8  => 0
  | .u32 => 0
  | .i32 => -2147483648
  | .u64 => 0
  | .i64 => -9223372036854775808

def ScalarTy.maxVal : ScalarTy → Int
  | .u8  => 255
  | .u32 => 4294967295
  | .i32 => 2147483647
  | .u64 => 18446744073709551615
  | .i64 => 9223372036854775807

def ScalarTy.modulus : ScalarTy → Int
  | .u8  => 256
  | .u32 => 4294967296
  | .i32 => 4294967296
  | .u64 => 18446744073709551616
  | .i64 => 18446744073709551616

def ScalarTy.shiftMask : ScalarTy → Nat
  | .u8  => 7
  | .u32 | .i32 => 31
  | .u64 | .i64 => 63

def ScalarTy.isSigned : ScalarTy → Bool
  | .i32 | .i64 => true
  | _ => false

/-- Exact two's-complement / unsigned wrap matching `LASER_RT_H` and `Pilot` (`LLP 0018.000 §1.3`). -/
def wrapTy (ty : ScalarTy) (z : Int) : Int :=
  let m := ty.modulus
  let r := z % m
  let rPos := if r < 0 then r + m else r
  if ty.isSigned then
    if rPos > ty.maxVal then rPos - m else rPos
  else
    rPos

/-- Non-negative two's-complement bit projection `z mod 2^W` (exact for negative signed ints!). -/
def wrapUnsignedNat (ty : ScalarTy) (z : Int) : Nat :=
  let m := ty.modulus
  let r := z % m
  let rPos := if r < 0 then r + m else r
  rPos.toNat

/-- Integer linear inequality `∑ (c_i * x_i) ≤ rhs` (zero coefficients omitted or harmless). -/
structure LinIneq where
  terms : List (VarId × Int)
  rhs   : Int
  deriving Repr, BEq, DecidableEq

/-- Compositional, kernel-reducible certificate grammar (`LLP 0018.000 §1.3`):
    complete for arbitrary Chvátal-Gomory rank (`octagon.rs` tight closure + strengthening)
    and dead/contradictory branches! -/
inductive ProofCert where
  | farkasCG      (mults : List (Nat × Nat)) (div : Nat)
  | haveCut       (lemma : LinIneq) (pf : ProofCert) (rest : ProofCert)
  | contradiction (pf : ProofCert)
  | trivial
  deriving Repr, BEq, DecidableEq

/-- Exact checked/wrapping/comparison expression fragment over integer locals & lengths. -/
inductive BinOp where
  | add | sub | mul | div | rem
  | wrapAdd | wrapSub | wrapMul
  | eq | ne | lt | le | gt | ge
  | band | bor | bxor | shl | shr
  deriving Repr, BEq, DecidableEq

inductive CExpr where
  | lit     (v : Int) (ty : ScalarTy)
  | var     (v : VarId) (ty : ScalarTy)
  | neg     (site : Option SiteId) (e : CExpr) (ty : ScalarTy)
  | bin     (site : Option SiteId) (op : BinOp) (lhs rhs : CExpr) (ty : ScalarTy)
  | cast    (e : CExpr) (to : ScalarTy)
  | opaque  (ty : ScalarTy) -- oracle-indexed value in `[ty.minVal, ty.maxVal]`
  deriving Repr, BEq, DecidableEq

inductive Cond where
  | boolLit (b : Bool)
  | le      (lhs rhs : CExpr)
  | lt      (lhs rhs : CExpr)
  | eq      (lhs rhs : CExpr)
  | ne      (lhs rhs : CExpr)
  | and     (a b : Cond)
  | or      (a b : Cond)
  | not     (a : Cond)
  | opaque  -- oracle-indexed boolean (ALL boolean sequences quantified in `BigStepSoundness`!)
  deriving Repr, BEq, DecidableEq

/-- Stratified `CheckIr` statement with module-unique intrinsic `SiteId`s on every trap-capable
    check, explicit `CutId`s on CFG cutpoints, and `havoc` for total lowering (`LLP 0019.000 §1.1`). -/
inductive CStmt where
  | assign     (dst : VarId) (ty : ScalarTy) (rhs : CExpr)
  | checkRange (site : SiteId) (idx : CExpr) (width : Int) (lenVar : VarId) (inclusive : Bool)
  | sliceTail  (site : SiteId) (dstLen : VarId) (srcLen : VarId) (off : CExpr)
  | sliceTake  (site : SiteId) (dstLen : VarId) (srcLen : VarId) (len : CExpr)
  | fixedLen   (dstLen : VarId) (n : Int)
  | havoc      (vars : List (VarId × Int × Int)) -- `(v, lo, hi)` bounded nondeterministic havoc
  | evalOnly   (e : CExpr)                       -- evaluate subexpression sites (e.g. SliceStore value)
  | ifElse     (cond : Cond) (thenB elseB : List CStmt) (joinCut : CutId)
  | forCounted (iv : VarId) (ivTy : ScalarTy) (start endE : CExpr) (headCut : CutId) (body : List CStmt) (exitCut : CutId)
  | whileLoop  (cond : Cond) (headCut : CutId) (body : List CStmt) (exitCut : CutId)
  | call       (site : SiteId) (callee : FnIdx) (args : List CExpr) (dst : Option VarId) (havocVars : List (VarId × Int × Int)) (postCut : CutId)
  | ret        (val : Option CExpr)
  | breakStmt
  | contStmt
  deriving Repr, BEq

structure FnIr where
  name        : String
  id          : FnIdx
  params      : List (VarId × ScalarTy)
  lenParams   : List (VarId × Int) -- `(lenVar, maxLen)` (`u32::MAX` for Slice, `i32::MAX` for Arena/Pool)
  retTy       : Option ScalarTy
  resultVar   : Option VarId
  requires    : List LinIneq
  ensures     : List LinIneq
  body        : List CStmt
  deriving Repr, BEq

structure ModIr where
  name        : String
  functions   : List FnIr
  deriving Repr, BEq

/-- Per-function witness: cutpoint assertion maps + explicit certificates per obligation! -/
structure FnWitness where
  fnId        : FnIdx
  cutpoints   : List (CutId × List LinIneq)
  siteCerts   : List (SiteId × List ProofCert)
  cutCerts    : List ((CutId × Nat) × List ProofCert)
  ensCerts    : List (Nat × List ProofCert)
  wrapCerts   : List (Nat × (ProofCert × ProofCert))
  deriving Repr, BEq, DecidableEq

structure ModWitness where
  irHash      : String
  specHash    : String
  fnWitnesses : List FnWitness
  deriving Repr, BEq, DecidableEq

/-- Output of `checkModuleMask`: exact approved `SiteId` deletion mask + certified `ensures` per fn! -/
structure FnMask where
  fnId          : FnIdx
  cutpointsOk   : Bool
  approvedSites : List SiteId
  certifiedEns  : List Nat
  deriving Repr, BEq, DecidableEq

structure CheckMask where
  fnMasks : List FnMask
  deriving Repr, BEq, DecidableEq

end LaserCheck
