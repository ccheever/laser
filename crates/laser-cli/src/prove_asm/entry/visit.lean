-- @ref LLP 0049.017.013.004#the-visit-contract
namespace Local

structure Summary where
  id : Nat
  arity : Nat
  result : E
  deriving DecidableEq

structure Definition where
  id : Nat
  formals : List Nat
  body : List Stmt

structure Convention where
  id : Nat
  pc : Nat
  inputs : List Nat
  output : Nat
  writes : List Nat

inductive Statement where
  | bind (id : Nat) (v : Term)
  | load (id root i : Nat)
  | store (root i : Nat) (v : Term)
  | call (id callee : Nat) (args : List Term)
  | branch (v : Term) (yes no : List Statement)

structure Loop where
  miss : Term
  setup : List Stmt
  iv : Nat
  body : List Statement
  result : Term

-- Positions in the event history are global across both roots. Each
-- read and helper return also gets its own fresh sample on this path.
inductive Visit where
  | next (carry : List E)
  | read (root : Nat) (rest : Visit)
  | write (root : Nat) (v : E) (rest : Visit)
  | call (callee : Summary) (args : List E) (rest : Visit)
  | branch (v : E) (yes no : Visit)
  deriving DecidableEq

structure Plan where
  miss : E
  initial : List E
  body : Visit
  result : E
  deriving DecidableEq

inductive Event where
  | read (root index : Nat) (value : Word)
  | write (root index : Nat) (value : Word)
  | call (id : Nat) (args : List Word) (value : Word)

structure State where
  mem : Memory
  carry : List Word
  history : List Event := []

def State.put (s : State) (root i : Nat) (x : Word) : State :=
  {s with
    mem := fun b j => if b = root ∧ j = i then x else s.mem b j
    history := .write root i x :: s.history}

theorem distinct (s : State) (b i : Nat) (x : Word) (d j : Nat) (h : d ≠ b ∨ j ≠ i) :
    (s.put b i x).mem d j = s.mem d j := by
  unfold State.put
  simp only
  split <;> grind

def vector (xs : List Word) : Inputs := fun j => xs[j]?.getD 0

def Visit.run (i : Nat) (args : Inputs) (s : State) (samples : Inputs) (n : Nat) :
    Visit → State
  | .next values => {s with carry := values.map (fun e => e.eval args samples)}
  | .read b r =>
    let v := s.mem b i
    r.run i args {s with history := .read b i v :: s.history}
      (fun j => if j = n then v else samples j) (n+1)
  | .write b e r => r.run i args (s.put b i (e.eval args samples)) samples n
  | .call sub actual r =>
    let xs := actual.map (fun e => e.eval args samples)
    let v := sub.result.eval (vector xs) (fun _ => 0)
    r.run i args {s with history := .call sub.id xs v :: s.history}
      (fun j => if j = n then v else samples j) (n+1)
  | .branch e a b =>
    if e.eval args samples = 0 then a.run i args s samples n else b.run i args s samples n

def atHeader (s : State) (i remaining : Nat) :=
  vector (BitVec.ofNat 32 i :: BitVec.ofNat 32 remaining :: s.carry)

def execute (body : Visit) : Nat → Nat → State → State
  | 0, _, s => s
  | n+1, i, s =>
    execute body n (i+1) (body.run i (atHeader s i (n+1)) s (fun _ => 0) 0)

structure Answer where
  result : Word
  cells : Memory
  history : List Event

def Plan.run (p : Plan) (r : Wide) (m : Memory) : Answer :=
  let a := low r
  let len := (a 1).toNat
  if (a 3).toNat < len then ⟨p.miss.eval a (fun _ => 0),m,[]⟩ else
  let init := p.initial.map (fun e => e.eval a (fun _ => 0))
  let s := execute p.body len 0 ⟨m,init,[]⟩
  ⟨p.result.eval (atHeader s len 0) (fun _ => 0),s.mem,s.history.reverse⟩

-- The original lengths need not remain in registers. This invariant
-- justifies exactly the W operations accepted for every next edge.
def Ready (left right : Word) (i n : Nat) :=
  i+n = left.toNat ∧ left.toNat ≤ right.toNat

theorem advance {left right : Word} {i n : Nat} (h : Ready left right i (n+1)) :
    Ready left right (i+1) n ∧ SpanOK i 1 left.toNat ∧ SpanOK i 1 right.toNat ∧
    (BitVec.ofNat 32 i + 1).toNat = i+1 ∧ (BitVec.ofNat 32 (n+1) - 1).toNat = n := by
  have lt := left.isLt
  unfold Ready at *
  rw [span_iff, span_iff]
  have one : (1 : BitVec 32).toNat = 1 := rfl
  simp only [BitVec.toNat_add, BitVec.toNat_sub, BitVec.toNat_ofNat, one]
  omega

theorem Visit.elsewhere (t : Visit) (i : Nat) (a : Inputs) (s : State) (v : Inputs)
    (n d j : Nat) (h : j ≠ i) : (t.run i a s v n).mem d j = s.mem d j := by
  induction t generalizing s v n with
  | next => rfl
  | read _ _ ih => simp only [Visit.run]; exact ih _ _ _
  | call _ _ _ ih => simp only [Visit.run]; exact ih _ _ _
  | write _ _ _ ih =>
    simp only [Visit.run]
    exact (ih _ _ _).trans (distinct _ _ _ _ _ _ (Or.inr h))
  | branch _ _ _ yes no => simp only [Visit.run]; split <;> apply_assumption

