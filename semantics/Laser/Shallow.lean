import Laser.Observe
import Std.Tactic

/-
Draft [inferred]: executable prelude for source-emitted functions, not an Expr
interpreter. Store is explicit value state; inout results remain in caller cells.
@ref LLP 0002.000#p4-obligations-are-generated-modular-over-a-shallow-pure-embedding-and-composed-honestly — validation precedes adequacy claims
-/
namespace Laser.Shallow
abbrev Action := EvalM Value

structure Arg where
  value : Action
  place : Option (EvalM Place) := .none

def read (id : Nat) : Action := do readPlace (← lookup id)
def items (xs : List Action) : EvalM (List Value) := xs.mapM id
def lit (l : Literal) : Action := liftResult (literal l)
def aggregate (make : List Value → Value) (xs : List Action) : Action := do
  return make (← items xs)
def openBlock (xs : List Action) : Action := do
  let mut v := Value.unit
  for x in xs do v ← x
  return v
def block (xs : List Action) : Action := withScope (openBlock xs)
def bind (p : Pattern) (x : Action) : Action := do
  let bs ← liftResult ((bindings p (← x)).toExcept (.invalid "binding pattern"))
  install bs
  return .unit
def indexPlace (base : EvalM Place) (index : Action) : EvalM Place := do
  let p ← base
  checkIndexBase p
  let i ← liftResult (← index).asNat
  checkIndexBase p
  return { p with indices := p.indices ++ [i] }
def index (base : Arg) (index : Action) : Action := do
  match base.place with
  | .some p => readPlace (← indexPlace p index)
  | .none =>
    let v ← base.value
    let i ← liftResult (← index).asNat
    liftResult (atIndices v [i])
def field (base : Arg) (name : String) : Action := do
  match base.place with
  | .some p => readPlace (← fieldPlace (← p) name)
  | .none =>
    match ← base.value with
    | .record _ fs => return (← liftResult ((fs.find? (·.1 == name)).toExcept (.invalid "missing field"))).2
    | _ => throw (.invalid "field of nonrecord")
def record (family : Nat) (layout : List String) (fs : List (String × Action)) : Action := do
  let values ← fs.mapM fun (name, x) => do return (name, ← x)
  let ordered ← liftResult (layout.mapM fun name =>
    (values.find? (·.1 == name)).toExcept (.invalid "missing record field"))
  return .record family ordered
def unary (negate : Bool) (x : Action) : Action := do
  let v ← x
  if negate then
    match v with
    | .int k n => liftResult (checked k (-n))
    | _ => throw (.invalid "negation")
  else return .bool (!(← liftResult v.asBool))
def bin (op : BinOp) (a b : Action) : Action := do
  let x ← a
  if op == .and then
    if ← liftResult x.asBool then b else pure (.bool false)
  else if op == .or then
    if ← liftResult x.asBool then pure (.bool true) else b
  else liftResult (binary op x (← b))
def cast (k : IntKind) (x : Action) : Action := do
  match ← x with
  | .int _ n => liftResult (checked k n)
  | _ => throw (.invalid "cast")
def range (a b : Action) (inclusive : Bool) : Action := do
  let x ← a
  let y ← b
  match x, y with
  | .int k lo, .int _ hi => return .range k lo hi inclusive
  | _, _ => throw (.invalid "range")
def assign (place : EvalM Place) (op : Option BinOp) (x : Action) : Action := do
  let p ← place
  checkWrite p false
  let old ← readPlace p
  let v ← x
  let v ← match op with | .none => pure v | .some o => liftResult (binary o old v)
  writePlace p v false
  return .unit
def branch (cond yes no : Action) : Action := do
  if ← liftResult (← cond).asBool then yes else no
def assertion (cond : EvalM (Value × List Value)) (message : Option Action) : Action := do
  let (v, vs) ← cond
  if ← liftResult v.asBool then return .unit
  if let .some m := message then let _ ← m; pure ()
  throw (.failed vs)
def predicate (cond : Action) : EvalM (Value × List Value) := do
  let v ← cond
  return (v, [v])
