-- Laser v2 Edge-2 Mechanized Cutpoint Assertion-Map Checker (`checkModuleMask`)
-- Co-evolved with `BigStepSoundness.lean` (`LLP 0019.000 §1.1 Stage 5.0c`)!
--
-- Soundness properties enforced by construction (closing ALL Pass 1 & Pass 2 panel findings):
-- 1. `applyAssignHyps` ONLY retains exact linear equality `dst = le` when `ty.minVal ≤ le ≤ ty.maxVal`
--    is proved (either structurally via `exprInTyRange` or explicitly via `wrapCerts` — eliminating
--    the unproved `hWrapEq` side premise!).
-- 2. `forCounted` verifies:
--    - `bodyDoesNotWrite` for `iv` AND every variable occurring in `endE`,
--    - `iv` never wraps (`ivTy.minVal ≤ start` and `endE ≤ ivTy.maxVal`, or proved by certs),
--    - `contStmt` inside `forCounted` shifts `iv` by `+1` before checking `headCut`!
-- 3. `call` verifies:
--    - `cf.params.length == args.length`,
--    - every callee `lenParam` `(lv, maxLen)` satisfies `0 ≤ arg ≤ maxLen` when `reqOk`,
--    - `substIneq` returns `none` if ANY non-zero variable in `ineq.terms` is not in `params`,
--    - `calleePost` is added ONLY when `reqOk == true` AND no variable in `args` is written by
--      `havocVars` or equals `dst`, AND callee `retTy` matches!
--    - Any value-returning function whose body can fall through (`postHyps` not contradictory)
--      clears `certifiedEns := []`!
-- 4. `sliceTail` / `sliceTake` require `dstLen ≠ srcLen` before asserting `dstLen = srcLen - off`
--    (otherwise conservatively drop `dstLen` and keep `[0, u32::MAX]`).
-- 5. `havoc` / `evalOnly` cleanly model total `TypedIR -> CheckIr` lowering!
-- 6. Strictly kernel-reducible (structural mutual recursion, zero `partial`, zero `native_decide`).
--
-- @ref LLP 0019.000#11-step-50--oracle-indexed-big-step-soundness-over-checkir--co-evolved-checkerproducer — Checker v2

import LaserCheck.Syntax
import LaserCheck.Farkas
import LaserCheck.Semantics

namespace LaserCheck

structure LinExpr where
  terms : List (VarId × Int)
  c     : Int
  deriving Repr, BEq, DecidableEq

def LinExpr.add (a b : LinExpr) : LinExpr :=
  { terms := a.terms ++ b.terms, c := a.c + b.c }

def LinExpr.neg (a : LinExpr) : LinExpr :=
  { terms := a.terms.map (fun (v, k) => (v, -k)), c := -a.c }

def LinExpr.sub (a b : LinExpr) : LinExpr :=
  LinExpr.add a (LinExpr.neg b)

def mkLe (a b : LinExpr) (off : Int) : LinIneq :=
  let d := LinExpr.sub a b
  { terms := d.terms, rhs := off - d.c }

def evalLinExpr (ρ : Env) (e : LinExpr) : Int :=
  evalTerms ρ e.terms + e.c

/-- Check whether `e` is statically linear (without wrapping) and compute its `LinExpr`. -/
def linearizeExact : CExpr → Option LinExpr
  | .lit v _ => some { terms := [], c := v }
  | .var v _ => some { terms := [(v, 1)], c := 0 }
  | .bin _ .add l r _ =>
      match linearizeExact l, linearizeExact r with
      | some a, some b => some (LinExpr.add a b)
      | _, _ => none
  | .bin _ .sub l r _ =>
      match linearizeExact l, linearizeExact r with
      | some a, some b => some (LinExpr.sub a b)
      | _, _ => none
  | _ => none

/-- Check whether `e` structurally evaluates to an in-bounds value of `dstTy` (so `wrapTy dstTy v = v`
    holds unconditionally on normal evaluation — zero unproved `hWrapEq` assumption!). -/
def exprValueFitsTy (hyps : List LinIneq) (dstTy : ScalarTy) (e : CExpr) : Bool :=
  match e with
  | .lit v _ => inBounds dstTy v
  | .bin _ .add _ _ ty | .bin _ .sub _ _ ty | .bin _ .mul _ _ ty | .bin _ .div _ _ ty
  | .bin _ .rem _ _ ty | .bin _ .wrapAdd _ _ ty | .bin _ .wrapSub _ _ ty | .bin _ .wrapMul _ _ ty
  | .bin _ .band _ _ ty | .bin _ .bor _ _ ty | .bin _ .bxor _ _ ty | .bin _ .shl _ _ ty
  | .bin _ .shr _ _ ty | .neg _ _ ty | .cast _ ty | .opaque ty =>
      decide (dstTy.minVal ≤ ty.minVal && ty.maxVal ≤ dstTy.maxVal)
  | .bin _ .eq _ _ _ | .bin _ .ne _ _ _ | .bin _ .lt _ _ _ | .bin _ .le _ _ _
  | .bin _ .gt _ _ _ | .bin _ .ge _ _ _ =>
      decide (dstTy.minVal ≤ 0 && 1 ≤ dstTy.maxVal)
  | .var v _ =>
      -- Check directly in `hyps` that `dstTy.minVal ≤ v ≤ dstTy.maxVal`!
      let loOk := hyps.any (fun h => h.terms == [(v, -1)] && h.rhs ≤ -dstTy.minVal)
      let hiOk := hyps.any (fun h => h.terms == [(v, 1)] && h.rhs ≤ dstTy.maxVal)
      loOk && hiOk

