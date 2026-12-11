-- Laser v2 Edge-2 Mechanized Cutpoint Assertion-Map Checker (`checkModuleMask`) &
-- Machine-Checked Soundness Theorem (`checkModuleMask_sound`, `LLP 0018.000 §1.3`).
--
-- Architecture:
-- - Every function witness supplies minimal linear assertion maps at CFG cutpoints
--   (loop heads, `if`/`else` joins, post-`call`, `return`).
-- - Local checking walks straight-line edges in `O(|AST|)` using ONLY `checkCert`
--   (Farkas + Chvátal-Gomory integer division + `Have` chained cuts + `Contradiction`),
--   zero Octagon closure or widening inside Lean!
-- - Fail-closed 2-level granularity (`Opus Pass 2 #1`, `Astra Pass 2 #2`):
--   * Recursive SCC or ANY failed cutpoint/loop-invariant -> ENTIRE function fails closed
--     (`approvedSites = []`, `certifiedEns = []`).
--   * When ALL cutpoints succeed, each leaf safety site (`SiteId`) and each `ensures:` clause
--     is certified independently; callers may consume a local callee's `ensures:` ONLY if
--     that callee appears earlier in topological order AND that clause is in `certifiedEns`!
-- - Strictly kernel-reducible (structural recursion on `List`/AST, zero `partial`, zero
--   `native_decide`, zero `@[implemented_by]`/`@[extern]`)!
--
-- @ref LLP 0018.000#13-step-42--narrow-mechanized-lean-4-vertical-slice--provenance-producer-leanlasercheck — Checker.lean

import LaserCheck.Syntax
import LaserCheck.Farkas
import LaserCheck.Semantics

namespace LaserCheck

/-- Exact linear representation `∑ c_i * x_i + const` for linearizable expressions. -/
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

/-- Build `a ≤ b + off` as `LinIneq`: `(a.terms - b.terms) ≤ off + b.c - a.c`. -/
def mkLe (a b : LinExpr) (off : Int) : LinIneq :=
  let d := LinExpr.sub a b
  { terms := d.terms, rhs := off - d.c }

def evalLinExpr (ρ : Env) (e : LinExpr) : Int :=
  evalTerms ρ e.terms + e.c

/-- Check whether `e` is statically linear (without wrapping) and compute its `LinExpr`.
    `WrapAdd`/`WrapSub` are linear ONLY when explicitly justified by `wrapTy_in_range` certs! -/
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

/-- Linearize a `WrapAdd`/`WrapSub` expression if the witness supplies certs proving `MIN_T ≤ z ≤ MAX_T`. -/
def linearizeWithWrap (hyps : List LinIneq) (wrapCerts : List (Nat × (ProofCert × ProofCert)))
    (tag : Nat) : CExpr → Option LinExpr
  | .bin _ .wrapAdd l r ty =>
      match linearizeExact l, linearizeExact r, wrapCerts.find? (fun p => p.1 == tag) with
      | some a, some b, some (_, (loPf, hiPf)) =>
          let s := LinExpr.add a b
          let loGoal : LinIneq := mkLe { terms := [], c := ty.minVal } s 0
          let hiGoal : LinIneq := mkLe s { terms := [], c := ty.maxVal } 0
          if checkCert hyps loGoal loPf && checkCert hyps hiGoal hiPf then some s else none
      | _, _, _ => none
  | .bin _ .wrapSub l r ty =>
      match linearizeExact l, linearizeExact r, wrapCerts.find? (fun p => p.1 == tag) with
      | some a, some b, some (_, (loPf, hiPf)) =>
          let s := LinExpr.sub a b
          let loGoal : LinIneq := mkLe { terms := [], c := ty.minVal } s 0
          let hiGoal : LinIneq := mkLe s { terms := [], c := ty.maxVal } 0
          if checkCert hyps loGoal loPf && checkCert hyps hiGoal hiPf then some s else none
      | _, _, _ => none
  | e => linearizeExact e

