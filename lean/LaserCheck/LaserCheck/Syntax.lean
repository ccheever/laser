-- Laser v2 Edge-2 Mechanized Checker: Core Syntax & Witness Types (`LLP 0018.000 §1.3`).
-- Strictly pure Lean 4.36.0 core (zero external dependencies, zero `@[extern]`/`@[implemented_by]`).
--
-- @ref LLP 0018.000#13-step-42--narrow-mechanized-lean-4-vertical-slice--provenance-producer-leanlasercheck — CheckIr & ProofCert syntax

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
  | opaque  (ty : ScalarTy) -- soundly overapproximated to `[minVal, maxVal]`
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
  | opaque  -- unknown boolean (both branches explored!)
  deriving Repr, BEq, DecidableEq

/-- Stratified `CheckIr` statement with explicit `SiteId` on every trap-capable check
    and explicit `CutId` on every CFG cutpoint (`LLP 0018.000 §1.3`). -/
inductive CStmt where
  | assign     (dst : VarId) (ty : ScalarTy) (rhs : CExpr)
  | checkRange (site : SiteId) (idx : CExpr) (width : Int) (lenVar : VarId) (inclusive : Bool)
  | sliceTail  (site : SiteId) (dstLen : VarId) (srcLen : VarId) (off : CExpr)
  | sliceTake  (site : SiteId) (dstLen : VarId) (srcLen : VarId) (len : CExpr)
  | fixedLen   (dstLen : VarId) (n : Int)
  | ifElse     (cond : Cond) (thenB elseB : List CStmt) (joinCut : CutId)
  | forCounted (iv : VarId) (ivTy : ScalarTy) (start endE : CExpr) (headCut : CutId) (body : List CStmt) (exitCut : CutId)
  | whileLoop  (cond : Cond) (headCut : CutId) (body : List CStmt) (exitCut : CutId)
  | call       (site : SiteId) (callee : FnIdx) (args : List CExpr) (dst : Option VarId) (havocVars : List (VarId × ScalarTy)) (postCut : CutId)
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
  -- Per `(SiteId)` leaf certificates (e.g. bounds check -> `[loCert, hiCert]`; arith -> `[loCert, hiCert]`).
  siteCerts   : List (SiteId × List ProofCert)
  -- Per `(CutId, edgeIdx)` cutpoint-transition certificates proving each target invariant inequality.
  cutCerts    : List ((CutId × Nat) × List ProofCert)
  -- Per `ensures` clause index certificates at `Return`.
  ensCerts    : List (Nat × List ProofCert)
  -- Wrap-promotion certs keyed by `(stmtIdx / site)` for exact `WrapAdd`/`WrapSub` linearization.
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
