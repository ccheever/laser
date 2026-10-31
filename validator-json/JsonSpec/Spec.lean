import Validator.Utf8.Spec

/-!
[inferred] Executable, declarative grammar for CONTRACT.md tier (iii).
The recursion follows RFC 8259 productions, independently of structural indexing.
The functional definitions are the specification; `Parses` is only their graph.
-- @ref LLP 0002.003.002#3-decisions — J4: independent specification before parser proofs.
-/
namespace JsonSpec

abbrev Bytes := List UInt8

def maxBytes : Nat := 64 * 1024 * 1024
def maxDepth : Nat := 1024

inductive NumberKind where
  | signed | unsigned | decimal
  deriving DecidableEq, BEq, Repr

inductive Event where
  | arrayOpen | arrayClose | objectOpen | objectClose
  | string (utf8 : Bytes)
  | number (start stop : Nat) (kind : NumberKind)
  | trueValue | falseValue | nullValue
  deriving DecidableEq, BEq, Repr

abbrev Tape := List Event

structure Cursor where
  rest : Bytes
  offset : Nat
  deriving Repr

abbrev Reader (α : Type) := Cursor → Option (α × Cursor)

def whitespace (b : UInt8) : Bool := b == 0x20 || b == 9 || b == 10 || b == 13
def digit (b : UInt8) : Bool := 48 ≤ b && b ≤ 57

def skipSpace : Bytes → Nat → Cursor
  | b :: bs, i => if whitespace b then skipSpace bs (i + 1) else ⟨b :: bs, i⟩
  | [], i => ⟨[], i⟩

def ws (c : Cursor) : Cursor := skipSpace c.rest c.offset

def byte (b : UInt8) : Reader Unit := fun c =>
  match c.rest with
  | a :: rest => if a == b then some ((), ⟨rest, c.offset + 1⟩) else none
  | [] => none

def literal : Bytes → Reader Unit
  | [] => fun c => some ((), c)
  | b :: bs => fun c => do
    let (_, c) ← byte b c
    literal bs c

def scanDigits : Bytes → Nat → Bytes → Bytes × Cursor
  | b :: bs, i, acc =>
    if digit b then scanDigits bs (i + 1) (b :: acc)
    else (acc.reverse, ⟨b :: bs, i⟩)
  | [], i, acc => (acc.reverse, ⟨[], i⟩)

def digits (c : Cursor) : Bytes × Cursor := scanDigits c.rest c.offset []

def hex (b : UInt8) : Option Nat :=
  if digit b then some (b.toNat - 48)
  else if 65 ≤ b && b ≤ 70 then some (b.toNat - 55)
  else if 97 ≤ b && b ≤ 102 then some (b.toNat - 87)
  else none

def hex4 (a b c d : UInt8) : Option Nat := do
  return 4096 * (← hex a) + 256 * (← hex b) + 16 * (← hex c) + (← hex d)

/-- [inferred] UTF-8 encoding of a Unicode scalar; callers exclude surrogates. -/
def encodeScalar (u : Nat) : Bytes :=
  if u < 0x80 then [u.toUInt8]
  else if u < 0x800 then
    [(0xc0 + u / 64).toUInt8, (0x80 + u % 64).toUInt8]
  else if u < 0x10000 then
    [(0xe0 + u / 4096).toUInt8, (0x80 + u / 64 % 64).toUInt8, (0x80 + u % 64).toUInt8]
  else
    [(0xf0 + u / 262144).toUInt8, (0x80 + u / 4096 % 64).toUInt8,
     (0x80 + u / 64 % 64).toUInt8, (0x80 + u % 64).toUInt8]

def surrogateScalar (hi lo : Nat) : Nat := 0x10000 + (hi - 0xd800) * 1024 + lo - 0xdc00