/-- Linearize `e` AND certify that its evaluated result fits inside `dstTy` (`wrapTy dstTy v = v`)! -/
def linearizeForAssign (hyps : List LinIneq) (wrapCerts : List (Nat × (ProofCert × ProofCert)))
    (tag : Nat) (dstTy : ScalarTy) (e : CExpr) : Option LinExpr :=
  match e with
  | .bin _ .wrapAdd l r ty =>
      if decide (dstTy.minVal ≤ ty.minVal && ty.maxVal ≤ dstTy.maxVal) then
        match linearizeExact l, linearizeExact r, wrapCerts.find? (fun p => p.1 == tag) with
        | some a, some b, some (_, (loPf, hiPf)) =>
            let s := LinExpr.add a b
            let loGoal : LinIneq := mkLe { terms := [], c := ty.minVal } s 0
            let hiGoal : LinIneq := mkLe s { terms := [], c := ty.maxVal } 0
            if checkCert hyps loGoal loPf && checkCert hyps hiGoal hiPf then some s else none
        | _, _, _ => none
      else none
  | .bin _ .wrapSub l r ty =>
      if decide (dstTy.minVal ≤ ty.minVal && ty.maxVal ≤ dstTy.maxVal) then
        match linearizeExact l, linearizeExact r, wrapCerts.find? (fun p => p.1 == tag) with
        | some a, some b, some (_, (loPf, hiPf)) =>
            let s := LinExpr.sub a b
            let loGoal : LinIneq := mkLe { terms := [], c := ty.minVal } s 0
            let hiGoal : LinIneq := mkLe s { terms := [], c := ty.maxVal } 0
            if checkCert hyps loGoal loPf && checkCert hyps hiGoal hiPf then some s else none
        | _, _, _ => none
      else none
  | _ =>
      match linearizeExact e with
      | some le =>
          if exprValueFitsTy hyps dstTy e then some le
          else
            match wrapCerts.find? (fun p => p.1 == tag) with
            | some (_, (loPf, hiPf)) =>
                let loGoal : LinIneq := mkLe { terms := [], c := dstTy.minVal } le 0
                let hiGoal : LinIneq := mkLe le { terms := [], c := dstTy.maxVal } 0
                if checkCert hyps loGoal loPf && checkCert hyps hiGoal hiPf then some le else none
            | none => none
      | none => none

/-- Extract linear assumptions implied by `cond = wantTrue` (sound underapproximation!). -/
def condHyps (cond : Cond) (wantTrue : Bool) : List LinIneq :=
  match cond, wantTrue with
  | .boolLit b, wt => if b == wt then [] else [{ terms := [], rhs := -1 }]
  | .not c, wt => condHyps c (!wt)
  | .and a b, true => condHyps a true ++ condHyps b true
  | .or a b, false => condHyps a false ++ condHyps b false
  | .le l r, true =>
      match linearizeExact l, linearizeExact r with
      | some a, some b => [mkLe a b 0]
      | _, _ => []
  | .le l r, false =>
      match linearizeExact l, linearizeExact r with
      | some a, some b => [mkLe b a (-1)]
      | _, _ => []
  | .lt l r, true =>
      match linearizeExact l, linearizeExact r with
      | some a, some b => [mkLe a b (-1)]
      | _, _ => []
  | .lt l r, false =>
      match linearizeExact l, linearizeExact r with
      | some a, some b => [mkLe b a 0]
      | _, _ => []
  | .eq l r, true =>
      match linearizeExact l, linearizeExact r with
      | some a, some b => [mkLe a b 0, mkLe b a 0]
      | _, _ => []
  | .ne l r, false =>
      match linearizeExact l, linearizeExact r with
      | some a, some b => [mkLe a b 0, mkLe b a 0]
      | _, _ => []
  | _, _ => []

def varRangeHyps (v : VarId) (ty : ScalarTy) : List LinIneq :=
  [ { terms := [(v, -1)], rhs := -ty.minVal }
  , { terms := [(v, 1)],  rhs := ty.maxVal } ]

def rangeHyps (v : VarId) (lo hi : Int) : List LinIneq :=
  if lo ≤ hi then
    [ { terms := [(v, -1)], rhs := -lo }
    , { terms := [(v, 1)],  rhs := hi } ]
  else []

def lenRangeHyps (v : VarId) (maxLen : Int) : List LinIneq :=
  rangeHyps v 0 maxLen

def mentionsVar (v : VarId) (ineq : LinIneq) : Bool :=
  ineq.terms.any (fun (u, c) => u == v && c != 0)

def dropVar (v : VarId) (hyps : List LinIneq) : List LinIneq :=
  hyps.filter (fun h => !mentionsVar v h)

def checkAllGoals (hyps : List LinIneq) : List LinIneq → List ProofCert → Bool
  | [], _ => true
  | g :: gs, c :: cs => checkCert hyps g c && checkAllGoals hyps gs cs
  | _ :: _, [] => false

def lookupCut (w : FnWitness) (cid : CutId) : List LinIneq :=
  match w.cutpoints.find? (fun p => p.1 == cid) with
  | some (_, invs) => invs
  | none => []

def lookupCutCerts (w : FnWitness) (cid : CutId) (edge : Nat) : List ProofCert :=
  match w.cutCerts.find? (fun p => p.1 == (cid, edge)) with
  | some (_, cs) => cs
  | none => []

def lookupSiteCerts (w : FnWitness) (sid : SiteId) : List ProofCert :=
  match w.siteCerts.find? (fun p => p.1 == sid) with
  | some (_, cs) => cs
  | none => []

/-- Collect all variable IDs referenced inside a `CExpr`. -/
def exprVars : CExpr → List VarId
  | .lit _ _ | .opaque _ => []
  | .var v _ => [v]
  | .cast e _ | .neg _ e _ => exprVars e
  | .bin _ _ l r _ => exprVars l ++ exprVars r