theorem suffix (t : Visit) (i n : Nat) (s : State) (d j : Nat) (h : i+n ≤ j) :
    (execute t n i s).mem d j = s.mem d j := by
  induction n generalizing i s with
  | zero => rfl
  | succ k ih =>
    rw [execute]
    exact (ih _ _ (by omega)).trans (t.elsewhere _ _ _ _ _ _ _ (by omega))

-- Step the machine header with actual W addition and subtraction.
-- Stop on an invalid span, a wrapped index or an exhausted trip count.
def machine (t : Visit) (left right : Word) : Nat → Nat → Nat → State → Option State
  | 0, _, n, s => if n = 0 then some s else none
  | k+1, i, n, s => do
    guard (n ≠ 0 ∧ SpanOK i 1 left.toNat ∧ SpanOK i 1 right.toNat)
    let next := (BitVec.ofNat 32 i + 1).toNat
    guard (i < next)
    machine t left right k next (BitVec.ofNat 32 n - 1).toNat
      (t.run i (atHeader s i n) s (fun _ => 0) 0)

theorem rounds (t : Visit) (left right : Word) (n i : Nat) (s : State)
    (h : Ready left right i n) :
    machine t left right n i n s = some (execute t n i s) := by
  induction n generalizing i s with
  | zero => simp [machine,execute]
  | succ k ih =>
    obtain ⟨here,first,second,up,down⟩ := advance h
    rw [machine, up, down, execute]
    simp [first,second,guard,ih _ _ here]

def Plan.checkedRun (p : Plan) (r : Wide) (m : Memory) : Option Answer := do
  let a := low r
  let len := (a 1).toNat
  if (a 3).toNat < len then return ⟨p.miss.eval a (fun _ => 0),m,[]⟩
  let init := p.initial.map (fun e => e.eval a (fun _ => 0))
  let s ← machine p.body (a 1) (a 3) len 0 len ⟨m,init,[]⟩
  return ⟨p.result.eval (atHeader s len 0) (fun _ => 0),s.mem,s.history.reverse⟩

theorem agree (p : Plan) (r : Wide) (m : Memory) :
    p.checkedRun r m = some (p.run r m) ∧
    ∀ d j, (low r 1).toNat ≤ j → (p.run r m).cells d j = m d j := by
  unfold Plan.checkedRun Plan.run
  simp only
  split
  · exact ⟨rfl,fun _ _ _ => rfl⟩
  · next h =>
    have start : Ready (low r 1) (low r 3) 0 (low r 1).toNat :=
      ⟨Nat.zero_add _, Nat.le_of_not_gt h⟩
    rw [rounds _ _ _ _ _ _ start]
    exact ⟨rfl,fun d j hj => suffix _ _ _ _ d j (by simpa using hj)⟩

def formal (ids : List Nat) : Env :=
  ids.zipIdx.map fun (id,i) => (id,.data (.arg i))

def definition (d : Definition) : Option Summary := do
  guard d.formals.Nodup
  let .done _ v ← portable 257 (formal d.formals) 0 d.body | none
  guard (Group.small v)
  return ⟨d.id,d.formals.length,v⟩

def compile (roots : Env) (defs : List Summary) (iv : Nat) (ids : List Nat) :
    Nat → Env → Nat → List Statement → Option Visit
  | 0, _, _, _ => none
  | fuel+1, env, n, body => do
    let s::tail := body | return .next (← ids.mapM (datum env))
    let step := compile roots defs iv ids fuel
    let put := fun id v => assignReg env id (.data v)
    match s with
    | .bind id v =>
      let e ← v.resolve env
      guard (id != iv && Group.small e)
      step (put id e) n tail
    | .load id root i =>
      let .addr b _ ← roots.lookup root | none
      guard (id != iv && i == iv)
      return .read b (← step (put id (.sample n)) (n+1) tail)
    | .store root i v =>
      let .addr b true ← roots.lookup root | none
      guard (i == iv)
      return .write b (← v.resolve env) (← step env n tail)
    | .call id key actual =>
      let d ← defs.find? (fun a => a.id == key)
      guard (id != iv && d.arity == actual.length)
      return .call d (← actual.mapM (fun a => a.resolve env))
        (← step (put id (.sample n)) (n+1) tail)
    | .branch v a b =>
      return .branch (← v.resolve env) (← step env n (a++tail)) (← step env n (b++tail))

def reference (params : List Param) (defs : List Definition) (p : Loop) (cut : Cut) :
    Option Plan := do
  let env := start true 0 params
  let values ← setupLocals env p.setup
  let ids := cut.carried.map Prod.fst
  guard (p.iv::ids).Nodup
  let atCut := arguments ids
  let body ← compile env (← defs.mapM definition) p.iv ids 257
    ((p.iv,.data (.arg 0))::atCut) 0 p.body
  return ⟨← p.miss.resolve env, ← ids.mapM (datum values), body, ← p.result.resolve atCut⟩

end Local