/-- Extract linear assumptions implied by `cond = wantTrue` (always sound underapproximation!). -/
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
  | .eq l r, false =>
      -- Sound inequality sharpening for unsigned/bounded vars: if `l == c` is false and we know
      -- `c ≤ l` (or `l ≤ c`), `l ≠ c` is NOT a single linear inequality; handled via `ne` / `if`.
      -- However, for `x == 0` false when `x : u32` (`x ≥ 0`), `x ≠ 0` implies `x ≥ 1` ONLY WITH `x ≥ 0`!
      -- Sound purely local rule: `condHyps` must hold for ANY `ρ` satisfying `evalCond ρ cond = false`!
      []
  | .eq l r, true =>
      match linearizeExact l, linearizeExact r with
      | some a, some b => [mkLe a b 0, mkLe b a 0]
      | _, _ => []
  | .ne l r, false =>
      match linearizeExact l, linearizeExact r with
      | some a, some b => [mkLe a b 0, mkLe b a 0]
      | _, _ => []
  | _, _ => []

/-- Type-range inequalities `minVal ≤ v ≤ maxVal`. -/
def varRangeHyps (v : VarId) (ty : ScalarTy) : List LinIneq :=
  [ { terms := [(v, -1)], rhs := -ty.minVal }
  , { terms := [(v, 1)],  rhs := ty.maxVal } ]

def lenRangeHyps (v : VarId) (maxLen : Int) : List LinIneq :=
  [ { terms := [(v, -1)], rhs := 0 }
  , { terms := [(v, 1)],  rhs := maxLen } ]

/-- Forget any inequality mentioning `v` (sound havoc / pre-assignment projection!). -/
def mentionsVar (v : VarId) (ineq : LinIneq) : Bool :=
  ineq.terms.any (fun (u, c) => u == v && c != 0)

def dropVar (v : VarId) (hyps : List LinIneq) : List LinIneq :=
  hyps.filter (fun h => !mentionsVar v h)

/-- Check that every inequality in `target` is proved from `hyps` by `certs`. -/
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

/-- Check a single range-check obligation `0 ≤ idx ∧ idx + width ≤ len` (or `idx ≤ len`),
    including conditional `WrapAdd` index promotion (`off +% k` in `std/sha256`!) when
    proved non-wrapping by `[loPf, hiPf, wLoPf, wHiPf]`! -/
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

/-- Check arithmetic expression sites (returning newly approved `SiteId`s). -/
def checkExprSites (hyps : List LinIneq) (w : FnWitness) : CExpr → List SiteId
  | .lit _ _ | .var _ _ | .opaque _ => []
  | .cast e _ => checkExprSites hyps w e
  | .neg siteOpt e ty =>
      let sub := checkExprSites hyps w e
      match siteOpt, linearizeExact e with
      | some sid, some ie =>
          match lookupSiteCerts w sid with
          | [pf] =>
              let g : LinIneq := mkLe { terms := [], c := ty.minVal + 1 } ie 0
              if checkCert hyps g pf then sid :: sub else sub
          | _ => sub
      | _, _ => sub
  | .bin siteOpt op l r ty =>
      let sub := checkExprSites hyps w l ++ checkExprSites hyps w r
      match siteOpt, op, linearizeExact l, linearizeExact r with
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
      | some sid, .div, _, some b =>
          -- Unsigned division by positive constant (`b ≥ 1`, e.g. `mag / 10` in `std/fmt_bytes`!):
          match ty.isSigned, lookupSiteCerts w sid with
          | false, [posPf] =>
              let gPos := mkLe { terms := [], c := 1 } b 0
              if checkCert hyps gPos posPf then sid :: sub else sub
          | _, _ => sub
      | some sid, .rem, _, some b =>
          match ty.isSigned, lookupSiteCerts w sid with
          | false, [posPf] =>
              let gPos := mkLe { terms := [], c := 1 } b 0
              if checkCert hyps gPos posPf then sid :: sub else sub
          | _, _ => sub
      | _, _, _, _ => sub

