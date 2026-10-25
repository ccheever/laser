import Validator.Showcase.FragmentV1Eval

/-!
[inferred] Total continuation machine. No source operation is a host callback.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — structured control and finite fuel.
-/
namespace Validator.Showcase.FragmentV1

inductive Task where
  | stmt (statement : Stmt)
  | branch (condition : Expr) (yes no : Stmt)
  | loopHead (prep : Stmt) (condition : Expr) (annotation : LoopAnn)
      (body : Stmt) (previousRank : Option (List Nat))
  | loopTest (prep : Stmt) (condition : Expr) (annotation : LoopAnn)
      (body : Stmt) (previousRank : Option (List Nat))
  | loopBreak (annotation : LoopAnn)
  | loopNext (prep : Stmt) (condition : Expr) (annotation : LoopAnn)
      (body : Stmt) (rank : List Nat)
  deriving Repr

structure Caller where
  frame : Frame
  rest : List Task
  destinations : List Name
  deriving Repr

structure Config where
  state : State
  frame : Frame
  todo : List Task
  callers : List Caller := []

structure Result where
  outcome : Outcome
  config : Config

inductive Transition where
  | next (config : Config)
  | halt (outcome : Outcome) (config : Config)

/-- Used only for argument reservation, including already-forwarded root identity. -/
inductive Root where
  | scalar (identity : Nat)
  | region (identity : Name)
  deriving Repr, DecidableEq, BEq

mutual
 def reads (f : Frame) : Expr → EvalM (List Root)
  | .local n => do pure [.scalar (← f.binding n).root]
  | .lit _ => pure []
  | .len n => do pure [.region (← f.buffer n).region]
  | .unary _ _ e | .boolNot e | .cast _ _ e | .inRange _ e _ _ => reads f e
  | .binary _ _ a b | .andThen a b | .orElse a b | .safe _ _ a b _ _ => do
      pure ((← reads f a) ++ (← reads f b))
  | .lane _ es => readList f es
 def readList (f : Frame) : List Expr → EvalM (List Root)
  | [] => pure []
  | e :: es => do pure ((← reads f e) ++ (← readList f es))
end

def distinct (xs : List Name) : Bool := xs.eraseDups.length == xs.length

def allocateFrame (fn : Function) (s : State) : EvalM (Frame × State) := do
  if !distinct (fn.locals.map (·.name)) then throw "duplicate local declaration"
  if !fn.locals.all (·.ty.valid) || !fn.results.all Ty.valid then throw "invalid source kind/width"
  let bindings := fn.locals.zipIdx |>.foldl (fun bs (d, i) =>
    let root := match bs.find? (fun b : Binding => b.decl.root == d.root) with
      | some b => b.root
      | none => s.nextCell + i
    bs ++ [⟨d, s.nextCell + i, root⟩]) []
  pure (⟨fn.name, bindings, [], fn.results⟩, { s with nextCell := s.nextCell + fn.locals.length })

structure Prepared where
  callee : Frame
  state : State
  reserved : List Root := []
  shared : List Root := []
  supplied : List Name := []

/-- A mutable scalar argument must name an entire root, even after forwarding. -/
def rootBindings (f : Frame) (names : List Name) : EvalM (List Binding) := do
  if names.isEmpty || !distinct names then throw "empty/repeated inout fields"
  let bs ← names.mapM f.binding
  let first ← bs.head?.toExcept "empty inout"
  let members := f.bindings.filter (·.root == first.root)
  if members.map (·.decl.name) == names then pure bs
  else throw "inout must borrow one complete root"

def overlap (xs ys : List Root) : Bool := xs.any ys.contains