def operands (op : BinOp) (a b : Action) : EvalM (Value × List Value) := do
  let x ← a
  let y ← b
  return (← liftResult (binary op x y), [x, y])
def arms (v : Value) : List (Pattern × Option Action × Action) → Action
  | [] => throw (.invalid "nonexhaustive match")
  | (pat, guard, body) :: rest =>
    match bindings pat v with
    | .none => arms v rest
    | .some bs => do
      let answer ← withScope do
        install bs
        let take ← match guard with
          | .none => pure true
          | .some e => liftResult (← e).asBool
        if take then return Option.some (← body) else return Option.none
      match answer with
      | .some v => return v
      | .none => arms v rest
def matchValue (x : Action) (cases : List (Pattern × Option Action × Action)) : Action := do
  arms (← x) cases
def exit (isReturn : Bool) (x : Action) : Action := do
  let v ← x
  throw (if isReturn then .ret v else .breakE v)
def tryValue (x : Action) : Action := do
  match ← x with
  | .variant "Option" 1 _ [v] | .variant "Result" 0 _ [v] => return v
  | v@(.variant "Option" 0 _ _) | v@(.variant "Result" 1 _ _) => throw (.ret v)
  | _ => throw (.invalid "try family")
def iteration (pat : Pattern) (body : Action) (v : Value) : EvalM (Option Value) := withScope do
  let bs ← liftResult ((bindings pat v).toExcept (.invalid "iteration pattern"))
  install bs
  try
    let _ ← body
    return .none
  catch e => match e with
    | .continueE => return .none
    | .breakE v => return .some v
    | e => throw e
def whileLoop : Nat → Action → Action → Action
  | 0, _, _ => throw (.unknown "loop fuel exhausted")
  | fuel + 1, cond, body => do
    if !(← liftResult (← cond).asBool) then return .unit
    match ← iteration .wild body .unit with
    | .some v => return v
    | .none => whileLoop fuel cond body
def forValues : Nat → Pattern → Action → List Value → Action
  | 0, _, _, _ => throw (.unknown "for fuel exhausted")
  | _ + 1, _, _, [] => pure .unit
  | fuel + 1, pat, body, v :: vs => do
    match ← iteration pat body v with
    | .some v => return v
    | .none => forValues fuel pat body vs
def forRange : Nat → Pattern → Action → IntKind → Int → Int → Bool → Action
  | 0, _, _, _, _, _, _ => throw (.unknown "range fuel exhausted")
  | fuel + 1, pat, body, k, lo, hi, inc => do
    if lo > hi || (!inc && lo == hi) then return .unit
    match ← iteration pat body (.int k lo) with
    | .some v => return v
    | .none => if lo == hi then return .unit else forRange fuel pat body k (lo + 1) hi inc
def forLoop (fuel : Nat) (pat : Pattern) (iter : Arg) (body : Action) : Action := do
  let (v, place?) ← match iter.place with
    | .some p => do let p ← p; pure (← readPlace p, Option.some p)
    | .none => do pure (← iter.value, Option.none)
  let old := (← get).loans
  if let .some p := place? then
    modify fun s => { s with loans := ⟨p, s.owner, true, false⟩ :: s.loans }
  try
    let result ← match v with
      | .list vs => forValues fuel pat body vs
      | .bytes bs => forValues fuel pat body (bs.map (fun b => .int .u8 (Int.ofNat b)))
      | .range k lo hi inc => forRange fuel pat body k lo hi inc
      | _ => throw (.invalid "iterable")
    modify fun s => { s with loans := old }
    return result
  catch e => modify fun s => { s with loans := old }; throw e

-- @ref LLP 0007#specification-surface--2026-10-23 — P60 checks surround the body; returns/traps skip preservation
abbrev Observation := EvalM (Value × List Value)
def invariants (clauses : List Observation) : EvalM Unit := do
  for clause in clauses do
    let (v, vs) ← clause
    if !(← liftResult v.asBool) then throw (.checkedFailure .invariant vs)
