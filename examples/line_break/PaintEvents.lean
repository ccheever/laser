import Std

/- @ref LLP 0038#paint-windows — detached model. Bit zero is the first
   cell. Place wins even on overlapping inputs, as in project_cell.
   Each bit depends only on cells up to and including that position.
   The caller discards high bits and retains the saved byte itself. -/
namespace PaintEvents

open BitVec
abbrev Mask := BitVec 32

-- Scalar reference. Empty boxes preserve the pending place.
-- Text clears it. A place sets it and only the first place is saved.
def pending (p e : Mask) (entry : Bool) : Nat → Bool
  | 0 => entry
  | i + 1 => p.getLsbD i || (e.getLsbD i && pending p e entry i)

def event (p e : Mask) (entry : Bool) (i : Nat) : Bool :=
  if p.getLsbD i then !pending p e entry i else !e.getLsbD i

def visible (p e : Mask) : Mask := ~~~(p ||| e)

def window (p e : Mask) (entry : Bool) : Mask :=
  let sum := ~~~p + visible p e + setWidth 32 (ofBool (!entry))
  visible p e ||| (sum &&& p)

-- A text bit adds two ones and generates a carry. Empty adds one
-- and propagates the carry. A place adds zero and consumes it.
theorem available (p e : Mask) (entry : Bool) (i : Nat) (hi : i ≤ 32) :
    carry i (~~~p) (visible p e) (!entry) = !pending p e entry i := by
  induction i with
  | zero => simp [pending]
  | succ i ih =>
    have h : i < 32 := by omega
    rw [carry_succ, ih (by omega), pending]
    cases hp : p.getLsbD i <;> cases he : e.getLsbD i <;>
      cases hs : pending p e entry i <;>
      simp [visible, h, hp, he, -BitVec.getLsbD_eq_getElem]

theorem agrees (p e : Mask) (entry : Bool) (i : Nat) (hi : i < 32) :
    (window p e entry).getLsbD i = event p e entry i := by
  unfold window
  rw [getLsbD_or, getLsbD_and, getLsbD_add_add_bool hi, available p e entry i (by omega)]
  cases hp : p.getLsbD i <;> cases he : e.getLsbD i <;>
    cases hs : pending p e entry i <;>
    simp [event, visible, hi, hp, he, hs, -BitVec.getLsbD_eq_getElem]

-- Scalar byte ownership. The first place after text wins, even if its
-- byte came from a prior window. The initial byte need not fit in 32 bits.
def saved (p e : Mask) (byte : Nat → Nat) (entry : Option Nat) : Nat → Option Nat
  | 0 => entry
  | i + 1 =>
    let prev := saved p e byte entry i
    if p.getLsbD i then prev.or (some (byte i))
    else if e.getLsbD i then prev else none

theorem saved_pending (p e : Mask) (byte : Nat → Nat) (entry : Option Nat) (n : Nat) :
    (saved p e byte entry n).isSome = pending p e entry.isSome n := by
  induction n with
  | zero => rfl
  | succ i ih =>
    rw [pending, ← ih, saved]
    cases hp : p.getLsbD i <;> cases he : e.getLsbD i <;>
      cases saved p e byte entry i <;> rfl

-- Decode just the paid prefix in ascending order. Skipping an unset bit
-- preserves the saved byte. A visible event consumes it.
def decode (p out : Mask) (byte : Nat → Nat) (entry : Option Nat) : Nat → Option Nat
  | 0 => entry
  | i + 1 =>
    if out.getLsbD i then
      if p.getLsbD i then some (byte i) else none
    else decode p out byte entry i

theorem prefix_correct (p e : Mask) (byte : Nat → Nat) (entry : Option Nat)
    (n : Nat) (bound : n ≤ 32) :
    decode p (window p e entry.isSome) byte entry n = saved p e byte entry n := by
  induction n with
  | zero => rfl
  | succ i ih =>
    rw [decode, agrees p e entry.isSome i (by omega), event,
        ← saved_pending p e byte entry i, ih (by omega), saved]
    cases hp : p.getLsbD i <;> cases he : e.getLsbD i <;>
      cases saved p e byte entry i <;> rfl

-- Compare a list of independently sized windows with a scalar pass
-- over all their cells in order. Offsets are arbitrary natural numbers.
structure Piece where
  places : Mask
  empty : Mask
  byte : Nat → Nat
  size : Nat
  bound : size ≤ 32

inductive Cell where
  | place (byte : Nat)
  | box
  | text

def visit (entry : Option Nat) : Cell → Option Nat
  | .place b => entry.or (some b)
  | .box => entry
  | .text => none

def Piece.cells (w : Piece) (n : Nat) : List Cell :=
  (List.range n).map fun i =>
    if w.places.getLsbD i then .place (w.byte i)
    else if w.empty.getLsbD i then .box else .text

theorem scalar (w : Piece) (n : Nat) (entry : Option Nat) :
    (w.cells n).foldl visit entry = saved w.places w.empty w.byte entry n := by
  induction n with
  | zero => rfl
  | succ i ih =>
    unfold Piece.cells at *
    rw [List.range_succ, List.map_append, List.foldl_append, ih, saved]
    simp only [List.map_cons, List.map_nil, List.foldl_cons, List.foldl_nil]
    cases w.places.getLsbD i <;> cases w.empty.getLsbD i <;> rfl

def applyPiece (entry : Option Nat) (w : Piece) :=
  decode w.places (window w.places w.empty entry.isSome) w.byte entry w.size

theorem compose (pieces : List Piece) (entry : Option Nat) :
    pieces.foldl applyPiece entry =
      (pieces.flatMap fun w => w.cells w.size).foldl visit entry := by
  induction pieces generalizing entry with
  | nil => rfl
  | cons w ws ih =>
    rw [List.foldl_cons, List.flatMap_cons, List.foldl_append, scalar, ih]
    simp only [applyPiece, prefix_correct _ _ _ _ _ w.bound]

#print axioms compose
end PaintEvents
