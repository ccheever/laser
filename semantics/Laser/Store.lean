import Laser.Primitives
def Option.toExcept (v : Option α) (e : ε) : Except ε α :=
  match v with | .some a => .ok a | .none => .error e

namespace Laser

structure Place where
  root : Nat
  indices : List Nat := []
  resource : Bool := false
  deriving Repr, Inhabited

structure Loan where
  place : Place
  owner : Nat
  iteration : Bool := false
  exclusive : Bool := true
  deriving Repr

structure Resource where
  fields : Value
  closeId : Nat
  closed : Bool := false
  deriving Repr

structure Store where
  falseConjuncts : List Nat := []
  failingConjunct : Option Nat := .none
  errorSite : Option (Nat × Nat × Nat) := .none
  resources : Array Resource := #[]
  resourceTrace : List (String × Nat) := []
  /-- Assertion evidence describes the instant of failure, before cleanup. -/
  assertionResources : Option (Array Resource) := .none
  measures : List (Nat × Int) := []
  olds : List (Nat × Value) := []
  cells : Array Value := #[]
  env : List (Nat × Place) := []
  loans : List Loan := []
  owner : Nat := 0
  nextOwner : Nat := 1
  depth : Nat := 0
  /-- Total steps are bounded independently of recursive evaluator depth. -/
  remaining : Nat := 10000000
  deriving Repr

abbrev EvalM := ExceptT Outcome (StateM Store)

def liftResult (r : Except Outcome α) : EvalM α :=
  match r with | .ok v => pure v | .error e => throw e

/-- Keep the innermost source failure; return/break/continue are not traps. -/
def withSite (site : Option (Nat × Nat × Nat)) (action : EvalM α) : EvalM α := do
  try action catch e =>
    match e with
    | .trap _ | .checkedFailure _ _ | .failed _ =>
      modify fun s => { s with errorSite := s.errorSite.or site }
      throw e
    | _ => throw e

def tick : EvalM Unit := do
  let s ← get
  if s.remaining == 0 then throw (.unknown "step budget exhausted")
  set { s with remaining := s.remaining - 1 }

def allocate (v : Value) : EvalM Place := do
  let s ← get
  set { s with cells := s.cells.push v }
  return ⟨s.cells.size, [], false⟩

def bindPlace (id : Nat) (p : Place) : EvalM Unit :=
  modify fun s => { s with env := (id, p) :: s.env }

def bindValue (id : Nat) (v : Value) : EvalM Unit := do bindPlace id (← allocate v)

def lookup (id : Nat) : EvalM Place := do
  match (← get).env.find? (·.1 == id) with
  | .some (_, p) => return p
  | .none => throw (.invalid s!"unbound declaration {id}")

def overlaps (a b : Place) : Bool :=
  a.resource == b.resource && a.root == b.root && (a.indices.isPrefixOf b.indices || b.indices.isPrefixOf a.indices)

def checkRead (p : Place) : EvalM Unit := do
  let s ← get
  if s.loans.any (fun l => l.exclusive && !l.iteration && l.owner != s.owner && overlaps p l.place) then
    throw (.trap .accessConflict)

-- @ref LLP 0001.002#5-expressions-and-statements — iteration guards structural mutation, not deeper element/field assignment
def checkWrite (p : Place) (structural : Bool) : EvalM Unit := do
  let s ← get
  if s.loans.any (fun l => l.iteration && overlaps p l.place &&
      (structural || p.indices.length ≤ l.place.indices.length)) then throw (.trap .iterInvalidated)
  if s.loans.any (fun l => !l.iteration && l.owner != s.owner && overlaps p l.place) then
    throw (.trap .accessConflict)

def atIndices : Value → List Nat → Except Outcome Value
  | v, [] => .ok v
  | .list xs, i :: rest | .tuple xs, i :: rest => do
    let v ← (xs[i]?).toExcept (.trap .indexOutOfRange)
    atIndices v rest
  | .bytes bs, i :: rest => do
    let v ← (bs[i]?).toExcept (.trap .indexOutOfRange)
    atIndices (.int .u8 v) rest
  | .record _ fs, i :: rest => do
    let (_, v) ← (fs[i]?).toExcept (.trap .indexOutOfRange)
    atIndices v rest
  | _, _ => .error (.invalid "index of noncollection")

def replaceIndices : Value → List Nat → Value → Except Outcome Value
  | _, [], v => .ok v
  | .list xs, i :: rest, v => do
    let old ← (xs[i]?).toExcept (.trap .indexOutOfRange)
    return .list (xs.set i (← replaceIndices old rest v))
  | .tuple xs, i :: rest, v => do
    let old ← (xs[i]?).toExcept (.trap .indexOutOfRange)
    return .tuple (xs.set i (← replaceIndices old rest v))
  | .record family fs, i :: rest, v => do
    let (name, old) ← (fs[i]?).toExcept (.trap .indexOutOfRange)
    return .record family (fs.set i (name, ← replaceIndices old rest v))
  | _, _, _ => .error (.invalid "write to noncollection")