/-- Argument evaluation/reservation is left to right; snapshots precede later borrows. -/
def prepareArg (caller : Frame) (acc : Prepared) (param : Param) (arg : CallArg) : EvalM Prepared := do
  match param, arg with
  | .value dst, .value expr =>
    if overlap (← reads caller expr) acc.reserved then throw "read of reserved inout root"
    if acc.supplied.contains dst then throw "repeated parameter"
    let v ← eval caller acc.state expr
    let s ← acc.callee.write acc.state dst v
    pure { acc with state := s, supplied := dst :: acc.supplied }
  | .inout dsts, .inout names =>
    let srcs ← rootBindings caller names
    let targets ← rootBindings acc.callee dsts
    if srcs.length != targets.length then throw "inout bundle arity"
    let first ← srcs.head?.toExcept "empty inout"
    let root := Root.scalar first.root
    if acc.reserved.contains root || acc.shared.contains root then throw "aliased inout root"
    if dsts.any acc.supplied.contains then throw "repeated parameter"
    let pairs := targets.zip srcs
    if !pairs.all (fun (d, s) => d.decl.ty == s.decl.ty) then throw "inout type mismatch"
    let bindings := acc.callee.bindings.map (fun b =>
      match pairs.find? (fun pair => pair.1.decl.name == b.decl.name) with
      | none => b
      | some (_, src) => { b with cell := src.cell, root := src.root })
    pure { acc with
      callee := { acc.callee with bindings := bindings }
      reserved := root :: acc.reserved
      supplied := dsts ++ acc.supplied }
  | .buffer spec, .buffer name =>
    let b ← caller.buffer name
    let root := Root.region b.region
    if b.layout != spec.layout || (spec.writable && !b.writable) then throw "buffer mode/layout mismatch"
    if acc.reserved.contains root || (spec.writable && acc.shared.contains root) then
      throw "aliased buffer borrow"
    if acc.callee.buffers.any (·.name == spec.name) then throw "repeated buffer parameter"
    let forwarded := { b with name := spec.name, writable := spec.writable }
    pure { acc with
      callee := { acc.callee with buffers := acc.callee.buffers ++ [forwarded] }
      reserved := if spec.writable then root :: acc.reserved else acc.reserved
      shared := if spec.writable then acc.shared else root :: acc.shared }
  | _, _ => throw "call argument mode mismatch"

def prepareArgs (caller : Frame) : Prepared → List Param → List CallArg → EvalM Prepared
  | acc, [], [] => pure acc
  | acc, p :: ps, a :: args => do prepareArgs caller (← prepareArg caller acc p a) ps args
  | _, _, _ => throw "call argument count mismatch"

def prepareCall (p : Program) (c : Config) (dst : List Name) (name : Name)
    (args : List CallArg) : EvalM Config := do
  if c.frame.function == name || c.callers.any (·.frame.function == name) then throw "recursive call"
  let fn ← p.function name
  if dst.length != fn.results.length || !distinct dst then throw "call destination arity/alias"
  let targets ← dst.mapM c.frame.binding
  if !(targets.zip fn.results).all (fun (b, ty) => b.decl.ty == ty) then throw "call result type mismatch"
  let (frame, state) ← allocateFrame fn c.state
  let prepared ← prepareArgs c.frame { callee := frame, state := state } fn.params args
  let pools := c.frame.buffers.filter (·.role == .constant)
  if pools.any (fun b => prepared.callee.buffers.any (·.name == b.name)) then throw "constant/parameter collision"
  pure {
    state := prepared.state
    frame := { prepared.callee with buffers := prepared.callee.buffers ++ pools }
    todo := [.stmt fn.body]
    callers := ⟨c.frame, c.todo, dst⟩ :: c.callers }

def assignValues (f : Frame) : State → List Name → List Value → EvalM State
  | s, [], [] => pure s
  | s, n :: ns, v :: vs => do assignValues f (← f.write s n v) ns vs
  | _, _, _ => throw "result arity mismatch"

def returnValues (c : Config) (vs : List Value) : EvalM Transition := do
  if vs.length != c.frame.results.length ||
      !(c.frame.results.zip vs).all (fun (ty, v) => ty.accepts v) then throw "return type/arity"
  match c.callers with
  | [] => pure (.halt (.returned vs) c)
  | caller :: rest =>
    let state ← assignValues caller.frame c.state caller.destinations vs
    pure (.next { state, frame := caller.frame, todo := caller.rest, callers := rest })

def checkFailure : Check → Outcome
  | .guard site code => .guardFailure site code
  | .fact _ _ site => .annotationFailure .fact site

def Check.site : Check → Site
  | .guard site _ | .fact _ _ site => site

def checkClauses (f : Frame) (s : State) : List Clause → EvalM (Option Site)
  | [] => pure none
  | x :: xs => do
    if ← evalBool f s x.proposition then checkClauses f s xs else pure (some x.site)