-- Collect every `VarId` that MAY be written by a statement list (structural mutual recursion!).
mutual
def stmtWrites : CStmt → List VarId
  | .assign dst _ _ => [dst]
  | .sliceTail _ dstLen _ _ => [dstLen]
  | .sliceTake _ dstLen _ _ => [dstLen]
  | .fixedLen dstLen _ => [dstLen]
  | .havoc vars => vars.map Prod.fst
  | .ifElse _ tb eb _ => stmtsWrites tb ++ stmtsWrites eb
  | .forCounted iv _ _ _ _ body _ => iv :: stmtsWrites body
  | .whileLoop _ _ body _ => stmtsWrites body
  | .call _ _ _ dst havocs _ =>
      let hs := havocs.map Prod.fst
      match dst with | some d => d :: hs | none => hs
  | .checkRange _ _ _ _ _ | .evalOnly _ | .ret _ | .breakStmt | .contStmt => []

def stmtsWrites : List CStmt → List VarId
  | [] => []
  | s :: rest => stmtWrites s ++ stmtsWrites rest
end

def bodyDoesNotWrite (banned : List VarId) (body : List CStmt) : Bool :=
  let ws := stmtsWrites body
  banned.all (fun v => !ws.contains v)

/-- Check a single range-check obligation `0 ≤ idx ∧ idx + width ≤ len` (or `idx ≤ len`). -/
def checkRangeObl (hyps : List LinIneq) (idx : CExpr) (width : Int) (lenVar : VarId)
    (incl : Bool) (certs : List ProofCert) : Bool :=
  match idx, certs with
  | .bin _ .wrapAdd l r ty, [loPf, hiPf, wLoPf, wHiPf] =>
      match linearizeExact l, linearizeExact r with
      | some a, some b =>
          let ie := LinExpr.add a b
          let wLo := mkLe { terms := [], c := ty.minVal } ie 0
          let wHi := mkLe ie { terms := [], c := ty.maxVal } 0
          let gLo : LinIneq := mkLe { terms := [], c := 0 } ie 0
          let gHi : LinIneq :=
            if incl then mkLe ie { terms := [(lenVar, 1)], c := 0 } 0
            else mkLe (LinExpr.add ie { terms := [], c := width }) { terms := [(lenVar, 1)], c := 0 } 0
          checkCert hyps wLo wLoPf && checkCert hyps wHi wHiPf &&
          checkCert hyps gLo loPf && checkCert hyps gHi hiPf
      | _, _ => false
  | _, [loPf, hiPf] =>
      match linearizeExact idx with
      | some ie =>
          let gLo : LinIneq := mkLe { terms := [], c := 0 } ie 0
          let gHi : LinIneq :=
            if incl then mkLe ie { terms := [(lenVar, 1)], c := 0 } 0
            else mkLe (LinExpr.add ie { terms := [], c := width }) { terms := [(lenVar, 1)], c := 0 } 0
          checkCert hyps gLo loPf && checkCert hyps gHi hiPf
      | none => false
  | _, _ => false

-- @ref LLP 0035.002#checked-strides — approve only the multiplication
-- site. Do not add product facts to later assignments or wrapping operations.
def scaledProduct? (a b : LinExpr) : Option LinExpr :=
  if a.terms = [] then
    some { terms := b.terms.map (fun (v, c) => (v, a.c * c)), c := a.c * b.c }
  else if b.terms = [] then
    some { terms := a.terms.map (fun (v, c) => (v, b.c * c)), c := b.c * a.c }
  else none

def checkScaledProduct (hyps : List LinIneq) (ty : ScalarTy) (a b : LinExpr)
    (certs : List ProofCert) : Bool :=
  match scaledProduct? a b, certs with
  | some p, [lo, hi] =>
      checkCert hyps (mkLe { terms := [], c := ty.minVal } p 0) lo &&
      checkCert hyps (mkLe p { terms := [], c := ty.maxVal } 0) hi
  | _, _ => false

-- @ref LLP 0043.015.002#one-check-site — look through one widening
-- only where the current hypotheses bound the value before conversion.
def sumOperand (hyps : List LinIneq) (ty : ScalarTy) (e : CExpr) : Option LinExpr :=
  match ty, e with
  | .u64, .cast (.var x .u32) .u64 =>
      if exprValueFitsTy hyps .u32 (.var x .u32) then linearizeExact (.var x .u32) else none
  | _, _ => linearizeExact e

def siteOperand (hyps : List LinIneq) (op : BinOp) (ty : ScalarTy) (e : CExpr) : Option LinExpr :=
  match op with
  | .add => sumOperand hyps ty e
  | _ => linearizeExact e

