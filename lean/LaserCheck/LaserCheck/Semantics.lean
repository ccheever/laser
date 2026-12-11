-- Laser v2 Edge-2 Oracle-Indexed Operational Semantics (`LLP 0019.000 §1.1 Stage 5.0b`).
--
-- Used BOTH to prove genuine, non-vacuous end-to-end `checkModuleMask_bigstep_sound`
-- (quantified over ALL `Oracle` streams — covering every in-range opaque int, every opaque
-- branch boolean, and every in-range havoc value!) AND as the executable 4th differential arm
-- via Pilot trace replay (`Semantics.lean == Pilot == ASan/UBSan -O0 == Native -O3`)!
--
-- @ref LLP 0019.000#11-step-50--oracle-indexed-big-step-soundness-over-checkir--co-evolved-checkerproducer — oracle semantics

import LaserCheck.Syntax
import LaserCheck.Farkas

namespace LaserCheck

inductive TrapKind where
  | bounds | overflow | divZero | contract | fuel
  deriving Repr, BEq, DecidableEq

/-- Pure, kernel-reducible nondeterministic oracle stream supplying arbitrary in-range values
    for `CExpr.opaque`, arbitrary booleans for `Cond.opaque`, and arbitrary bounded values for
    `CStmt.havoc` / `call` `havocVars` (`Astra #1`, `Fable #1`, `Neon #1`). -/
structure Oracle where
  nextInt  : Nat → ScalarTy → Int
  nextBool : Nat → Bool
  step     : Nat

def Oracle.advance (o : Oracle) : Oracle :=
  { o with step := o.step + 1 }

/-- Default deterministic oracle (used when no trace file is supplied). -/
def defaultOracle : Oracle :=
  { nextInt := fun _ ty => ty.minVal
  , nextBool := fun _ => false
  , step := 0 }

/-- Map an arbitrary integer into `[lo, hi]` whenever `lo ≤ hi` (returning `lo` if `hi < lo`). -/
def clampToRange (lo hi z : Int) : Int :=
  if z < lo then lo else if z > hi then hi else z