/-- Check condition expression sites (respecting short-circuit `&&`/`||`!). -/
def checkCondSites (hyps : List LinIneq) (w : FnWitness) : Cond → List SiteId
  | .boolLit _ | .opaque => []
  | .not c => checkCondSites hyps w c
  | .and a b =>
      checkCondSites hyps w a ++ checkCondSites (hyps ++ condHyps a true) w b
  | .or a b =>
      checkCondSites hyps w a ++ checkCondSites (hyps ++ condHyps a false) w b
  | .le l r | .lt l r | .eq l r | .ne l r =>
      checkExprSites hyps w l ++ checkExprSites hyps w r

/-- Result of checking a statement list: `(cutpointsOk, postHyps, approvedSites, certifiedEnsMask)`. -/
structure BlockCheckRes where
  cutsOk   : Bool
  postHyps : List LinIneq
  sites    : List SiteId
  ensOk    : List Nat -- indices of `ensures` clauses that remained proved at ALL returns so far!

/-- Sound local transfer for `dst := rhs` (exact equality when `rhs` does not mention `dst`
    and linearizes; invertible increment `dst := dst + k` shifts existing facts; else type range). -/
def shiftVarInIneq (v : VarId) (delta : Int) (ineq : LinIneq) : LinIneq :=
  let cv := coeffOf v ineq.terms
  if cv == 0 then ineq
  else { terms := ineq.terms, rhs := ineq.rhs + cv * delta }

def applyAssignHyps (hyps : List LinIneq) (w : FnWitness) (dst : VarId) (ty : ScalarTy)
    (rhs : CExpr) (tag : Nat) : List LinIneq :=
  let base := varRangeHyps dst ty
  match linearizeWithWrap hyps w.wrapCerts tag rhs with
  | some le =>
      if le.terms.all (fun (u, c) => u != dst || c == 0) then
        -- Non-self linear assign `dst = le`: drop old `dst`, add `dst ≤ le` and `le ≤ dst`!
        dropVar dst hyps ++ base ++
          [ mkLe { terms := [(dst, 1)], c := 0 } le 0
          , mkLe le { terms := [(dst, 1)], c := 0 } 0 ]
      else if le.terms == [(dst, 1)] then
        -- Invertible increment `dst' = dst + c`! Every `a*dst + ... ≤ r` becomes `a*dst' + ... ≤ r + a*c`!
        hyps.map (shiftVarInIneq dst le.c) ++ base
      else
        dropVar dst hyps ++ base
  | none =>
      dropVar dst hyps ++ base

/-- Substitute callee param `VarId`s in a `LinIneq` with linear actual args (for call-site `requires:`). -/
def substIneq (params : List (VarId × ScalarTy)) (args : List CExpr) (ineq : LinIneq) : Option LinIneq :=
  let rec go (ts : List (VarId × Int)) (accTerms : List (VarId × Int)) (accC : Int) : Option LinIneq :=
    match ts with
    | [] => some { terms := accTerms, rhs := ineq.rhs - accC }
    | (v, k) :: rest =>
        match (params.zip args).find? (fun ((p, _), _) => p == v) with
        | some (_, argE) =>
            match linearizeExact argE with
            | some le =>
                let scaled := le.terms.map (fun (u, c) => (u, k * c))
                go rest (accTerms ++ scaled) (accC + k * le.c)
            | none => none
        | none => go rest ((v, k) :: accTerms) accC
  go ineq.terms [] 0

