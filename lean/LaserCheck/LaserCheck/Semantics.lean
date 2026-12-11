-- Laser v2 Edge-2 Executable Operational Semantics & Relational Safety Semantics (`LLP 0018.000 §1.3`).
-- Used BOTH to prove `checkModuleMask_sound` AND as the executable 4th differential arm
-- (`Semantics.lean == Pilot == ASan/UBSan -O0 == Native -O3`)!
--
-- @ref LLP 0018.000#13-step-42--narrow-mechanized-lean-4-vertical-slice--provenance-producer-leanlasercheck — Semantics.lean

import LaserCheck.Syntax
import LaserCheck.Farkas

namespace LaserCheck

inductive TrapKind where
  | bounds | overflow | divZero | contract | fuel
  deriving Repr, BEq, DecidableEq

/-- Result of evaluating a pure expression under concrete environment `ρ`. -/
inductive EvalRes where
  | ok (v : Int)
  | trap (site : Option SiteId) (k : TrapKind)
  deriving Repr, BEq, DecidableEq

/-- Statement execution outcome (supports `Return`, `Break`, `Continue`, `Trap`). -/
inductive StmtOut where
  | next     (ρ : Env)
  | ret      (v : Option Int) (ρ : Env)
  | brk      (ρ : Env)
  | cont     (ρ : Env)
  | trap     (site : Option SiteId) (k : TrapKind)

def envUpdate (ρ : Env) (v : VarId) (val : Int) : Env :=
  fun u => if u == v then val else ρ u

def inBounds (ty : ScalarTy) (z : Int) : Bool :=
  decide (ty.minVal ≤ z && z ≤ ty.maxVal)

/-- Executable expression semantics matching `Pilot` & `LASER_RT_H` (`evalExpr`).
    `approvedSites` records which `SiteId`s were deleted (`unchecked = true`) by `checkModuleMask`:
    if an approved site would trap, `evalExpr` still reports `EvalRes.trap (some site) _` so
    `checkModuleMask_sound` proves NO approved site can EVER trap! -/
def evalExpr (ρ : Env) : CExpr → EvalRes
  | .lit v _ => .ok v
  | .var v _ => .ok (ρ v)
  | .opaque ty => .ok ty.minVal -- deterministic default for 4th-arm; relational theorem quantifies over all in-range values!
  | .cast e to =>
      match evalExpr ρ e with
      | .trap s k => .trap s k
      | .ok v => .ok (wrapTy to v)
  | .neg site e ty =>
      match evalExpr ρ e with
      | .trap s k => .trap s k
      | .ok v =>
          let r := -v
          if inBounds ty r then .ok r else .trap site .overflow
  | .bin site op lhs rhs ty =>
      match evalExpr ρ lhs with
      | .trap s k => .trap s k
      | .ok a =>
          match evalExpr ρ rhs with
          | .trap s k => .trap s k
          | .ok b =>
              match op with
              | .add => if inBounds ty (a + b) then .ok (a + b) else .trap site .overflow
              | .sub => if inBounds ty (a - b) then .ok (a - b) else .trap site .overflow
              | .mul => if inBounds ty (a * b) then .ok (a * b) else .trap site .overflow
              | .div =>
                  if b == 0 then .trap site .divZero
                  else
                    let q := Int.tdiv a b
                    if inBounds ty q then .ok q else .trap site .overflow
              | .rem =>
                  if b == 0 then .trap site .divZero
                  else if ty.isSigned && a == ty.minVal && b == -1 then .trap site .overflow
                  else .ok (Int.tmod a b)
              | .wrapAdd => .ok (wrapTy ty (a + b))
              | .wrapSub => .ok (wrapTy ty (a - b))
              | .wrapMul => .ok (wrapTy ty (a * b))
              | .eq => .ok (if a == b then 1 else 0)
              | .ne => .ok (if a != b then 1 else 0)
              | .lt => .ok (if a < b then 1 else 0)
              | .le => .ok (if a ≤ b then 1 else 0)
              | .gt => .ok (if a > b then 1 else 0)
              | .ge => .ok (if a ≥ b then 1 else 0)
              | .band => .ok (wrapTy ty (Int.ofNat (a.toNat &&& b.toNat)))
              | .bor  => .ok (wrapTy ty (Int.ofNat (a.toNat ||| b.toNat)))
              | .bxor => .ok (wrapTy ty (Int.ofNat (a.toNat ^^^ b.toNat)))
              | .shl  => .ok (wrapTy ty (Int.ofNat (a.toNat <<< (b.toNat &&& 63))))
              | .shr  => .ok (wrapTy ty (Int.ofNat (a.toNat >>> (b.toNat &&& 63))))