/-- Exactly the nearest active loop marker is consumed. Callee frames isolate exits. -/
def loopExit (continue_ : Bool) : List Task → EvalM (List Task)
  | [] => throw "loop exit outside loop"
  | .loopNext prep cond ann body rank :: rest =>
    pure (if continue_ then .loopHead prep cond ann body (some rank) :: rest else .loopBreak ann :: rest)
  | _ :: rest => loopExit continue_ rest

def recordAccess (s : State) (b : Buffer) (fld : Field) (addr : Addr)
    (write : Bool) (site : Site) : State :=
  { s with accesses := ⟨b.region, b.role, write, addr, fld.ty.bytes, site⟩ :: s.accesses }

def performStmt (p : Program) (c : Config) : Stmt → EvalM Transition
  | .skip => pure (.next c)
  | .seq a b => pure (.next { c with todo := .stmt a :: .stmt b :: c.todo })
  | .assign dst e => do
    let s ← c.frame.write c.state dst (← eval c.frame c.state e)
    pure (.next { c with state := s })
  | .guard e site code => do
    if ← evalBool c.frame c.state e then pure (.next c)
    else pure (.halt (.guardFailure site code) c)
  | .fact fact => do
    if ← evalBool c.frame c.state fact.proposition then pure (.next c)
    else pure (.halt (.annotationFailure .fact fact.site) c)
  | .invariant clause => do
    if ← evalBool c.frame c.state clause.proposition then pure (.next c)
    else pure (.halt (.annotationFailure .invariant clause.site) c)
  | .checkAccess buf idx fields write check => do
    if fields.isEmpty then throw "empty access proposition"
    let addresses ← fields.mapM (fun field => accessAddress p c.frame c.state buf idx field write)
    if addresses.all (fun (_, _, _, ok) => ok) then pure (.next c)
    else pure (.halt (checkFailure check) c)
  | .loadLane dst buf offset check => do
    let (b, addr, ok) ← laneAddress p c.frame c.state buf offset false
    if !ok then pure (.halt (checkFailure check) c) else
      let s ← c.frame.write c.state dst (.lane128 (c.state.mem.readLE addr 16))
      let fld : Field := ⟨"$lane", 0, .lane128⟩
      pure (.next { c with state := recordAccess s b fld addr false check.site })
  | .storeLane buf offset expr check => do
    let (b, addr, ok) ← laneAddress p c.frame c.state buf offset true
    if !ok then pure (.halt (checkFailure check) c) else
      let v ← eval c.frame c.state expr
      if !Ty.lane128.accepts v then throw "lane store type mismatch" else
        let s := { c.state with mem := v.write c.state.mem addr }
        let s := s.markInitialized addr 16
        let fld : Field := ⟨"$lane", 0, .lane128⟩
        pure (.next { c with state := recordAccess s b fld addr true check.site })
  | .load dst buf idx field check => do
    let (b, fld, addr, ok) ← accessAddress p c.frame c.state buf idx field false
    if !ok then pure (.halt (checkFailure check) c) else
      let s ← c.frame.write c.state dst (fld.ty.read c.state.mem addr)
      pure (.next { c with state := recordAccess s b fld addr false check.site })
  | .store buf idx field expr check => do
    let (b, fld, addr, ok) ← accessAddress p c.frame c.state buf idx field true
    if !ok then pure (.halt (checkFailure check) c) else
      let v ← eval c.frame c.state expr
      if !fld.ty.accepts v then throw "store type mismatch" else
        let s := { c.state with mem := v.write c.state.mem addr }
        let s := s.markInitialized addr fld.ty.bytes
        pure (.next { c with state := recordAccess s b fld addr true check.site })
  | .ite prep cond yes no =>
    pure (.next { c with todo := .stmt prep :: .branch cond yes no :: c.todo })
  | .while prep cond ann body =>
    pure (.next { c with todo := .loopHead prep cond ann body none :: c.todo })
  | .call dst name args _ => do pure (.next (← prepareCall p c dst name args))
  | .ret es => do returnValues c (← evalList c.frame c.state es)
  | .breakLoop => do pure (.next { c with todo := ← loopExit false c.todo })
  | .continueLoop => do pure (.next { c with todo := ← loopExit true c.todo })