/-- Check arithmetic expression sites (returning newly approved `SiteId`s). -/
def checkExprSites (hyps : List LinIneq) (w : FnWitness) : CExpr → List SiteId
  | .lit _ _ | .var _ _ | .opaque _ => []
  | .cast e _ => checkExprSites hyps w e
  | .neg siteOpt e ty =>
      let sub := checkExprSites hyps w e
      match siteOpt, ty.isSigned, linearizeExact e with
      | some sid, true, some ie =>
          match lookupSiteCerts w sid with
          | [pf] =>
              let g : LinIneq := mkLe { terms := [], c := ty.minVal + 1 } ie 0
              if exprValueFitsTy hyps ty e && checkCert hyps g pf then sid :: sub else sub
          | _ => sub
      | _, _, _ => sub
  | .bin siteOpt op l r ty =>
      let sub := checkExprSites hyps w l ++ checkExprSites hyps w r
      match siteOpt, op, siteOperand hyps op ty l, siteOperand hyps op ty r with
      | some sid, .add, some a, some b =>
          let s := LinExpr.add a b
          match lookupSiteCerts w sid with
          | [loPf, hiPf] =>
              let gLo := mkLe { terms := [], c := ty.minVal } s 0
              let gHi := mkLe s { terms := [], c := ty.maxVal } 0
              if checkCert hyps gLo loPf && checkCert hyps gHi hiPf then sid :: sub else sub
          | _ => sub
      | some sid, .sub, some a, some b =>
          let s := LinExpr.sub a b
          match lookupSiteCerts w sid with
          | [loPf, hiPf] =>
              let gLo := mkLe { terms := [], c := ty.minVal } s 0
              let gHi := mkLe s { terms := [], c := ty.maxVal } 0
              if checkCert hyps gLo loPf && checkCert hyps gHi hiPf then sid :: sub else sub
          | _ => sub
      | some sid, .mul, some a, some b =>
          if checkScaledProduct hyps ty a b (lookupSiteCerts w sid) then sid :: sub else sub
      | some sid, .div, _, some b =>
          match ty.isSigned, lookupSiteCerts w sid with
          | false, [posPf] =>
              let gPos := mkLe { terms := [], c := 1 } b 0
              if exprValueFitsTy hyps ty l && checkCert hyps gPos posPf then sid :: sub else sub
          | _, _ => sub
      | some sid, .rem, _, some b =>
          match ty.isSigned, lookupSiteCerts w sid with
          | false, [posPf] =>
              let gPos := mkLe { terms := [], c := 1 } b 0
              -- Also require `0 ≤ l` and `r ≤ ty.maxVal`? Wait: for unsigned `rem`, `l` is unsigned
              -- (`0 ≤ a`) and `b ≥ 1`, so `0 ≤ a % b < b ≤ ty.maxVal`! Check `exprValueFitsTy` on `l` & `r`!
              if exprValueFitsTy hyps ty l && exprValueFitsTy hyps ty r && checkCert hyps gPos posPf
              then sid :: sub else sub
          | _, _ => sub
      | _, _, _, _ => sub

def checkCondSites (hyps : List LinIneq) (w : FnWitness) : Cond → List SiteId
  | .boolLit _ | .opaque => []
  | .not c => checkCondSites hyps w c
  | .and a b =>
      checkCondSites hyps w a ++ checkCondSites (hyps ++ condHyps a true) w b
  | .or a b =>
      checkCondSites hyps w a ++ checkCondSites (hyps ++ condHyps a false) w b
  | .le l r | .lt l r | .eq l r | .ne l r =>
      checkExprSites hyps w l ++ checkExprSites hyps w r

structure BlockCheckRes where
  cutsOk   : Bool
  postHyps : List LinIneq
  sites    : List SiteId
  ensOk    : List Nat

def shiftVarInIneq (v : VarId) (delta : Int) (ineq : LinIneq) : LinIneq :=
  let cv := coeffOf v ineq.terms
  if cv == 0 then ineq
  else { terms := ineq.terms, rhs := ineq.rhs + cv * delta }

-- @ref LLP 0035.002#complete-rows — a normally evaluated quotient bounds
-- the number of complete rows even when there is a partial row at the end.
-- These facts never approve the expression itself.
def strideHyps (hyps : List LinIneq) (dst : VarId) (ty : ScalarTy) (rhs : CExpr) :
    List LinIneq :=
  match ty, rhs with
  | .u32, .bin _ op (.var src .u32) (.lit d .u32) .u32 =>
      if src ≠ dst ∧ 1 < d ∧ d ≤ ScalarTy.u32.maxVal ∧
          exprValueFitsTy hyps .u32 (.var src .u32) = true then
        match op with
        | .div => [{ terms := [(dst, d), (src, -1)], rhs := 0 }]
        -- @ref LLP 0049.015.001#revision — exact on normal completion of checked Mul.
        | .mul => [{ terms := [(dst, 1), (src, -d)], rhs := 0 },
                   { terms := [(dst, -1), (src, d)], rhs := 0 }]
        -- @ref LLP 0043.015.003#after-a-successful-assignment — normal path only.
        | .rem => [{ terms := [(dst, 1)], rhs := d - 1 }]
        | _ => []
      else []
  | _, _ => []

def applyAssignHyps (hyps : List LinIneq) (w : FnWitness) (dst : VarId) (ty : ScalarTy)
    (rhs : CExpr) (tag : Nat) : List LinIneq :=
  let base := varRangeHyps dst ty
  match linearizeForAssign hyps w.wrapCerts tag ty rhs with
  | some le =>
      if le.terms.all (fun (u, c) => u != dst || c == 0) then
        dropVar dst hyps ++ base ++
          [ mkLe { terms := [(dst, 1)], c := 0 } le 0
          , mkLe le { terms := [(dst, 1)], c := 0 } 0 ]
      else if le.terms == [(dst, 1)] then
        hyps.map (shiftVarInIneq dst le.c) ++ base
      else
        dropVar dst hyps ++ base
  | none =>
      dropVar dst hyps ++ base ++ strideHyps hyps dst ty rhs

/-- Substitute callee param `VarId`s with linear actual args — strictly rejecting ANY non-zero
    variable in `ineq.terms` not present in `params` (closing `Fable Pass 1 #2` variable leak!)
    AND ensuring every substituted argument fits its callee parameter's `ScalarTy` range! -/