def simpleEscape (b : UInt8) : Option UInt8 :=
  match b.toNat with
  | 34 => some 34 | 92 => some 92 | 47 => some 47
  | 98 => some 8 | 102 => some 12 | 110 => some 10 | 114 => some 13 | 116 => some 9
  | _ => none

/-- [inferred] RFC §7: reverse accumulation keeps even long strings executable. -/
def stringBody : Bytes → Nat → Bytes → Option (Bytes × Cursor)
  | [], _, _ => none
  | 34 :: rest, i, acc => some (acc.reverse, ⟨rest, i + 1⟩)
  | 92 :: 117 :: a :: b :: c :: d :: rest, i, acc => do
    let u ← hex4 a b c d
    if 0xd800 ≤ u && u ≤ 0xdbff then
      match rest with
      | 92 :: 117 :: e :: f :: g :: h :: tail => do
        let v ← hex4 e f g h
        if 0xdc00 ≤ v && v ≤ 0xdfff then
          stringBody tail (i + 12) ((encodeScalar (surrogateScalar u v)).reverse ++ acc)
        else none
      | _ => none
    else if 0xdc00 ≤ u && u ≤ 0xdfff then none
    else stringBody rest (i + 6) ((encodeScalar u).reverse ++ acc)
  | 92 :: b :: rest, i, acc => do
    let u ← simpleEscape b
    stringBody rest (i + 2) (u :: acc)
  | b :: rest, i, acc =>
    if b < 32 || b == 92 then none else stringBody rest (i + 1) (b :: acc)

def string : Reader Bytes := fun c => do
  let (_, c) ← byte 34 c
  stringBody c.rest c.offset []

def decimalDigits (n : Nat) : Bytes := (toString n).toUTF8.toList

def digitsLE (a b : Bytes) : Bool :=
  a.length < b.length || (a.length == b.length && (a == b || a.lex b))

def exponentMagnitude (ds : Bytes) : Nat :=
  ds.foldl (fun n d => 10 * n + d.toNat - 48) 0

def overflowMidpoint : Nat := 2^1024 - 2^970

/-- [inferred] Compare an exact decimal coefficient × 10^scale with the midpoint.
For equal decimal orders, pad to the midpoint's width and compare digits. Any
remaining digits can only increase a value already equal to the midpoint. -/
def decimalFits (coefficient : Bytes) (scale : Int) : Bool :=
  let ds := coefficient.dropWhile (· == 48)
  if ds.isEmpty then true else
  let bound := decimalDigits overflowMidpoint
  let order := (ds.length : Int) + scale
  if order != (bound.length : Int) then order < (bound.length : Int)
  else (ds.take bound.length ++ List.replicate (bound.length - ds.length) 48).lex bound

def number : Reader Event := fun start => do
  let negative := start.rest.head? == some 45
  let c ← if negative then (byte 45 start).map Prod.snd else some start
  let (whole, c) ← match c.rest with
    | 48 :: _ => do
      let (_, c) ← byte 48 c
      pure (([48] : Bytes), c)
    | b :: _ => if 49 ≤ b && b ≤ 57 then some (digits c) else none
    | [] => none
  let hasDot := c.rest.head? == some 46
  let (fraction, c) ← if hasDot then do
      let (_, c) ← byte 46 c
      let (ds, c) := digits c
      if ds.isEmpty then none else some (ds, c)
    else some ([], c)
  let hasExp := c.rest.head? == some 101 || c.rest.head? == some 69
  let (exponent, c) ← if hasExp then do
      let (_, c) ← match c.rest.head? with
        | some b => byte b c
        | none => none
      let neg := c.rest.head? == some 45
      let signed := neg || c.rest.head? == some 43
      let c ← if signed then do
          let b ← c.rest.head?
          (byte b c).map Prod.snd
        else some c
      let (ds, c) := digits c
      if ds.isEmpty then none else
        let magnitude : Int := exponentMagnitude ds
        some (if neg then -magnitude else magnitude, c)
    else some (0, c)
  let kind ← if hasDot || hasExp then
      if decimalFits (whole ++ fraction) (exponent - (fraction.length : Int))
      then some NumberKind.decimal else none
    else if negative then
      if digitsLE whole (decimalDigits (2^63)) then some NumberKind.signed else none
    else if digitsLE whole (decimalDigits (2^63 - 1)) then some NumberKind.signed
    else if digitsLE whole (decimalDigits (2^64 - 1)) then some NumberKind.unsigned
    else none
  return (.number start.offset c.offset kind, c)

