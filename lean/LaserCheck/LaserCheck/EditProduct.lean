-- @ref LLP 0049.017.010.001#typed-edit-equations
-- The product layer shares the word heap, slots, expressions and
-- checked primitive operations with Laser.Edit.K.
import LaserCheck.EditClient

namespace Laser.Edit.K.Product

abbrev Bytes := Nat → Fin 256

-- Addresses of read-only byte views are in bytes. Writable view
-- addresses are word indices, as in K.store. Inputs may overlap.
def separate (src dst : View) :=
  src.len = 0 ∨ dst.len = 0 ∨ src.base + src.len ≤ 4 * dst.base ∨
    4 * (dst.base + dst.len) ≤ src.base

def legal (src dst : View) :=
  src.len < limit ∧ dst.len < limit ∧ src.base + src.len ≤ 2^64 ∧
    dst.base + dst.len ≤ 2^62 ∧ separate src dst

inductive Mode where
  | bytes | words
  deriving DecidableEq

structure Field where
  name : List Nat
  bits : Nat
  offset : Nat
  size : Nat
  align : Nat
  deriving DecidableEq

inductive Layout where
  | scalar | standard | slab | reprC
  deriving DecidableEq

structure Shape where
  layout : Layout
  origin : List Nat
  name : List Nat
  size : Nat
  align : Nat
  fields : List Field
  deriving DecidableEq

structure Site where
  target : List Nat
  ordinal : Nat
  dst : Nat
  args : List Nat
  deriving DecidableEq

-- Reverse order of mutable-word accesses local to this frame.
-- Immutable byte and table reads are silent. A call records its return
-- before the following command resumes, even for equal contents.
inductive Event where
  | returned (ordinal : Nat)
  | read (address : Nat)
  | wrote (address : Nat) (value : Word)
  deriving DecidableEq

structure Output where
  values : List Nat
  heap : Heap
  events : List Event

structure Frame where
  state : State
  events : List Event

inductive Flow where
  | next (f : Frame)
  | leave (f : Frame)
  | result (o : Output)

abbrev Op := Frame → Option Flow
abbrev Service := Bytes → Views → Heap → Option Output

-- Raw services are useful for counterexamples. Require this proposition
-- before accepting a provider as a total implementation of a signature.
def fits : List Field → List Nat → Prop
  | [],[] => True
  | f::fs,x::xs => x < 2^f.bits ∧ fits fs xs
  | _,_ => False

def borrows (ms : List Mode) (j : Nat) (v : Views) :=
  ms[j]? = some .words ∧ (v j).len < limit ∧ (v j).base + (v j).len ≤ 2^62 ∧
    ∀ i, i < ms.length → i ≠ j → ms[i]? = some .bytes ∧ legal (v i) (v j)

def admits (ms : List Mode) (j : Nat) (shape : Shape) (f : Service) : Prop :=
  (∃ v, borrows ms j v) ∧
  ∀ b v h, borrows ms j v → ∃ o, f b v h = some o ∧ fits shape.fields o.values ∧
    ∀ i, i < (v j).base ∨ (v j).base+(v j).len ≤ i → o.heap i = h i

@[simp] theorem readBack (h : Heap) (i : Nat) (x : Word) :
    write h i x i = x := by simp [write]

def follow (k : Op) : Option Flow → Option Flow
  | some (.next s) => k s
  | other => other

def seq : List Op → Op
  | [] => fun s => some (.next s)
  | x::xs => fun s => follow (seq xs) (x s)

def branch (p : Pred) (yes no : List Op) : Op := fun s => do
  if ← p s.state then seq yes s else seq no s

def leave : Op := fun s => some (.leave s)

def resume (again : Op) : Option Flow → Option Flow
  | some (.leave f) => some (.next f)
  | other => follow again other

def steps (iv : Nat) (body : Op) : Nat → Nat → Op
  | _, 0 => fun s => some (.next s)
  | i, n+1 => fun s =>
    resume (steps iv body (i+1) n) (body {s with state := s.state.set iv i})

def counted (iv : Nat) (lo hi : Expr) (body : Op) : Op := fun s => do
  let i ← lo s.state
  let j ← hi s.state
  steps iv body i (j-i) s

def wordOp (k : Cmd) : Op := fun s => do
  let .more t ← k s.state | none
  return .next {s with state := t}

def access (e : Nat → Heap → Event) (v : Nat) (index : Expr) (k : Cmd) : Op := fun s => do
  let i ← index s.state
  let .more t ← k s.state | none
  return .next ⟨t, e ((s.state.views v).base + i) t.heap :: s.events⟩

def load (d v : Nat) (i : Expr) := access (fun p _ => .read p) v i (K.read d v i)
def store (v : Nat) (i x : Expr) := access (fun p h => .wrote p (h p)) v i (K.store v i x)

def byte (data : Bytes) (v : Nat) (i : Expr) : Expr := fun s => do
  let n ← i s
  let src := s.views v
  if n < src.len then some (data (src.base+n)).val else none

def shl := K.binary fun x y => some ((x * 2^(y%32))%limit)
def rom (table : Array Nat) (i : Expr) : Expr := fun s => do
  table[← i s]?
def half (table : Array Nat) (i : Expr) : Expr := fun s => do
  let n ← i s
  return (← table[n]?) + 256*(← table[n+1]?)

-- IR locals occupy [0,65536). Each product owns a separate block
-- of at most 256 private scalar slots.
def field (id k : Nat) := 65536 + 256*id + k

def values : List Expr → State → Option (List Nat)
  | [],_ => some []
  | x::xs,s => do return (← x s) :: (← values xs s)

def finish (xs : List Expr) : Op := fun s => do
  return .result ⟨← values xs s.state,s.state.heap,s.events⟩

def put : List Nat → List Nat → State → Option State
  | [],[],s => some s
  | d::ds,x::xs,s => put ds xs (s.set d x)
  | _,_,_ => none

def assign (ds : List Nat) (xs : List Expr) : Op := fun s => do
  let t ← put ds (← values xs s.state) s.state
  return .next {s with state := t}

def inputs (s : State) (ids : List Nat) : Views := (K.actual s ids).views

def invoke (bytes : Bytes) (f : Service) (site : Site) (ds : List Nat) : Op := fun s => do
  let o ← f bytes (inputs s.state site.args) s.state.heap
  let t ← put ds o.values {s.state with heap := o.heap}
  return .next ⟨t, .returned site.ordinal :: s.events⟩

def run (body : Op) (args : Views) (h : Heap) : Option Output := do
  let .result out ← body ⟨K.start ⟨args,h⟩,[]⟩ | none
  return out

end Laser.Edit.K.Product