private def contents (p : Place) : EvalM Value := do
  let s ← get
  let cell := if p.resource then (s.resources[p.root]?).map (·.fields) else s.cells[p.root]?
  let v ← liftResult (cell.toExcept (.invalid "missing cell"))
  liftResult (atIndices v p.indices)

-- Pilot inspects the parent place before and after evaluating an index,
-- without reserving/reading the whole collection or snapshotting its value.
-- @ref LLP 0001.002#15-determinism — an outer index cannot repair an invalid parent before it is resolved
def checkIndexBase (p : Place) : EvalM Unit := do
  let _ ← contents p
  return ()

def readPlace (p : Place) : EvalM Value := do
  checkRead p
  let v ← contents p
  if let .resource id := v then checkRead ⟨id, [], true⟩
  return v

def reservation (place : Place) : Value → Place
  | .resource id => ⟨id, [], true⟩
  | _ => place

-- Resolving a field only inspects fixed layout; reading its parent would
-- spuriously conflict with a reservation of a disjoint sibling field.
def fieldPlace (p : Place) (name : String) : EvalM Place := do
  match ← contents p with
  | .record _ fs =>
    let i ← liftResult ((fs.findIdx? (·.1 == name)).toExcept (.invalid "missing field place"))
    return { p with indices := p.indices ++ [i] }
  | .resource id =>
    let r ← liftResult (((← get).resources[id]?).toExcept (.invalid "missing resource"))
    match r.fields with
    | .record _ fs =>
      let i ← liftResult ((fs.findIdx? (·.1 == name)).toExcept (.invalid "missing resource field"))
      return ⟨id, [i], true⟩
    | _ => throw (.invalid "resource payload")
  | _ => throw (.invalid "field place of nonrecord")

def writePlace (p : Place) (v : Value) (structural : Bool) : EvalM Unit := do
  checkWrite p structural
  let s ← get
  if p.resource then
    let r ← liftResult ((s.resources[p.root]?).toExcept (.invalid "missing resource"))
    let fields ← liftResult (replaceIndices r.fields p.indices v)
    set { s with resources := s.resources.set! p.root { r with fields := fields } }
  else
    let old ← liftResult ((s.cells[p.root]?).toExcept (.invalid "missing cell"))
    let new ← liftResult (replaceIndices old p.indices v)
    set { s with cells := s.cells.set! p.root new }

mutual
 def bindings : Pattern → Value → Option (List (Nat × Value))
  | .wild, _ => .some []
  | .bind id sub, v => ((id, v) :: ·) <$> bindings sub v
  | .lit l, v => match literal l with
    | .ok w => if equalValue v w then .some [] else .none
    | .error _ => .none
  | .range a b inc, .int _ n => if a ≤ n && (if inc then n ≤ b else n < b) then .some [] else .none
  | .tuple [], .unit => .some []
  | .tuple ps, .tuple vs => bindItems ps vs
  | .variant fam tag ps, .variant fam' tag' _ vs =>
    if fam == fam' && tag == tag' then bindItems ps vs else .none
  | .record family ps, .record family' vs =>
    if family == family' then bindFields ps vs else .none
  | _, _ => .none
 def bindItems : List Pattern → List Value → Option (List (Nat × Value))
  | [], [] => .some []
  | p :: ps, v :: vs => do return (← bindings p v) ++ (← bindItems ps vs)
  | _, _ => .none
 def bindFields : List (String × Pattern) → List (String × Value) → Option (List (Nat × Value))
  | [], _ => .some []
  | (name, pat) :: ps, vs => do
    let (_, v) ← vs.find? (·.1 == name)
    return (← bindings pat v) ++ (← bindFields ps vs)
end

def install (bs : List (Nat × Value)) : EvalM Unit := bs.forM fun (id, v) => bindValue id v

/-- Restore lexical scope even on control transfer. Values contain no store
references: only inout bindings point to caller cells, so new cells cannot
escape. Reclaiming them keeps loop cost proportional to live locals. -/
def withScope (action : EvalM α) : EvalM α := do
  let env := (← get).env
  let size := (← get).cells.size
  try
    let v ← action
    modify fun s => { s with env := env, cells := s.cells.extract 0 size }
    return v
  catch e =>
    modify fun s => { s with env := env, cells := s.cells.extract 0 size }
    throw e
end Laser

namespace Laser
-- @ref LLP 0007#specification-surface--2026-10-23 — P60 jump exits preserve before routing
 def iterationExit : Except Outcome Value → Bool
  | .ok _ | .error (.breakE _) | .error .continueE
  | .error (.breakTo _ _) | .error (.continueTo _) => true
  | _ => false
 def routeLoop (label : Option String) : Except Outcome Value → EvalM (Option Value)
  | .ok _ | .error .continueE => pure .none
  | .error (.breakE v) => pure (.some v)
  | .error (.continueTo target) => if label == (_root_.Option.some target) then pure .none else throw (Outcome.continueTo target)
  | .error (.breakTo target v) => if label == (_root_.Option.some target) then pure (.some v) else throw (Outcome.breakTo target v)
  | .error e => throw e
end Laser