def measureValue (clause : Observation) (previous : Option Int) : EvalM Int := do
  let (v, vs) ← clause
  match v with
  | .int _ n =>
    if n < 0 || previous.any (n ≥ ·) then throw (.checkedFailure .decreases vs)
    return n
  | _ => throw (.invalid "integer measure")
def measured (id : Nat) (clause : Observation) (body : Action) : Action := do
  let old := (← get).measures
  let n ← measureValue clause ((old.find? (·.1 == id)).map (·.2))
  modify fun s => { s with measures := (id, n) :: old }
  let result ← try pure (Except.ok (← body)) catch e => pure (.error e)
  modify fun s => { s with measures := old }
  liftResult result
structure Contract where
  requires : List Observation := []
  olds : List (Nat × Action) := []
  resultId : Nat := 0
  ensures : List Observation := []

def contracted (id : Nat) (c : Contract) (measure : Option Observation) (body : Action) : Action := do
  for clause in c.requires do
    let (v, vs) ← clause
    if !(← liftResult v.asBool) then throw (.checkedFailure .contract vs)
  let inner : Action := do
    let mut snapshots := []
    for (id, e) in c.olds do snapshots := (id, ← e) :: snapshots
    modify fun s => { s with olds := snapshots }
    let v ← try body catch e => match e with
      | .ret v => pure v
      | e => throw e
    if !c.ensures.isEmpty then bindValue c.resultId v
    for clause in c.ensures do
      let (v, vs) ← clause
      if !(← liftResult v.asBool) then throw (.checkedFailure .contract vs)
    return v
  match measure with
  | .none => inner
  | .some e => measured id e inner

def checkedBody (inv : List Observation) (body : Action) : EvalM (Except Outcome Value) := do
  let result ← try pure (Except.ok (← body)) catch e => pure (.error e)
  if iterationExit result then invariants inv
  return result
def whileHeads : Nat → Option String → List Observation → Option Observation → Action → Action → Option Int → Action
  | 0, _, _, _, _, _, _ => throw (.unknown "loop fuel exhausted")
  | fuel + 1, label, inv, measure, cond, body, previous => do
    let result ← try pure (Except.ok (← cond)) catch e => pure (.error e)
    if iterationExit result && (match result with | .ok _ => false | _ => true) then invariants inv
    match result with
    | .error (.breakTo _ _) | .error (.continueTo _) =>
      match ← routeLoop label result with
      | Option.some v => return v
      | Option.none => return ← whileHeads fuel label inv measure cond body previous
    | _ => pure ()
    if !(← liftResult (← liftResult result).asBool) then return .unit
    let next ← match measure with
      | Option.none => pure previous
      | Option.some e => do pure (Option.some (← measureValue e previous))
    match ← routeLoop label (← checkedBody inv body) with
    | Option.some v => return v
    | Option.none => whileHeads fuel label inv measure cond body next
def whileChecked (fuel : Nat) (label : Option String) (inv : List Observation)
    (measure : Option Observation) (cond body : Action) : Action := do
  invariants inv
  whileHeads fuel label inv measure cond body Option.none

def boundIteration (label : Option String) (inv : List Observation) (measure : Option Observation)
    (pat : Pattern) (body : Action) (v : Value) (previous : Option Int) : EvalM (Option Value × Option Int) := withScope do
  install (← liftResult ((bindings pat v).toExcept (.invalid "iteration pattern")))
  invariants inv
  let next ← match measure with
    | Option.none => pure previous
    | Option.some e => do pure (Option.some (← measureValue e previous))
  return (← routeLoop label (← checkedBody inv body), next)
def forCheckedValues : Nat → Option String → List Observation → Option Observation → Pattern → Action → List Value → Option Int → Action
  | 0, _, _, _, _, _, _, _ => throw (.unknown "for fuel exhausted")
  | _ + 1, _, _, _, _, _, [], _ => pure .unit
  | fuel + 1, label, inv, measure, pat, body, v :: vs, previous => do
    let (exit, next) ← boundIteration label inv measure pat body v previous
    match exit with
    | Option.some v => return v
    | Option.none => forCheckedValues fuel label inv measure pat body vs next