/-- Short-circuit boolean condition evaluation (`&&`/`||` never evaluate RHS eagerly!). -/
def evalCond (ρ : Env) : Cond → Option (Option (Option SiteId × TrapKind) ⊕ Bool)
  | .boolLit b => some (.inr b)
  | .opaque => some (.inr false)
  | .not c =>
      match evalCond ρ c with
      | some (.inr b) => some (.inr (!b))
      | some (.inl t) => some (.inl t)
      | none => none
  | .and a b =>
      match evalCond ρ a with
      | some (.inl t) => some (.inl t)
      | some (.inr false) => some (.inr false)
      | some (.inr true) => evalCond ρ b
      | none => none
  | .or a b =>
      match evalCond ρ a with
      | some (.inl t) => some (.inl t)
      | some (.inr true) => some (.inr true)
      | some (.inr false) => evalCond ρ b
      | none => none
  | .le l r =>
      match evalExpr ρ l, evalExpr ρ r with
      | .trap s k, _ => some (.inl (some (s, k)))
      | _, .trap s k => some (.inl (some (s, k)))
      | .ok a, .ok b => some (.inr (decide (a ≤ b)))
  | .lt l r =>
      match evalExpr ρ l, evalExpr ρ r with
      | .trap s k, _ => some (.inl (some (s, k)))
      | _, .trap s k => some (.inl (some (s, k)))
      | .ok a, .ok b => some (.inr (decide (a < b)))
  | .eq l r =>
      match evalExpr ρ l, evalExpr ρ r with
      | .trap s k, _ => some (.inl (some (s, k)))
      | _, .trap s k => some (.inl (some (s, k)))
      | .ok a, .ok b => some (.inr (a == b))
  | .ne l r =>
      match evalExpr ρ l, evalExpr ρ r with
      | .trap s k, _ => some (.inl (some (s, k)))
      | _, .trap s k => some (.inl (some (s, k)))
      | .ok a, .ok b => some (.inr (a != b))

/-- Check a single range access `0 ≤ idx ∧ idx + width ≤ len` (or `idx ≤ len` if `inclusive`). -/
def rangeOk (idx width len : Int) (inclusive : Bool) : Bool :=
  if inclusive then
    decide (0 ≤ idx && idx ≤ len)
  else
    decide (0 ≤ idx && idx + width ≤ len)

/-- Executable fuel-indexed statement evaluator (structural recursion on `fuel` only —
    zero mutual well-founded recursion, 100% kernel-reducible and 4th-arm ready!). -/