/-- [inferred] RFC §§4–5: nonempty comma-separated items, followed by a closer.
Each iteration consumes at least an item and a comma. The source byte count
is thus a conservative structural recursion bound, not a further profile limit.
`empty` is true only before the first item, so a trailing comma is refused. -/
def separated (item : Reader Tape) (close : UInt8) :
    Nat → Bool → Cursor → Tape → Option (Tape × Cursor)
  | 0, _, _, _ => none
  | fuel + 1, empty, c, acc => do
    let c := ws c
    if empty && c.rest.head? == some close then
      let (_, c) ← byte close c
      return (acc.reverse, c)
    let (events, c) ← item c
    let acc := events.reverse ++ acc
    let c := ws c
    if c.rest.head? == some close then
      let (_, c) ← byte close c
      return (acc.reverse, c)
    let (_, c) ← byte 44 c
    separated item close fuel false c acc

/-- [inferred] `depth` is the number of containers still permitted to open.
The recursive grammar uses a smaller depth only when entering a container;
scalars at depth zero remain permitted. -/
def value (sourceBytes : Nat) : Nat → Reader Tape
  | depth, c => do
    let c := ws c
    match c.rest.head? with
    | some 34 =>
      let (s, c) ← string c
      return ([.string s], c)
    | some 116 =>
      let (_, c) ← literal [116, 114, 117, 101] c
      return ([.trueValue], c)
    | some 102 =>
      let (_, c) ← literal [102, 97, 108, 115, 101] c
      return ([.falseValue], c)
    | some 110 =>
      let (_, c) ← literal [110, 117, 108, 108] c
      return ([.nullValue], c)
    | some 91 =>
      match depth with
      | 0 => none
      | d + 1 => do
        let (_, c) ← byte 91 c
        let (ts, c) ← separated (value sourceBytes d) 93 (sourceBytes + 1) true c []
        return (.arrayOpen :: ts ++ [.arrayClose], c)
    | some 123 =>
      match depth with
      | 0 => none
      | d + 1 => do
        let (_, c) ← byte 123 c
        let member : Reader Tape := fun c => do
          let (key, c) ← string c
          let (_, c) ← byte 58 (ws c)
          let (ts, c) ← value sourceBytes d c
          return (.string key :: ts, c)
        let (ts, c) ← separated member 125 (sourceBytes + 1) true c []
        return (.objectOpen :: ts ++ [.objectClose], c)
    | _ =>
      let (n, c) ← number c
      return ([n], c)

def parse (input : ByteArray) : Option Tape := do
  if input.size > maxBytes then none else do
    let bs := input.data.toList
    if !Validator.Utf8.Spec.valid (bs.map (fun b => BitVec.ofNat 8 b.toNat)) then none else do
      let (ts, c) ← value input.size maxDepth ⟨bs, 0⟩
      if (ws c).rest.isEmpty then some ts else none

/-- [inferred] Graph of the functional specification, not a second grammar. -/
def Parses (input : ByteArray) (tape : Tape) : Prop := parse input = some tape

theorem parse_iff (input : ByteArray) (tape : Tape) :
    parse input = some tape ↔ Parses input tape := Iff.rfl

theorem deterministic {b : ByteArray} {t u : Tape}
    (ht : Parses b t) (hu : Parses b u) : t = u := by
  exact Option.some.inj (ht.symm.trans hu)

end JsonSpec