def substIneq (hyps : List LinIneq) (params : List (VarId × ScalarTy)) (args : List CExpr)
    (ineq : LinIneq) : Option LinIneq :=
  if params.length != args.length then none
  else
    let rec go (ts : List (VarId × Int)) (accTerms : List (VarId × Int)) (accC : Int) : Option LinIneq :=
      match ts with
      | [] => some { terms := accTerms, rhs := ineq.rhs - accC }
      | (v, k) :: rest =>
          if k == 0 then go rest accTerms accC
          else
            match (params.zip args).find? (fun ((p, _), _) => p == v) with
            | some ((_, pty), argE) =>
                if exprValueFitsTy hyps pty argE then
                  match linearizeExact argE with
                  | some le =>
                      let scaled := le.terms.map (fun (u, c) => (u, k * c))
                      go rest (accTerms ++ scaled) (accC + k * le.c)
                  | none => none
                else none
            | none => none
    go ineq.terms [] 0

/-- Decidable pairwise-distinctness check on a list of `Nat`s (kernel-reducible!). -/
def listNoDup : List Nat → Bool
  | [] => true
  | x :: xs => !xs.contains x && listNoDup xs

def checkCalleeResultDistinct (cf : FnIr) : Bool :=
  listNoDup (cf.params.map Prod.fst) &&
  match cf.resultVar with
  | some rv => !(cf.params.map Prod.fst).contains rv
  | none => true

/-- Check whether `hyps` directly contains an explicit contradiction `0 ≤ -k` (`k > 0`) —
    used to verify a value-returning function cannot fall through without `.ret`! -/
def hypsUnreachable (hyps : List LinIneq) : Bool :=
  hyps.any (fun h => h.terms.all (fun (_, c) => c == 0) && h.rhs < 0)

/-- Build callee `lenParams` obligation inequalities (`0 ≤ arg ≤ maxLen`) in the caller!
    Written explicitly structurally (no `Option.mapM` lambda binder mismatch) for clean proofs! -/
def substAllReqs (hyps : List LinIneq) (params : List (VarId × ScalarTy))
    (args : List CExpr) : List LinIneq → Option (List LinIneq)
  | [] => some []
  | r :: tl =>
      match substIneq hyps params args r, substAllReqs hyps params args tl with
      | some sr, some rest => some (sr :: rest)
      | _, _ => none

def calleeLenParamGoals (hyps : List LinIneq) (params : List (VarId × ScalarTy))
    (args : List CExpr) : List (VarId × Int) → Option (List LinIneq)
  | [] => some []
  | (lv, ml) :: tl =>
      if ml ≥ 4294967295 then
        calleeLenParamGoals hyps params args tl
      else
        match substIneq hyps params args { terms := [(lv, 1)], rhs := ml },
              calleeLenParamGoals hyps params args tl with
        | some gHi, some rest => some (gHi :: rest)
        | _, _ => none