def forCheckedRange : Nat → Option String → List Observation → Option Observation → Pattern → Action → IntKind → Int → Int → Bool → Option Int → Action
  | 0, _, _, _, _, _, _, _, _, _, _ => throw (.unknown "range fuel exhausted")
  | fuel + 1, label, inv, measure, pat, body, k, lo, hi, inc, previous => do
    if lo > hi || (!inc && lo == hi) then return .unit
    let (exit, next) ← boundIteration label inv measure pat body (.int k lo) previous
    match exit with
    | Option.some v => return v
    | Option.none => if lo == hi then return .unit else forCheckedRange fuel label inv measure pat body k (lo + 1) hi inc next
def forChecked (fuel : Nat) (label : Option String) (inv : List Observation) (measure : Option Observation)
    (pat : Pattern) (iter : Arg) (body : Action) : Action := do
  let (v, place?) ← match iter.place with
    | Option.some p => do let p ← p; pure (← readPlace p, Option.some p)
    | Option.none => do pure (← iter.value, Option.none)
  let old := (← get).loans
  if let Option.some p := place? then
    modify fun s => { s with loans := ⟨p, s.owner, true, false⟩ :: s.loans }
  let result ← try
    match v with
    | .list vs => pure (Except.ok (← forCheckedValues fuel label inv measure pat body vs Option.none))
    | .bytes bs => pure (Except.ok (← forCheckedValues fuel label inv measure pat body (bs.map (fun b => .int .u8 (Int.ofNat b))) Option.none))
    | .range k lo hi inc => pure (Except.ok (← forCheckedRange fuel label inv measure pat body k lo hi inc Option.none))
    | _ => throw (.invalid "iterable")
    catch e => pure (.error e)
  modify fun s => { s with loans := old }
  liftResult result

def prepare (owner : Nat) : List (Nat × Bool × Bool) → List Arg → EvalM (List (Nat × Place))
  | [], [] => pure []
  | (id, inout, borrowed) :: ps, a :: args => do
    let place ← if inout then do
      let p ← match a.place with
        | .some p => p
        | .none => throw (.invalid "not a place")
      let _ ← readPlace p
      checkWrite p true
      modify fun s => { s with loans := ⟨p, owner, false, true⟩ :: s.loans.map (fun l =>
        if l.owner == s.owner && overlaps l.place p then { l with owner := owner } else l) }
      pure p
    else if borrowed then
      match a.place with
      | .some action => do
        let p ← action
        let v ← readPlace p
        modify fun s => { s with loans := ⟨p, owner, false, false⟩ :: s.loans }
        allocate v
      | .none => allocate (← a.value)
    else allocate (← a.value)
    return (id, place) :: (← prepare owner ps args)
  | _, _ => throw (.invalid "arity")
def call (params : List (Nat × Bool × Bool)) (args : List Arg) (body : Action) : Action := do
  let s ← get
  if s.depth ≥ 128 then throw (.unknown "function frame budget exhausted")
  let owner := s.nextOwner
  modify fun s => { s with nextOwner := owner + 1 }
  let params ← try prepare owner params args
    catch e => modify fun state => { state with loans := s.loans }; throw e
  modify fun s => { s with env := params, owner := owner, depth := s.depth + 1 }
  let result ← try pure (Except.ok (← body)) catch e => pure (.error e)
  modify fun state => { state with env := s.env, owner := s.owner, loans := s.loans, depth := s.depth, olds := s.olds, cells := state.cells.extract 0 s.cells.size }
  match result with
  | .ok v | .error (.ret v) => return v
  | .error e => throw e
def builtin (name : String) (args : List Action) : Action := do
  liftResult (primitive name (← items args))