/-- Result of evaluating a pure expression under oracle `o` and environment `ρ`. -/
inductive EvalRes where
  | ok   (v : Int) (o' : Oracle)
  | trap (site : Option SiteId) (k : TrapKind)

/-- Result of evaluating a condition under oracle `o` and environment `ρ`. -/
inductive CondRes where
  | ok   (b : Bool) (o' : Oracle)
  | trap (site : Option SiteId) (k : TrapKind)

/-- Statement execution outcome carrying the updated oracle `o'` and environment `ρ'`. -/
inductive StmtOut where
  | next (o' : Oracle) (ρ : Env)
  | ret  (v : Option Int) (o' : Oracle) (ρ : Env)
  | brk  (o' : Oracle) (ρ : Env)
  | cont (o' : Oracle) (ρ : Env)
  | trap (site : Option SiteId) (k : TrapKind)

def envUpdate (ρ : Env) (v : VarId) (val : Int) : Env :=
  fun u => if u == v then val else ρ u

def inBounds (ty : ScalarTy) (z : Int) : Bool :=
  decide (ty.minVal ≤ z && z ≤ ty.maxVal)

/-- Oracle-indexed expression semantics matching `Pilot` & `LASER_RT_H` (`evalExpr`). -/
def evalExpr (o : Oracle) (ρ : Env) : CExpr → EvalRes
  | .lit v _ => .ok v o
  | .var v _ => .ok (ρ v) o
  | .opaque ty => .ok (wrapTy ty (o.nextInt o.step ty)) o.advance
  | .cast e to =>
      match evalExpr o ρ e with
      | .trap s k => .trap s k
      | .ok v o1 => .ok (wrapTy to v) o1
  | .neg site e ty =>
      match evalExpr o ρ e with
      | .trap s k => .trap s k
      | .ok v o1 =>
          let r := -v
          if inBounds ty r then .ok r o1 else .trap site .overflow
  | .bin site op lhs rhs ty =>
      match evalExpr o ρ lhs with
      | .trap s k => .trap s k
      | .ok a o1 =>
          match evalExpr o1 ρ rhs with
          | .trap s k => .trap s k
          | .ok b o2 =>
              match op with
              | .add => if inBounds ty (a + b) then .ok (a + b) o2 else .trap site .overflow
              | .sub => if inBounds ty (a - b) then .ok (a - b) o2 else .trap site .overflow
              | .mul => if inBounds ty (a * b) then .ok (a * b) o2 else .trap site .overflow
              | .div =>
                  if b == 0 then .trap site .divZero
                  else
                    let q := Int.tdiv a b
                    if inBounds ty q then .ok q o2 else .trap site .overflow
              | .rem =>
                  if b == 0 then .trap site .divZero
                  else if ty.isSigned && a == ty.minVal && b == -1 then .trap site .overflow
                  else
                    let r := Int.tmod a b
                    if inBounds ty r then .ok r o2 else .trap site .overflow
              | .wrapAdd => .ok (wrapTy ty (a + b)) o2
              | .wrapSub => .ok (wrapTy ty (a - b)) o2
              | .wrapMul => .ok (wrapTy ty (a * b)) o2
              | .eq => .ok (if a == b then 1 else 0) o2
              | .ne => .ok (if a != b then 1 else 0) o2
              | .lt => .ok (if a < b then 1 else 0) o2
              | .le => .ok (if a ≤ b then 1 else 0) o2
              | .gt => .ok (if a > b then 1 else 0) o2
              | .ge => .ok (if a ≥ b then 1 else 0) o2
              -- Exact two's-complement unsigned bit projection + width-exact shift mask (`Neon Pass 2 #2`)!
              | .band => .ok (wrapTy ty (Int.ofNat (wrapUnsignedNat ty a &&& wrapUnsignedNat ty b))) o2
              | .bor  => .ok (wrapTy ty (Int.ofNat (wrapUnsignedNat ty a ||| wrapUnsignedNat ty b))) o2
              | .bxor => .ok (wrapTy ty (Int.ofNat (wrapUnsignedNat ty a ^^^ wrapUnsignedNat ty b))) o2
              | .shl  => .ok (wrapTy ty (Int.ofNat (wrapUnsignedNat ty a <<< (wrapUnsignedNat ty b &&& ty.shiftMask)))) o2
              | .shr  => .ok (wrapTy ty (Int.ofNat (wrapUnsignedNat ty a >>> (wrapUnsignedNat ty b &&& ty.shiftMask)))) o2

/-- Short-circuit oracle-indexed condition evaluation (`&&`/`||` never evaluate RHS eagerly!). -/
def evalCond (o : Oracle) (ρ : Env) : Cond → CondRes
  | .boolLit b => .ok b o
  | .opaque => .ok (o.nextBool o.step) o.advance
  | .not c =>
      match evalCond o ρ c with
      | .ok b o1 => .ok (!b) o1
      | .trap s k => .trap s k
  | .and a b =>
      match evalCond o ρ a with
      | .trap s k => .trap s k
      | .ok false o1 => .ok false o1
      | .ok true o1 => evalCond o1 ρ b
  | .or a b =>
      match evalCond o ρ a with
      | .trap s k => .trap s k
      | .ok true o1 => .ok true o1
      | .ok false o1 => evalCond o1 ρ b
  | .le l r =>
      match evalExpr o ρ l with
      | .trap s k => .trap s k
      | .ok a o1 =>
          match evalExpr o1 ρ r with
          | .trap s k => .trap s k
          | .ok b o2 => .ok (decide (a ≤ b)) o2
  | .lt l r =>
      match evalExpr o ρ l with
      | .trap s k => .trap s k
      | .ok a o1 =>
          match evalExpr o1 ρ r with
          | .trap s k => .trap s k
          | .ok b o2 => .ok (decide (a < b)) o2
  | .eq l r =>
      match evalExpr o ρ l with
      | .trap s k => .trap s k
      | .ok a o1 =>
          match evalExpr o1 ρ r with
          | .trap s k => .trap s k
          | .ok b o2 => .ok (a == b) o2
  | .ne l r =>
      match evalExpr o ρ l with
      | .trap s k => .trap s k
      | .ok a o1 =>
          match evalExpr o1 ρ r with
          | .trap s k => .trap s k
          | .ok b o2 => .ok (a != b) o2

/-- Check a single range access `0 ≤ idx ∧ idx + width ≤ len` (or `idx ≤ len` if `inclusive`). -/
def rangeOk (idx width len : Int) (inclusive : Bool) : Bool :=
  if inclusive then
    decide (0 ≤ idx && idx ≤ len)
  else
    decide (0 ≤ idx && idx + width ≤ len)

/-- Apply a list of bounded nondeterministic havocs `(v, lo, hi)` using the oracle! -/
def applyHavocs (o : Oracle) (ρ : Env) : List (VarId × Int × Int) → Oracle × Env
  | [] => (o, ρ)
  | (v, lo, hi) :: rest =>
      let raw := o.nextInt o.step .i64
      let val := clampToRange lo hi raw
      applyHavocs o.advance (envUpdate ρ v val) rest

/-- Evaluate a call argument list left-to-right, preserving the exact trapping `SiteId` of any
    failing argument expression (NEVER overwriting it with the call's `sid`!). -/
def evalArgs (o : Oracle) (ρ : Env) : List CExpr → (Option SiteId × TrapKind) ⊕ (List Int × Oracle)
  | [] => .inr ([], o)
  | a :: rest =>
      match evalExpr o ρ a with
      | .trap s k => .inl (s, k)
      | .ok v o1 =>
          match evalArgs o1 ρ rest with
          | .inl t => .inl t
          | .inr (vs, o2) => .inr (v :: vs, o2)

/-- Bind callee parameter list (`wrapTy ty v`) onto a fresh zero environment. -/
def bindCalleeParams : List (VarId × ScalarTy) → List Int → Env → Env
  | [], _, e => e
  | (p, ty) :: ps, v :: vs, e => bindCalleeParams ps vs (envUpdate e p (wrapTy ty v))
  | _ :: _, [], e => e

/-- Check whether every callee `lenParam` `(lv, maxLen)` holds in `cEnv` (`0 ≤ cEnv lv ≤ maxLen`). -/
def lenParamsOk (cEnv : Env) (lps : List (VarId × Int)) : Bool :=
  lps.all (fun (lv, ml) => decide (0 ≤ cEnv lv && cEnv lv ≤ ml))

/-- Single-statement step extracted out of `evalStmts` so proofs do clean `cases s` without
    repeating the huge statement match! -/
def evalOneStmt (fns : List FnIr) (evalRest : Oracle → Env → List CStmt → StmtOut)
    (o : Oracle) (ρ : Env) (s : CStmt) : StmtOut :=
  match s with
  | .assign dst ty rhs =>
      match evalExpr o ρ rhs with
      | .trap sid k => .trap sid k
      | .ok v o1 => .next o1 (envUpdate ρ dst (wrapTy ty v))
  | .checkRange sid idx width lenVar incl =>
      match evalExpr o ρ idx with
      | .trap es k => .trap es k
      | .ok iv o1 =>
          if rangeOk iv width (ρ lenVar) incl then .next o1 ρ
          else .trap (some sid) .bounds
  | .sliceTail sid dstLen srcLen off =>
      match evalExpr o ρ off with
      | .trap es k => .trap es k
      | .ok ov o1 =>
          if rangeOk ov 0 (ρ srcLen) true then
            .next o1 (envUpdate ρ dstLen (wrapTy .u32 (ρ srcLen - ov)))
          else .trap (some sid) .bounds
  | .sliceTake sid dstLen srcLen lenE =>
      match evalExpr o ρ lenE with
      | .trap es k => .trap es k
      | .ok lv o1 =>
          if rangeOk lv 0 (ρ srcLen) true then
            .next o1 (envUpdate ρ dstLen (wrapTy .u32 lv))
          else .trap (some sid) .bounds
  | .fixedLen dstLen n =>
      .next o (envUpdate ρ dstLen n)
  | .havoc vars =>
      let (o1, ρ1) := applyHavocs o ρ vars
      .next o1 ρ1
  | .evalOnly e =>
      match evalExpr o ρ e with
      | .trap es k => .trap es k
      | .ok _ o1 => .next o1 ρ
  | .ifElse cond tb eb _ =>
      match evalCond o ρ cond with
      | .trap es k => .trap es k
      | .ok true o1  => evalRest o1 ρ tb
      | .ok false o1 => evalRest o1 ρ eb
  | .forCounted iv ivTy startE endE hc body ec =>
      match evalExpr o ρ startE with
      | .trap es k => .trap es k
      | .ok sv o1 =>
          match evalExpr o1 ρ endE with
          | .trap es k => .trap es k
          | .ok ev o2 =>
              let svW := wrapTy ivTy sv
              let env' := envUpdate ρ iv svW
              if svW < ev then
                match evalRest o2 env' body with
                | .next o3 e2 | .cont o3 e2 =>
                    evalRest o3 e2 [.forCounted iv ivTy (.lit (svW + 1) ivTy) (.lit ev ivTy) hc body ec]
                | .brk o3 e2 => .next o3 e2
                | .ret rv o3 e2 => .ret rv o3 e2
                | .trap ts tk => .trap ts tk
              else .next o2 env'
  | .whileLoop cond hc body ec =>
      match evalCond o ρ cond with
      | .trap es ek => .trap es ek
      | .ok false o1 => .next o1 ρ
      | .ok true o1 =>
          match evalRest o1 ρ body with
          | .next o2 e2 | .cont o2 e2 =>
              evalRest o2 e2 [.whileLoop cond hc body ec]
          | .brk o2 e2 => .next o2 e2
          | .ret rv o2 e2 => .ret rv o2 e2
          | .trap ts tk => .trap ts tk
  | .call sid calleeId args dst havocVars _ =>
      match evalArgs o ρ args with
      | .inl (es, ek) => .trap es ek
      | .inr (vals, o1) =>
          match fns.find? (fun (cf : FnIr) => cf.id == calleeId) with
          | none => .trap (some sid) .contract
          | some cf =>
              if cf.params.length != vals.length then
                .trap (some sid) .contract
              else
                let cEnv := bindCalleeParams cf.params vals (fun _ => 0)
                let lpOk := lenParamsOk cEnv cf.lenParams
                let reqOk := cf.requires.all (fun r => decide (evalTerms cEnv r.terms ≤ r.rhs))
                if !(lpOk && reqOk) then .trap (some sid) .contract
                else
                  match evalRest o1 cEnv cf.body with
                  | .next o2 _ =>
                      let (o3, ρHav) := applyHavocs o2 ρ havocVars
                      match dst, cf.retTy with
                      | some d, some rty => .next o3 (envUpdate ρHav d (wrapTy rty (o3.nextInt o3.step rty)))
                      | some _, none     => .next o3 ρHav
                      | none, _          => .next o3 ρHav
                  | .ret rvOpt o2 _ =>
                      let (o3, ρHav) := applyHavocs o2 ρ havocVars
                      match dst, rvOpt, cf.retTy with
                      | some d, some rv, some rty => .next o3 (envUpdate ρHav d (wrapTy rty rv))
                      | some d, some rv, none     => .next o3 (envUpdate ρHav d rv)
                      | some d, none, some rty    => .next o3 (envUpdate ρHav d (wrapTy rty (o3.nextInt o3.step rty)))
                      | _, _, _                   => .next o3 ρHav
                  | .trap ts tk => .trap ts tk
                  | .brk _ _ | .cont _ _ => .trap none .contract
  | .ret valOpt =>
      match valOpt with
      | none => .ret none o ρ
      | some ve =>
          match evalExpr o ρ ve with
          | .trap es k => .trap es k
          | .ok rv o1 => .ret (some rv) o1 ρ
  | .breakStmt => .brk o ρ
  | .contStmt => .cont o ρ

/-- Executable fuel-indexed oracle-parameterized statement evaluator (structural recursion on `fuel`,
    zero `partial`, 100% kernel-reducible and 4th-arm ready!). -/
def evalStmts (fns : List FnIr) (fuel : Nat) (o : Oracle) (ρ : Env) (stmts : List CStmt) : StmtOut :=
  match fuel with
  | 0 => .trap none .fuel
  | fuel' + 1 =>
      match stmts with
      | [] => .next o ρ
      | s :: rest =>
          match evalOneStmt fns (evalStmts fns fuel') o ρ s with
          | .next o' ρ' => evalStmts fns fuel' o' ρ' rest
          | other => other

end LaserCheck