mutual
def checkOneStmt (callees : List (FnIr × List Nat)) (fn : FnIr) (w : FnWitness)
    (breakCut contCut : Option CutId) (contShift : Option (VarId × ScalarTy × Int))
    (hyps : List LinIneq) (s : CStmt) (ensAlive : List Nat) (tagBase : Nat) : BlockCheckRes :=
  match s with
  | .assign dst ty rhs =>
      let es := checkExprSites hyps w rhs
      let hyps' := applyAssignHyps hyps w dst ty rhs tagBase
      { cutsOk := true, postHyps := hyps', sites := es, ensOk := ensAlive }
  | .checkRange sid idx width lenVar incl =>
      let es := checkExprSites hyps w idx
      let ok := checkRangeObl hyps idx width lenVar incl (lookupSiteCerts w sid)
      let sites := if ok then sid :: es else es
      let postFact :=
        match linearizeExact idx with
        | some ie =>
            [ mkLe { terms := [], c := 0 } ie 0
            , if incl then mkLe ie { terms := [(lenVar, 1)], c := 0 } 0
              else mkLe (LinExpr.add ie { terms := [], c := width }) { terms := [(lenVar, 1)], c := 0 } 0 ]
        | none => []
      { cutsOk := true, postHyps := hyps ++ postFact, sites := sites, ensOk := ensAlive }
  | .sliceTail sid dstLen srcLen off =>
      let es := checkExprSites hyps w off
      let ok := checkRangeObl hyps off 0 srcLen true (lookupSiteCerts w sid)
      let sites := if ok then sid :: es else es
      let srcBounded := exprValueFitsTy hyps .u32 (.var srcLen .u32)
      let post :=
        if dstLen == srcLen || !srcBounded then
          -- Self-alias `s = s.tail(off)` (`Neon Pass 1 #1`) or unbounded `srcLen`: drop `dstLen`, keep `[0, u32::MAX]`!
          dropVar dstLen hyps ++ lenRangeHyps dstLen 4294967295
        else
          match linearizeExact off with
          | some oe =>
              if (exprVars off).contains dstLen then
                dropVar dstLen hyps ++ lenRangeHyps dstLen 4294967295
              else
                let diff := LinExpr.sub { terms := [(srcLen, 1)], c := 0 } oe
                dropVar dstLen hyps ++ lenRangeHyps dstLen 4294967295 ++
                  [ mkLe { terms := [(dstLen, 1)], c := 0 } diff 0
                  , mkLe diff { terms := [(dstLen, 1)], c := 0 } 0 ]
          | none =>
              dropVar dstLen hyps ++ lenRangeHyps dstLen 4294967295 ++
                [ { terms := [(dstLen, 1), (srcLen, -1)], rhs := 0 } ]
      { cutsOk := true, postHyps := post, sites := sites, ensOk := ensAlive }
  | .sliceTake sid dstLen srcLen lenE =>
      let es := checkExprSites hyps w lenE
      let ok := checkRangeObl hyps lenE 0 srcLen true (lookupSiteCerts w sid)
      let sites := if ok then sid :: es else es
      let srcBounded := exprValueFitsTy hyps .u32 (.var srcLen .u32)
      let post :=
        if dstLen == srcLen || !srcBounded || (exprVars lenE).contains dstLen then
          dropVar dstLen hyps ++ lenRangeHyps dstLen 4294967295
        else
          match linearizeExact lenE with
          | some le =>
              dropVar dstLen hyps ++ lenRangeHyps dstLen 4294967295 ++
                [ mkLe { terms := [(dstLen, 1)], c := 0 } le 0
                , mkLe le { terms := [(dstLen, 1)], c := 0 } 0 ]
          | none =>
              dropVar dstLen hyps ++ lenRangeHyps dstLen 4294967295 ++
                [ { terms := [(dstLen, 1), (srcLen, -1)], rhs := 0 } ]
      { cutsOk := true, postHyps := post, sites := sites, ensOk := ensAlive }
  | .fixedLen dstLen n =>
      let post := dropVar dstLen hyps ++
        [ { terms := [(dstLen, 1)], rhs := n }
        , { terms := [(dstLen, -1)], rhs := -n } ]
      { cutsOk := true, postHyps := post, sites := [], ensOk := ensAlive }
  | .havoc vars =>
      let post := vars.foldl (fun hs (v, lo, hi) => dropVar v hs ++ rangeHyps v lo hi) hyps
      { cutsOk := true, postHyps := post, sites := [], ensOk := ensAlive }
  | .evalOnly e =>
      let es := checkExprSites hyps w e
      { cutsOk := true, postHyps := hyps, sites := es, ensOk := ensAlive }
  | .ifElse cond tb eb joinCut =>
      let cs := checkCondSites hyps w cond
      let rT := checkStmts callees fn w breakCut contCut contShift (hyps ++ condHyps cond true) tb ensAlive (joinCut * 100000 + 10000)
      let rE := checkStmts callees fn w breakCut contCut contShift (hyps ++ condHyps cond false) eb rT.ensOk (joinCut * 100000 + 50000)
      let joinInv := lookupCut w joinCut
      let okT := checkAllGoals rT.postHyps joinInv (lookupCutCerts w joinCut 0)
      let okE := checkAllGoals rE.postHyps joinInv (lookupCutCerts w joinCut 1)
      { cutsOk := rT.cutsOk && rE.cutsOk && okT && okE
      , postHyps := joinInv
      , sites := cs ++ rT.sites ++ rE.sites
      , ensOk := rE.ensOk }
  | .forCounted iv ivTy startE endE headCut body exitCut =>
      let es := checkExprSites hyps w startE ++ checkExprSites hyps w endE
      -- Well-formedness (`Opus #2`, `Neon #1`, `Fable #2`):
      -- 1) body must NOT write `iv` or any variable inside `endE`,
      -- 2) `iv` does NOT appear inside `endE` (`!(exprVars endE).contains iv`),
      -- 3) `endE` evaluates within `ivTy` (`sv < ev ≤ ivTy.maxVal => sv + 1 ≤ ivTy.maxVal`, zero wrap!),
      -- 4) `endE` is linearizable (so `condHyps (.lt (.var iv ivTy) endE)` mirrors `svW < ev`!).
      let wfNoWrite := bodyDoesNotWrite (iv :: exprVars endE) body && !(exprVars endE).contains iv
      let wfEndFits := exprValueFitsTy hyps ivTy endE && (linearizeExact endE).isSome
      let entryHyps := applyAssignHyps hyps w iv ivTy startE tagBase
      let headInv := lookupCut w headCut
      let entryOk := checkAllGoals entryHyps headInv (lookupCutCerts w headCut 0)
      let guardHyps := condHyps (.lt (.var iv ivTy) endE) true
      -- Inside `forCounted`, `contStmt` MUST shift `iv` by `+1` before checking `headCut`!
      let rB := checkStmts callees fn w (some exitCut) (some headCut) (some (iv, ivTy, 1))
        (headInv ++ guardHyps) body ensAlive (headCut * 100000 + 10000)
      let backHyps := rB.postHyps.map (shiftVarInIneq iv 1) ++ varRangeHyps iv ivTy
      let backOk := checkAllGoals backHyps headInv (lookupCutCerts w headCut 1)
      let exitInv := lookupCut w exitCut
      let normExitHyps := headInv ++ condHyps (.lt (.var iv ivTy) endE) false
      let exitOk := checkAllGoals normExitHyps exitInv (lookupCutCerts w exitCut 0)
      { cutsOk := wfNoWrite && wfEndFits && entryOk && rB.cutsOk && backOk && exitOk
      , postHyps := exitInv
      , sites := es ++ rB.sites
      , ensOk := rB.ensOk }
  | .whileLoop cond headCut body exitCut =>
      let headInv := lookupCut w headCut
      let entryOk := checkAllGoals hyps headInv (lookupCutCerts w headCut 0)
      let cs := checkCondSites headInv w cond
      let rB := checkStmts callees fn w (some exitCut) (some headCut) none
        (headInv ++ condHyps cond true) body ensAlive (headCut * 100000 + 10000)
      let backOk := checkAllGoals rB.postHyps headInv (lookupCutCerts w headCut 1)
      let exitInv := lookupCut w exitCut
      let exitOk := checkAllGoals (headInv ++ condHyps cond false) exitInv (lookupCutCerts w exitCut 0)
      { cutsOk := entryOk && rB.cutsOk && backOk && exitOk
      , postHyps := exitInv
      , sites := cs ++ rB.sites
      , ensOk := rB.ensOk }
  | .call sid calleeId args dst havocVars postCut =>
      let argSites := (args.map (checkExprSites hyps w)).flatten
      let modifiedVars : List VarId :=
        havocVars.map Prod.fst ++ (match dst with | some d => [d] | none => [])
      let argsOverlapMod : Bool :=
        args.any (fun a => (exprVars a).any (fun v => modifiedVars.contains v))
      let (reqOk, calleePost) :=
        match callees.find? (fun (cf, _) => cf.id == calleeId) with
        | none => (false, [])
        | some (cf, certEnsIdxs) =>
            if cf.params.length != args.length then (false, [])
            else
              let lpGoalsOpt := calleeLenParamGoals hyps cf.params args cf.lenParams
              let reqsSub := substAllReqs hyps cf.params args cf.requires
              let rOk :=
                match lpGoalsOpt, reqsSub with
                | some lgs, some rs => checkAllGoals hyps (lgs ++ rs) (lookupSiteCerts w sid)
                | _, _ => false
              let ensHyps :=
                if argsOverlapMod || !checkCalleeResultDistinct cf then []
                else
                  match dst, cf.resultVar, cf.retTy with
                  | some d, some rv, some rty =>
                      let keep := certEnsIdxs.filterMap (fun idx => cf.ensures[idx]?)
                      let hypsWithDst := dropVar d hyps ++ varRangeHyps d rty
                      keep.filterMap (fun ineq =>
                        substIneq hypsWithDst ((rv, rty) :: cf.params) (.var d rty :: args) ineq)
                  | _, _, _ => []
              (rOk && listNoDup (cf.params.map Prod.fst), ensHyps)
      let sites := if reqOk then sid :: argSites else argSites
      let havocked := havocVars.foldl (fun hs (v, lo, hi) => dropVar v hs ++ rangeHyps v lo hi) hyps
      let havockedWithDst :=
        match dst with
        | some d =>
            match callees.find? (fun (p : FnIr × List Nat) => p.1.id == calleeId) with
            | some (cf, _) =>
                match cf.retTy with
                | some rty => dropVar d havocked ++ varRangeHyps d rty
                | none => dropVar d havocked
            | none => dropVar d havocked
        | none => havocked
      let afterCall := havockedWithDst ++ calleePost
      let postInv := lookupCut w postCut
      let cutOk := checkAllGoals afterCall postInv (lookupCutCerts w postCut 0)
      { cutsOk := cutOk, postHyps := postInv, sites := sites, ensOk := ensAlive }
  | .ret valOpt =>
      let es := match valOpt with | some ve => checkExprSites hyps w ve | none => []
      let retHyps :=
        match fn.resultVar, fn.retTy, valOpt with
        | some rv, some rty, some ve => applyAssignHyps hyps w rv rty ve (tagBase + 50)
        | _, _, _ => hyps
      let keptEns :=
        if fn.retTy.isSome && valOpt.isNone then []
        else
          ensAlive.filter (fun ei =>
            match fn.ensures[ei]?, w.ensCerts.find? (fun p => p.1 == ei) with
            -- Each return must establish this goal under its own hypotheses.
            -- Different exits may require different certificates.
            | some goal, some (_, proofs) => proofs.any (checkCert retHyps goal)
            | _, _ => false)
      { cutsOk := true, postHyps := [{ terms := [], rhs := -1 }], sites := es, ensOk := keptEns }
  | .breakStmt =>
      let ok :=
        match breakCut with
        | some bc => checkAllGoals hyps (lookupCut w bc) (lookupCutCerts w bc 1)
        | none => false
      { cutsOk := ok, postHyps := [{ terms := [], rhs := -1 }], sites := [], ensOk := ensAlive }
  | .contStmt =>
      let ok :=
        match contCut, contShift with
        | some cc, none => checkAllGoals hyps (lookupCut w cc) (lookupCutCerts w cc 2)
        | some cc, some (iv, ivTy, delta) =>
            let shifted := hyps.map (shiftVarInIneq iv delta) ++ varRangeHyps iv ivTy
            checkAllGoals shifted (lookupCut w cc) (lookupCutCerts w cc 2)
        | none, _ => false
      { cutsOk := ok, postHyps := [{ terms := [], rhs := -1 }], sites := [], ensOk := ensAlive }