def mutate (name : String) (receiver : EvalM Place) (args : List Action) : Action := do
  let p ← receiver
  checkWrite p true
  match ← readPlace p with
  | .list _ => pure ()
  | _ => throw (.invalid "list mutation receiver")
  let old := (← get).loans
  let owner := (← get).nextOwner
  modify fun s => { s with nextOwner := owner + 1, loans := ⟨p, owner, false, true⟩ :: s.loans }
  let vs ← try items args catch e => modify fun s => { s with loans := old }; throw e
  modify fun s => { s with loans := old }
  match ← readPlace p with
  | .list xs =>
    match name, vs with
    | "list.push", [v] => writePlace p (.list (xs ++ [v])) true; return .unit
    | "list.extend", [.list ys] => writePlace p (.list (xs ++ ys)) true; return .unit
    | "list.pop", [] =>
      writePlace p (.list (xs.take (xs.length - 1))) true
      return xs.getLast?.map Laser.some |>.getD Laser.none
    | _, _ => throw (.invalid "list mutation arguments")
  | _ => throw (.invalid "list mutation receiver")

/-- Unknown is not validation. Compare exact values and surviving caller cells,
including integer kinds and enum names, rather than lossy JSON projections. -/
def agrees (deep shallow : Action) : Bool := Id.run do
  let (a, sa) := deep.run.run {}
  let (b, sb) := shallow.run.run {}
  match a, b with
  | .error (.unknown _), _ | _, .error (.unknown _)
  | .error (.invalid _), _ | _, .error (.invalid _) => return false
  | _, _ => return reprStr a == reprStr b && reprStr sa.cells == reprStr sb.cells &&
      reprStr sa.env == reprStr sb.env && reprStr sa.loans == reprStr sb.loans &&
      reprStr sa.measures == reprStr sb.measures

/-- Partial safety admits only fuel-indexed loop exhaustion. Fixed model limits
(frame, step, allocation, parsing) cannot establish trap freedom. -/
def safe : Except Outcome Value → Prop
  | .ok _ | .error (.ret _) => True
  | .error (.unknown reason) => reason = "loop fuel exhausted" ∨ reason = "for fuel exhausted" ∨ reason = "range fuel exhausted"
  | _ => False
def passes : Except Outcome Value → Prop
  | .ok (.variant "Result" 1 _ _) | .error (.ret (.variant "Result" 1 _ _)) => False
  | .ok _ | .error (.ret _) => True
  | _ => False

/-- Execute a function body with explicit value inputs, returning inout values
even on a trap. Entry storage is owned, disjoint and has no ambient loans. -/
def entry (ids : List Nat) (values : List Value) (body : Action) : Except Outcome Value × List Value := Id.run do
  let action : Action := do
    if ids.length != values.length then throw (.invalid "entry arity")
    install (ids.zip values)
    try body catch e => match e with
      | .ret v => return v
      | e => throw e
  let (result, state) := action.run.run {}
  return (result, state.cells.toList)
def inBounds (k : IntKind) (n : Int) : Prop := k.bounds.1 ≤ n ∧ n ≤ k.bounds.2
theorem checked_safe (k : IntKind) (n : Int) (h : inBounds k n) : safe (checked k n) := by
  simp [inBounds] at h
  simp [checked, h.1, h.2, safe]

-- [observed] These reduce the existing primitives; they add no arithmetic law
-- or source-range assumption to the deep semantics.
theorem checked_safe_iff (k : IntKind) (n : Int) : safe (checked k n) ↔ inBounds k n := by
  unfold checked
  split <;> simp_all [safe, inBounds]
theorem binary_add (k k' : IntKind) (a b : Int) :
    binary .add (.int k a) (.int k' b) = checked k (a + b) := by rfl
theorem binary_sub (k k' : IntKind) (a b : Int) :
    binary .sub (.int k a) (.int k' b) = checked k (a - b) := by rfl
theorem binary_mul (k k' : IntKind) (a b : Int) :
    binary .mul (.int k a) (.int k' b) = checked k (a * b) := by rfl

-- [observed] A decision-checked case, not a general adequacy theorem.
theorem literal_validation :
    agrees (eval 10 ⟨[], []⟩ (.lit (.int .i53 3))) (lit (.int .i53 3)) = true := by
  native_decide
end Laser.Shallow