def evalStmts (fns : List FnIr) (fuel : Nat) (ρ : Env) (stmts : List CStmt) : StmtOut :=
  match fuel with
  | 0 => .trap none .fuel
  | fuel' + 1 =>
      match stmts with
      | [] => .next ρ
      | s :: rest =>
          let stepOut : StmtOut :=
            match s with
            | .assign dst ty rhs =>
                match evalExpr ρ rhs with
                | .trap sid k => .trap sid k
                | .ok v => .next (envUpdate ρ dst (wrapTy ty v))
            | .checkRange sid idx width lenVar incl =>
                match evalExpr ρ idx with
                | .trap es k => .trap es k
                | .ok iv =>
                    if rangeOk iv width (ρ lenVar) incl then .next ρ
                    else .trap (some sid) .bounds
            | .sliceTail sid dstLen srcLen off =>
                match evalExpr ρ off with
                | .trap es k => .trap es k
                | .ok ov =>
                    if rangeOk ov 0 (ρ srcLen) true then
                      .next (envUpdate ρ dstLen (ρ srcLen - ov))
                    else .trap (some sid) .bounds
            | .sliceTake sid dstLen srcLen lenE =>
                match evalExpr ρ lenE with
                | .trap es k => .trap es k
                | .ok lv =>
                    if rangeOk lv 0 (ρ srcLen) true then
                      .next (envUpdate ρ dstLen lv)
                    else .trap (some sid) .bounds
            | .fixedLen dstLen n =>
                .next (envUpdate ρ dstLen n)
            | .ifElse cond tb eb _ =>
                match evalCond ρ cond with
                | some (.inl (some (es, k))) => .trap es k
                | some (.inr true)  => evalStmts fns fuel' ρ tb
                | some (.inr false) => evalStmts fns fuel' ρ eb
                | _ => .trap none .contract
            | .forCounted iv ivTy startE endE _ body _ =>
                match evalExpr ρ startE, evalExpr ρ endE with
                | .trap es k, _ => .trap es k
                | _, .trap es k => .trap es k
                | .ok sv, .ok ev =>
                    if sv < ev then
                      let env' := envUpdate ρ iv (wrapTy ivTy sv)
                      match evalStmts fns fuel' env' body with
                      | .next e2 | .cont e2 =>
                          evalStmts fns fuel' e2 [.forCounted iv ivTy (.lit (sv + 1) ivTy) (.lit ev ivTy) 0 body 0]
                      | .brk e2 => .next e2
                      | .ret rv e2 => .ret rv e2
                      | .trap ts tk => .trap ts tk
                    else .next (envUpdate ρ iv (wrapTy ivTy sv))
            | .whileLoop cond hc body ec =>
                match evalCond ρ cond with
                | some (.inl (some (es, ek))) => .trap es ek
                | some (.inr false) => .next ρ
                | some (.inr true) =>
                    match evalStmts fns fuel' ρ body with
                    | .next e2 | .cont e2 =>
                        evalStmts fns fuel' e2 [.whileLoop cond hc body ec]
                    | .brk e2 => .next e2
                    | .ret rv e2 => .ret rv e2
                    | .trap ts tk => .trap ts tk
                | _ => .trap none .contract
            | .call sid calleeId args dst _ _ =>
                match fns.find? (fun (cf : FnIr) => cf.id == calleeId) with
                | none => .trap (some sid) .contract
                | some cf =>
                    let evalArgs := args.mapM (fun a => match evalExpr ρ a with | .ok v => some v | .trap _ _ => none)
                    match evalArgs with
                    | none => .trap (some sid) .overflow
                    | some vals =>
                        let initEnv : Env := fun _ => 0
                        let cEnv := (cf.params.zip vals).foldl (fun e ((p, _), v) => envUpdate e p v) initEnv
                        let reqOk := cf.requires.all (fun r => decide (evalTerms cEnv r.terms ≤ r.rhs))
                        if !reqOk then .trap (some sid) .contract
                        else
                          match evalStmts fns fuel' cEnv cf.body with
                          | .ret (some rv) _ =>
                              match dst with
                              | some d => .next (envUpdate ρ d rv)
                              | none => .next ρ
                          | .ret none _ | .next _ => .next ρ
                          | .trap ts tk => .trap ts tk
                          | .brk _ | .cont _ => .next ρ
            | .ret valOpt =>
                match valOpt with
                | none => .ret none ρ
                | some ve =>
                    match evalExpr ρ ve with
                    | .trap es k => .trap es k
                    | .ok rv => .ret (some rv) ρ
            | .breakStmt => .brk ρ
            | .contStmt => .cont ρ
          match stepOut with
          | .next ρ' => evalStmts fns fuel' ρ' rest
          | other => other

end LaserCheck