def perform (p : Program) (c : Config) : EvalM Transition := do
  match c.todo with
  | [] =>
    if c.frame.results.isEmpty then
      if c.callers.isEmpty then pure (.halt .normal c) else returnValues c []
    else throw "function fell through without result"
  | task :: rest =>
    let c := { c with todo := rest }
    match task with
    | .stmt stmt => performStmt p c stmt
    | .branch cond yes no => do
      let b ← evalBool c.frame c.state cond
      pure (.next { c with todo := .stmt (if b then yes else no) :: rest })
    | .loopBreak ann => do
      -- Pilot checks body-exit invariants even on break (eval/expr.rs:435–448).
      match ← checkClauses c.frame c.state ann.invariants with
      | some site => pure (.halt (.annotationFailure .invariant site) c)
      | none => pure (.next c)
    | .loopHead prep cond ann body previous => do
      match ← checkClauses c.frame c.state ann.invariants with
      | some site => pure (.halt (.annotationFailure .invariant site) c)
      | none => pure (.next { c with todo := .stmt prep :: .loopTest prep cond ann body previous :: rest })
    | .loopTest prep cond ann body previous => do
      -- P63: condition preparation/test precedes all measures, including their
      -- arithmetic checks (Pilot eval/expr.rs:424–433, for:881–883).
      if !(← evalBool c.frame c.state cond) then pure (.next c) else
      match ← checkClauses c.frame c.state ann.iterationInvariants with
      | some site => pure (.halt (.annotationFailure .invariant site) c)
      | none =>
        match ← checkClauses c.frame c.state ann.rankChecks with
        | some site => pure (.halt (.annotationFailure .rank site) c)
        | none =>
          let clauses := ⟨ann.rank, ann.site⟩ :: ann.extraRanks
          let ranks ← clauses.mapM fun clause => do
            (← eval c.frame c.state clause.proposition).asInt (← rankSign c.frame clause.proposition)
          match (clauses.zip ranks).find? (fun (_, rank) => rank < 0) with
          | some (clause, _) => pure (.halt (.annotationFailure .rank clause.site) c)
          | none =>
            match previous with
            | some old =>
              if old.length != ranks.length then throw "rank arity changed"
              match (clauses.zip (ranks.zip old)).find? (fun (_, rank, prev) => rank.toNat ≥ prev) with
              | some (clause, _) => pure (.halt (.annotationFailure .decrease clause.site) c)
              | none => pure (.next { c with todo := .stmt body :: .loopNext prep cond ann body (ranks.map Int.toNat) :: rest })
            | none => pure (.next { c with todo := .stmt body :: .loopNext prep cond ann body (ranks.map Int.toNat) :: rest })
    | .loopNext prep cond ann body rank =>
      pure (.next { c with todo := .loopHead prep cond ann body (some rank) :: rest })

def step (p : Program) (c : Config) : Transition :=
  match perform p c with
  | .ok t => t
  | .error message => .halt (.malformed message) c

/-- Fuel counts small transitions. Exhaustion retains the exact resumable state. -/
def run (p : Program) : Nat → Config → Result
  | 0, c => ⟨.exhausted, c⟩
  | fuel + 1, c => match step p c with
    | .next c' => run p fuel c'
    | .halt outcome c' => ⟨outcome, c'⟩

/-- Generic function entry for producer tests. The lexer contract is separate. -/
def start (p : Program) (function : Name) (inputs : List (Name × Value))
    (buffers : List Buffer) (mem : Mem) (initialized : Addr → Bool) : EvalM Config := do
  let fn ← p.function function
  if !distinct (inputs.map Prod.fst) || !distinct (buffers.map (·.name)) then throw "duplicate entry binding"
  let (frame, state) ← allocateFrame fn { mem, initialized }
  let frame := { frame with buffers }
  let state ← inputs.foldlM (fun s (n, v) => frame.write s n v) state
  for param in fn.params do
    match param with
    | .value n => discard (frame.read state n)
    | .inout ns => for n in ns do discard (frame.read state n)
    | .buffer spec =>
      let b ← frame.buffer spec.name
      if b.layout != spec.layout || b.writable != spec.writable then throw "entry buffer mode/layout"
  pure { state, frame, todo := [.stmt fn.body] }

end Validator.Showcase.FragmentV1