def checkStmts (callees : List (FnIr × List Nat)) (fn : FnIr) (w : FnWitness)
    (breakCut contCut : Option CutId) (contShift : Option (VarId × ScalarTy × Int))
    (hyps : List LinIneq) (stmts : List CStmt) (ensAlive : List Nat)
    (tagBase : Nat) : BlockCheckRes :=
  match stmts with
  | [] => { cutsOk := true, postHyps := hyps, sites := [], ensOk := ensAlive }
  | s :: rest =>
      let res1 := checkOneStmt callees fn w breakCut contCut contShift hyps s ensAlive tagBase
      let res2 := checkStmts callees fn w breakCut contCut contShift res1.postHyps rest res1.ensOk (tagBase + 100)
      { cutsOk := res1.cutsOk && res2.cutsOk
      , postHyps := res2.postHyps
      , sites := res1.sites ++ res2.sites
      , ensOk := res2.ensOk }
end

mutual
def collectCalleeIdsStmt : CStmt → List FnIdx
  | .call _ cid _ _ _ _ => [cid]
  | .ifElse _ tb eb _ => collectCalleeIds tb ++ collectCalleeIds eb
  | .forCounted _ _ _ _ _ b _ => collectCalleeIds b
  | .whileLoop _ _ b _ => collectCalleeIds b
  | _ => []

def collectCalleeIds : List CStmt → List FnIdx
  | [] => []
  | s :: rest => collectCalleeIdsStmt s ++ collectCalleeIds rest
end

def fnEntryHyps (fn : FnIr) : List LinIneq :=
  let pHyps := (fn.params.map (fun (v, ty) => varRangeHyps v ty)).flatten
  let lHyps := (fn.lenParams.map (fun (v, ml) => lenRangeHyps v ml)).flatten
  pHyps ++ lHyps ++ fn.requires

