import Tile.Scalar
import Tile.Output

namespace Tile.IR

open Scalar (Element Value BinOp)

-- @ref LLP 0010#574-if-the-tile-compiler-is-built — [inferred] semantics of a validated, schedule-instantiated tile kernel.

abbrev Shape := Nat × Nat
abbrev Names (α : Type) := List (String × α)

def _root_.Option.require (x : Option α) (message : String) : Except String α :=
  match x with
  | some a => .ok a
  | none => .error message

def lookup (xs : Names α) (name : String) : Except String α :=
  match xs.find? (fun p => p.1 == name) with
  | some p => .ok p.2
  | none => .error ("missing name: " ++ name)

/-- Parameters and compile-time expressions have already been evaluated by
the instance validator. Origins retain mathematical integer index expressions;
the validator's i64 overflow and affine checks are a boundary premise. -/
inductive Index where
  | const (n : Int)
  | var (name : String)
  | add (a b : Index)
  | sub (a b : Index)
  | mul (a b : Index)
  deriving Repr

def Index.eval (env : Names Int) : Index → Except String Int
  | .const n => .ok n
  | .var name => lookup env name
  | .add a b => return (← a.eval env) + (← b.eval env)
  | .sub a b => return (← a.eval env) - (← b.eval env)
  | .mul a b => return (← a.eval env) * (← b.eval env)

structure Tile where
  element : Element
  shape : Shape
  data : List Value
  deriving Repr, DecidableEq

def Tile.get (t : Tile) (r c : Nat) : Except String Value :=
  if r < t.shape.1 && c < t.shape.2 then
    (t.data[r*t.shape.2+c]?).require "short tile"
  else .error "tile index out of bounds"

theorem Tile.get_total (t : Tile) {r c : Nat} (hr : r < t.shape.1) (hc : c < t.shape.2)
    (hlen : t.data.length = t.shape.1*t.shape.2) : ∃ v, t.get r c = .ok v := by
  have hmul := Nat.mul_le_mul_right t.shape.2 (Nat.succ_le_of_lt hr)
  have hidx : r*t.shape.2+c < t.data.length := by
    rw [hlen]
    simp only [Nat.succ_mul] at hmul
    omega
  refine ⟨t.data[r*t.shape.2+c], ?_⟩
  simp [Tile.get, hr, hc, List.getElem?_eq_getElem hidx, Option.require]

def tabulate (e : Element) (shape : Shape) (f : Nat → Nat → Except String Value) :
    Except String Tile := do
  let data ← (List.range shape.1).flatMapM fun r => (List.range shape.2).mapM (f r)
  return ⟨e, shape, data⟩

structure Buffer where
  name : String
  element : Element
  shape : Shape
  /-- None for a read buffer; ownership tile for a write buffer. -/
  ownership : Option Shape
  data : List Value
  deriving Repr

inductive Reduction where
  | sum | max
  deriving Repr, BEq

inductive Op where
  | splat (shape : Shape) (v : Value)
  | load (buffer : String) (origin : Index × Index) (shape : Shape)
      (masked : Bool) (padding : Option Value)
  | binary (op : BinOp) (a b : String)
  | convert (a : String) (to : Element)
  | reduce (op : Reduction) (a : String) (axis : Nat)
  | matmul (a b initial : String) (accumulator : Element)
  | dequant (a : String)
  deriving Repr

def linear (shape : Shape) (origin : Int × Int) (r c : Nat) : Option Nat :=
  let row := origin.1 + (r : Int)
  let col := origin.2 + (c : Int)
  if 0 ≤ row ∧ row < (shape.1 : Int) ∧ 0 ≤ col ∧ col < (shape.2 : Int)
  then some (row.toNat*shape.2+col.toNat) else none

def evalOp (buffers : List Buffer) (indices : Names Int) (env : Names Tile) :
    Op → Except String Tile
  | .splat shape v => tabulate v.element shape (fun _ _ => .ok v)
  | .load name origin shape masked padding => do
    let b ← (buffers.find? (·.name == name)).require "missing buffer"
    if b.ownership.isSome then throw "cannot load output buffer"
    let origin := (← origin.1.eval indices, ← origin.2.eval indices)
    let pad := padding.getD (Scalar.zero b.element)
    tabulate b.element shape fun r c =>
      match linear b.shape origin r c with
      | some i => (b.data[i]?).require "short input buffer"
      | none => if masked then .ok pad else .error "unmasked load out of bounds"
  | .binary op a b => do
    let a ← lookup env a
    let b ← lookup env b
    if a.shape != b.shape then throw "binary shape mismatch"
    tabulate a.element a.shape fun r c => do Scalar.binary op (← a.get r c) (← b.get r c)
  | .convert a to => do
    let a ← lookup env a
    tabulate to a.shape fun r c => do Scalar.convert (← a.get r c) to
  | .reduce op a axis => do
    let a ← lookup env a
    if axis > 1 then throw "reduction axis"
    let shape := if axis = 0 then (1, a.shape.2) else (a.shape.1, 1)
    let extent := if axis = 0 then a.shape.1 else a.shape.2
    tabulate a.element shape fun r c => do
      let acc ← (List.range extent).foldlM (fun acc k => do
        let v ← if axis = 0 then a.get k c else a.get r k
        if op == .max && k == 0 then pure v
        else Scalar.binary (if op == .sum then .add else .max) acc v)
        (Scalar.zero a.element)
      Scalar.canonicalValue acc
  | .matmul a b initial e => do
    let a ← lookup env a
    let b ← lookup env b
    let initial ← lookup env initial
    if a.shape.2 != b.shape.1 || initial.shape != (a.shape.1, b.shape.2) then
      throw "matmul shape mismatch"
    tabulate e initial.shape fun r c => do
      let start ← initial.get r c
      (List.range a.shape.2).foldlM (fun acc k => do
        let av ← Scalar.convert (← a.get r k) e
        let bv ← Scalar.convert (← b.get k c) e
        let product ← Scalar.binary .mul av bv
        Scalar.binary .add acc product) start
  | .dequant a => do
    let a ← lookup env a
    tabulate .f32 (a.shape.1, a.shape.2*32) fun r c => do
      match ← a.get r (c/32) with
      | .packed bytes => pure (.word .f32 (Scalar.dequant bytes ⟨c%32, Nat.mod_lt _ (by decide)⟩))
      | _ => throw "dequant requires q4b32"