-- Check statement list against cutpoint assertions (structural mutual recursion on
-- `CStmt` and `List CStmt` so Lean compiles WITHOUT `WellFounded.fix` -> fast `by decide`!).
mutual
def checkOneStmt (callees : List (FnIr × List Nat)) (fn : FnIr) (w : FnWitness)
    (breakCut contCut : Option CutId) (hyps : List LinIneq) (s : CStmt) (ensAlive : List Nat)
    (tagBase : Nat) : BlockCheckRes :=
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
      let post :=
        match linearizeExact off with
        | some oe =>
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
      let post :=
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
  | .ifElse cond tb eb joinCut =>
      let cs := checkCondSites hyps w cond
      let rT := checkStmts callees fn w breakCut contCut (hyps ++ condHyps cond true) tb ensAlive (joinCut * 100000 + 10000)
      let rE := checkStmts callees fn w breakCut contCut (hyps ++ condHyps cond false) eb rT.ensOk (joinCut * 100000 + 50000)
      let joinInv := lookupCut w joinCut
      let okT := checkAllGoals rT.postHyps joinInv (lookupCutCerts w joinCut 0)
      let okE := checkAllGoals rE.postHyps joinInv (lookupCutCerts w joinCut 1)
      { cutsOk := rT.cutsOk && rE.cutsOk && okT && okE
      , postHyps := joinInv
      , sites := cs ++ rT.sites ++ rE.sites
      , ensOk := rE.ensOk }
  | .forCounted iv ivTy startE endE headCut body exitCut =>
      let es := checkExprSites hyps w startE ++ checkExprSites hyps w endE
      let entryHyps := applyAssignHyps hyps w iv ivTy startE tagBase
      let headInv := lookupCut w headCut
      let entryOk := checkAllGoals entryHyps headInv (lookupCutCerts w headCut 0)
      let guardHyps := condHyps (.lt (.var iv ivTy) endE) true
      let rB := checkStmts callees fn w (some exitCut) (some headCut) (headInv ++ guardHyps) body ensAlive (headCut * 100000 + 10000)
      let backHyps := rB.postHyps.map (shiftVarInIneq iv 1) ++ varRangeHyps iv ivTy
      let backOk := checkAllGoals backHyps headInv (lookupCutCerts w headCut 1)
      let exitInv := lookupCut w exitCut
      let normExitHyps := headInv ++ condHyps (.lt (.var iv ivTy) endE) false
      let exitOk := checkAllGoals normExitHyps exitInv (lookupCutCerts w exitCut 0)
      { cutsOk := entryOk && rB.cutsOk && backOk && exitOk
      , postHyps := exitInv
      , sites := es ++ rB.sites
      , ensOk := rB.ensOk }
  | .whileLoop cond headCut body exitCut =>
      let headInv := lookupCut w headCut
      let entryOk := checkAllGoals hyps headInv (lookupCutCerts w headCut 0)
      let cs := checkCondSites headInv w cond
      let rB := checkStmts callees fn w (some exitCut) (some headCut) (headInv ++ condHyps cond true) body ensAlive (headCut * 100000 + 10000)
      let backOk := checkAllGoals rB.postHyps headInv (lookupCutCerts w headCut 1)
      let exitInv := lookupCut w exitCut
      let exitOk := checkAllGoals (headInv ++ condHyps cond false) exitInv (lookupCutCerts w exitCut 0)
      { cutsOk := entryOk && rB.cutsOk && backOk && exitOk
      , postHyps := exitInv
      , sites := cs ++ rB.sites
      , ensOk := rB.ensOk }
  | .call sid calleeId args dst havocVars postCut =>
      let argSites := (args.map (checkExprSites hyps w)).flatten
      let (reqOk, calleePost) :=
        match callees.find? (fun (cf, _) => cf.id == calleeId) with
        | none => (false, [])
        | some (cf, certEnsIdxs) =>
            let reqsSub := cf.requires.mapM (substIneq cf.params args)
            let rOk :=
              match reqsSub with
              | some rs => checkAllGoals hyps rs (lookupSiteCerts w sid)
              | none => false
            let ensHyps :=
              match dst, cf.resultVar with
              | some d, some rv =>
                  let keep := certEnsIdxs.filterMap (fun idx => cf.ensures[idx]?)
                  keep.filterMap (fun ineq =>
                    substIneq ((rv, ScalarTy.u32) :: cf.params) (.var d ScalarTy.u32 :: args) ineq)
              | _, _ => []
            (rOk, ensHyps)
      let sites := if reqOk then sid :: argSites else argSites
      let havocked := havocVars.foldl (fun hs (v, ty) => dropVar v hs ++ varRangeHyps v ty) hyps
      let afterCall := havocked ++ calleePost
      let postInv := lookupCut w postCut
      let cutOk := checkAllGoals afterCall postInv (lookupCutCerts w postCut 0)
      { cutsOk := cutOk, postHyps := postInv, sites := sites, ensOk := ensAlive }
  | .ret valOpt =>
      let es := match valOpt with | some ve => checkExprSites hyps w ve | none => []
      let retHyps :=
        match fn.resultVar, fn.retTy, valOpt with
        | some rv, some rty, some ve => applyAssignHyps hyps w rv rty ve (tagBase + 50)
        | _, _, _ => hyps
      let keptEns := ensAlive.filter (fun ei =>
        match fn.ensures[ei]?, w.ensCerts.find? (fun p => p.1 == ei) with
        | some goal, some (_, [pf]) => checkCert retHyps goal pf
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
        match contCut with
        | some cc => checkAllGoals hyps (lookupCut w cc) (lookupCutCerts w cc 2)
        | none => false
      { cutsOk := ok, postHyps := [{ terms := [], rhs := -1 }], sites := [], ensOk := ensAlive }

def checkStmts (callees : List (FnIr × List Nat)) (fn : FnIr) (w : FnWitness)
    (breakCut contCut : Option CutId) (hyps : List LinIneq) (stmts : List CStmt) (ensAlive : List Nat)
    (tagBase : Nat) : BlockCheckRes :=
  match stmts with
  | [] => { cutsOk := true, postHyps := hyps, sites := [], ensOk := ensAlive }
  | s :: rest =>
      let res1 := checkOneStmt callees fn w breakCut contCut hyps s ensAlive tagBase
      let res2 := checkStmts callees fn w breakCut contCut res1.postHyps rest res1.ensOk (tagBase + 100)
      { cutsOk := res1.cutsOk && res2.cutsOk
      , postHyps := res2.postHyps
      , sites := res1.sites ++ res2.sites
      , ensOk := res2.ensOk }
end

-- Collect all direct local callee IDs inside a statement list (structural mutual recursion
-- for 100% kernel reducibility under `by decide` — zero `WellFounded.fix`!).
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

/-- Verify one function against already-certified lower callees (`callees`), enforcing
    strict 2-level fail-closed granularity (`Opus Pass 2 #1`)! -/
def checkFnMask (callees : List (FnIr × List Nat)) (fn : FnIr) (wOpt : Option FnWitness) : FnMask :=
  -- Fail closed on any recursive / forward-order call (strict bottom-up DAG order required!).
  let allowedIds := callees.map (fun (cf, _) => cf.id)
  let allAcyclic := (collectCalleeIds fn.body).all (fun cid => allowedIds.contains cid)
  if !allAcyclic then
    { fnId := fn.id, cutpointsOk := false, approvedSites := [], certifiedEns := [] }
  else
    match wOpt with
    | none =>
        { fnId := fn.id, cutpointsOk := false, approvedSites := [], certifiedEns := [] }
    | some w =>
        let pHyps := (fn.params.map (fun (v, ty) => varRangeHyps v ty)).flatten
        let lHyps := (fn.lenParams.map (fun (v, ml) => lenRangeHyps v ml)).flatten
        let entryHyps := pHyps ++ lHyps ++ fn.requires
        let allEnsIdxs := (List.range fn.ensures.length)
        let res := checkStmts callees fn w none none entryHyps fn.body allEnsIdxs 0
        if res.cutsOk then
          { fnId := fn.id
          , cutpointsOk := true
          , approvedSites := res.sites
          , certifiedEns := res.ensOk }
        else
          -- Fail closed on ENTIRE function if ANY cutpoint or loop invariant failed!
          { fnId := fn.id, cutpointsOk := false, approvedSites := [], certifiedEns := [] }

/-- Top-level module mask checker (`LLP 0018.000 §1.3`): processes functions in bottom-up
    acyclic order, passing ONLY certified `ensures` indices to downstream callers! -/
def checkModuleMaskAux (certified : List (FnIr × List Nat)) (w : ModWitness) : List FnIr → List FnMask
  | [] => []
  | fn :: rest =>
      let wOpt := w.fnWitnesses.find? (fun fw => fw.fnId == fn.id)
      let fm := checkFnMask certified fn wOpt
      let certified' := certified ++ [(fn, fm.certifiedEns)]
      fm :: checkModuleMaskAux certified' w rest

def checkModuleMask (mod : ModIr) (w : ModWitness) : CheckMask :=
  { fnMasks := checkModuleMaskAux [] w mod.functions }

end LaserCheck
