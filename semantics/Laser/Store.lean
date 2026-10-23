import Laser.Primitives
def Option.toExcept (v : Option α) (e : ε) : Except ε α :=
  match v with | .some a => .ok a | .none => .error e

namespace Laser

structure Place where
  root : Nat
  indices : List Nat := []
  deriving Repr, Inhabited

structure Loan where
  place : Place
  owner : Nat
  iteration : Bool := false
  exclusive : Bool := true
  deriving Repr

structure Store where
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

def tick : EvalM Unit := do
  let s ← get
  if s.remaining == 0 then throw (.unknown "step budget exhausted")
  set { s with remaining := s.remaining - 1 }

def allocate (v : Value) : EvalM Place := do
  let s ← get
  set { s with cells := s.cells.push v }
  return ⟨s.cells.size, []⟩

def bindPlace (id : Nat) (p : Place) : EvalM Unit :=
  modify fun s => { s with env := (id, p) :: s.env }

def bindValue (id : Nat) (v : Value) : EvalM Unit := do bindPlace id (← allocate v)

def lookup (id : Nat) : EvalM Place := do
  match (← get).env.find? (·.1 == id) with
  | .some (_, p) => return p
  | .none => throw (.invalid s!"unbound declaration {id}")

def overlaps (a b : Place) : Bool :=
  a.root == b.root && (a.indices.isPrefixOf b.indices || b.indices.isPrefixOf a.indices)

def checkRead (p : Place) : EvalM Unit := do
  let s ← get
  if s.loans.any (fun l => l.exclusive && !l.iteration && l.owner != s.owner && overlaps p l.place) then
    throw (.trap .accessConflict)

def checkWrite (p : Place) : EvalM Unit := do
  let s ← get
  if s.loans.any (fun l => l.iteration && overlaps p l.place) then throw (.trap .iterInvalidated)
  if s.loans.any (fun l => l.owner != s.owner && overlaps p l.place) then throw (.trap .accessConflict)

def atIndices : Value → List Nat → Except Outcome Value
  | v, [] => .ok v
  | .list xs, i :: rest | .tuple xs, i :: rest => do
    let v ← (xs[i]?).toExcept (.trap .indexOutOfRange)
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
  | _, _, _ => .error (.invalid "write to noncollection")

def readPlace (p : Place) : EvalM Value := do
  checkRead p
  let v ← liftResult (((← get).cells[p.root]?).toExcept (.invalid "missing cell"))
  liftResult (atIndices v p.indices)

def writePlace (p : Place) (v : Value) : EvalM Unit := do
  checkWrite p
  let s ← get
  let old ← liftResult ((s.cells[p.root]?).toExcept (.invalid "missing cell"))
  let new ← liftResult (replaceIndices old p.indices v)
  set { s with cells := s.cells.set! p.root new }

mutual
 def bindings : Pattern → Value → Option (List (Nat × Value))
  | .wild, _ => .some []
  | .bind id sub, v => ((id, v) :: ·) <$> bindings sub v
  | .lit l, v => match literal l with
    | .ok w => if compareValue v w == .eq then .some [] else .none
    | .error _ => .none
  | .range a b inc, .int _ n => if a ≤ n && (if inc then n ≤ b else n < b) then .some [] else .none
  | .tuple [], .unit => .some []
  | .tuple ps, .tuple vs => bindItems ps vs
  | .variant fam tag ps, .variant fam' tag' _ vs =>
    if fam == fam' && tag == tag' then bindItems ps vs else .none
  | _, _ => .none
 def bindItems : List Pattern → List Value → Option (List (Nat × Value))
  | [], [] => .some []
  | p :: ps, v :: vs => do return (← bindings p v) ++ (← bindItems ps vs)
  | _, _ => .none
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