structure Carry where
  argument : String
  initial : String
  result : String
  deriving Repr

/-- A block is a sequence ending in done. Loop bodies have lexical scope;
all carries are rebound from the old state before any yield is collected. -/
inductive Code where
  | done
  | letTile (name : String) (op : Op) (next : Code)
  | store (buffer : String) (origin : Index × Index) (value : String) (masked : Bool) (next : Code)
  | loop (index : String) (start stop : Nat) (carries : List Carry)
      (body : Code) (yields : List String) (next : Code)
  deriving Repr

structure Store where
  buffer : String
  origin : Int × Int
  tile : Tile
  masked : Bool
  deriving Repr

structure State where
  values : Names Tile := []
  stores : List Store := []
  deriving Repr

def evalCode (buffers : List Buffer) (indices : Names Int) (code : Code) (state : State) :
    Except String State :=
  match code with
  | .done => .ok state
  | .letTile name op next => do
    let value ← evalOp buffers indices state.values op
    evalCode buffers indices next { state with values := (name, value) :: state.values }
  | .store buffer origin value masked next => do
    let b ← (buffers.find? (·.name == buffer)).require "missing store buffer"
    if b.ownership.isNone then throw "cannot store input buffer"
    let tile ← lookup state.values value
    let origin := (← origin.1.eval indices, ← origin.2.eval indices)
    let event := Store.mk buffer origin tile masked
    evalCode buffers indices next { state with stores := state.stores ++ [event] }
  | .loop index start stop carries body yields next => do
    if stop < start then throw "loop endpoints"
    let initial ← carries.mapM (fun c => lookup state.values c.initial)
    let (final, stores) ← (List.range (stop-start)).foldlM (fun (previous, stores) k => do
      let arguments := (carries.zip previous).map (fun (c, v) => (c.argument, v))
      let inner ← evalCode buffers ((index, (start+k : Nat)) :: indices) body
        ⟨arguments ++ state.values, stores⟩
      let values ← yields.mapM (lookup inner.values)
      if values.length != carries.length then throw "yield arity"
      pure (values, inner.stores)) (initial, state.stores)
    let results := (carries.zip final).map (fun (c, v) => (c.result, v))
    evalCode buffers indices next ⟨results ++ state.values, stores⟩

structure Kernel where
  grid : Shape
  buffers : List Buffer
  code : Code
  deriving Repr

def evalProgram (k : Kernel) (pm pn : Nat) : Except String State :=
  evalCode k.buffers [("pid0", pm), ("pid1", pn)] k.code {}

/-- Extract the unique store for one output and check the ownership boundary.
Validation of the Rust AST is trusted, not re-proved by this evaluator.
These checks also keep malformed interchange files out of the theorem premise. -/
def evalOutput (k : Kernel) (name : String) (shape tile : Shape) (pm pn : Nat) :
    Except String Tile := do
  let state ← evalProgram k pm pn
  let events := state.stores.filter (·.buffer == name)
  match events with
  | [event] =>
    if event.origin != (((pm*tile.1 : Nat) : Int), ((pn*tile.2 : Nat) : Int)) || event.tile.shape != tile then
      throw "store ownership"
    if !event.masked && (pm*tile.1+tile.1 > shape.1 || pn*tile.2+tile.2 > shape.2) then
      throw "unmasked store out of bounds"
    if event.tile.data.length != tile.1*tile.2 then throw "short stored tile"
    return event.tile
  | _ => throw "expected exactly one store for output"

theorem evalOutput_wellFormed {k : Kernel} {name : String} {shape tile : Shape}
    {pm pn : Nat} {t : Tile} (h : evalOutput k name shape tile pm pn = .ok t) :
    t.shape = tile ∧ t.data.length = tile.1*tile.2 := by
  unfold evalOutput at h
  cases he : evalProgram k pm pn with
  | error e => simp [he, Bind.bind, Except.bind] at h
  | ok state =>
    simp only [he, Bind.bind, Except.bind] at h
    split at h
    · split at h
      · cases h
      · split at h
        · cases h
        · split at h
          · cases h
          · have ht := Except.ok.inj h
            subst t
            simp_all
    · cases h

/-- Kernel denotation: evaluate the owner of each in-bounds output element.
An arithmetic error (including integer division by zero) is explicit. -/
def outputAt (k : Kernel) (name : String) (shape tile : Shape) (r c : Nat) :
    Except String Value := do
  if r ≥ shape.1 || c ≥ shape.2 then throw "output index"
  let value ← evalOutput k name shape tile (r/tile.1) (c/tile.2)
  value.get (r%tile.1) (c%tile.2)

def evalKernel (k : Kernel) : Except String (Names (List Value)) := do
  (k.buffers.filter (·.ownership.isSome)).mapM fun b => do
    let tile ← b.ownership.require "missing ownership"
    let rows ← (List.range b.shape.1).flatMapM fun r =>
      (List.range b.shape.2).mapM (outputAt k b.name b.shape tile r)
    return (b.name, rows)

end Tile.IR