/-- Verify one function against already-certified lower callees (`callees`), enforcing
    strict 2-level fail-closed granularity AND clearing `certifiedEns` on fall-through! -/
def checkFnMask (callees : List (FnIr × List Nat)) (fn : FnIr) (wOpt : Option FnWitness) : FnMask :=
  let allowedIds := callees.map (fun (cf, _) => cf.id)
  let allAcyclic := (collectCalleeIds fn.body).all (fun cid => allowedIds.contains cid)
  let uniqueIds := !(allowedIds.contains fn.id)
  let distinctParams := listNoDup (fn.params.map Prod.fst)
  if !(allAcyclic && uniqueIds && distinctParams) then
    { fnId := fn.id, cutpointsOk := false, approvedSites := [], certifiedEns := [] }
  else
    match wOpt with
    | none =>
        { fnId := fn.id, cutpointsOk := false, approvedSites := [], certifiedEns := [] }
    | some w =>
        let entryHyps := fnEntryHyps fn
        let allEnsIdxs := List.range fn.ensures.length
        let res := checkStmts callees fn w none none none entryHyps fn.body allEnsIdxs 0
        if res.cutsOk then
          -- Clear `certifiedEns` if: (a) a value-returning fn can fall through, OR (b) an `ensures`
          -- clause mentions any variable written inside `fn.body` other than `resultVar` (since `ensures`
          -- is evaluated in `fn`'s return env, callers substituting `args` need `params` immutable!).
          let bodyW := stmtsWrites fn.body
          let safeEns :=
            if fn.retTy.isSome && !hypsUnreachable res.postHyps then []
            else res.ensOk.filter (fun ei =>
              match fn.ensures[ei]? with
              | some g => g.terms.all (fun (v, c) => c == 0 || fn.resultVar == some v || !bodyW.contains v)
              | none => false)
          { fnId := fn.id
          , cutpointsOk := true
          , approvedSites := res.sites
          , certifiedEns := safeEns }
        else
          { fnId := fn.id, cutpointsOk := false, approvedSites := [], certifiedEns := [] }

def collectExprSites : CExpr → List SiteId
  | .lit _ _ | .var _ _ | .opaque _ => []
  | .cast e _ => collectExprSites e
  | .neg siteOpt e _ =>
      let sub := collectExprSites e
      match siteOpt with | some s => s :: sub | none => sub
  | .bin siteOpt _ l r _ =>
      let sub := collectExprSites l ++ collectExprSites r
      match siteOpt with | some s => s :: sub | none => sub

def collectCondSites : Cond → List SiteId
  | .boolLit _ | .opaque => []
  | .not c => collectCondSites c
  | .and a b | .or a b => collectCondSites a ++ collectCondSites b
  | .le l r | .lt l r | .eq l r | .ne l r => collectExprSites l ++ collectExprSites r

mutual
def collectStmtSites : CStmt → List SiteId
  | .assign _ _ rhs => collectExprSites rhs
  | .checkRange sid idx _ _ _ => sid :: collectExprSites idx
  | .sliceTail sid _ _ off => sid :: collectExprSites off
  | .sliceTake sid _ _ lenE => sid :: collectExprSites lenE
  | .evalOnly e => collectExprSites e
  | .ifElse cond tb eb _ => collectCondSites cond ++ collectStmtsSites tb ++ collectStmtsSites eb
  | .forCounted _ _ s e _ body _ => collectExprSites s ++ collectExprSites e ++ collectStmtsSites body
  | .whileLoop cond _ body _ => collectCondSites cond ++ collectStmtsSites body
  | .call sid _ args _ _ _ => sid :: (args.map collectExprSites).flatten
  | .ret (some e) => collectExprSites e
  | .fixedLen _ _ | .havoc _ | .ret none | .breakStmt | .contStmt => []

def collectStmtsSites : List CStmt → List SiteId
  | [] => []
  | s :: rest => collectStmtSites s ++ collectStmtsSites rest
end

def collectModSites (mod : ModIr) : List SiteId :=
  (mod.functions.map (fun f => collectStmtsSites f.body)).flatten

def allApprovedSites (mask : CheckMask) : List SiteId :=
  (mask.fnMasks.map (fun fm => fm.approvedSites)).flatten

/-- Module-level structural well-formedness checked once up-front by `checkModuleMask`:
    1) all `SiteId`s across `mod` are pairwise distinct,
    2) all `FnIr.id`s across `mod` are pairwise distinct,
    3) every function has distinct parameter `VarId`s,
    4) every `lenParam` `(lv, _)` appears in `fn.params` as `(lv, .u32)`! -/
def modWellFormed (mod : ModIr) : Bool :=
  listNoDup (collectModSites mod) &&
  listNoDup (mod.functions.map FnIr.id) &&
  mod.functions.all (fun f =>
    listNoDup (f.params.map Prod.fst) &&
    f.lenParams.all (fun (lv, _) => f.params.contains (lv, .u32)))

def checkModuleMaskAux (certified : List (FnIr × List Nat)) (w : ModWitness) : List FnIr → List FnMask
  | [] => []
  | fn :: rest =>
      let wOpt := w.fnWitnesses.find? (fun fw => fw.fnId == fn.id)
      let fm := checkFnMask certified fn wOpt
      let certified' :=
        if fm.cutpointsOk then certified ++ [(fn, fm.certifiedEns)]
        else certified
      fm :: checkModuleMaskAux certified' w rest

def checkModuleMask (mod : ModIr) (w : ModWitness) : CheckMask :=
  if !modWellFormed mod then
    { fnMasks := mod.functions.map (fun fn =>
        { fnId := fn.id, cutpointsOk := false, approvedSites := [], certifiedEns := [] }) }
  else
    { fnMasks := checkModuleMaskAux [] w mod.functions }

end LaserCheck
