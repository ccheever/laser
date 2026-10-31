import Std

/-! [inferred] Independent strict LZ4 block grammar, over logical bytes only.
Sources and profile choices are mapped in ../SPEC.md.
-- @ref LLP 0002.003#3-the-showcase-design — independent byte specification for the decompressor.
-/
namespace Lz4Spec

def maxBytes : Nat := 2 ^ 30

structure Match where
  offset : Nat
  length : Nat
  deriving DecidableEq, Repr

structure Sequence where
  literals : ByteArray
  matchCopy : Option Match

/-- [inferred] A saturated nibble requires a terminated extension, even for +0.
The limit bounds mathematical lengths, rather than choosing a machine word. -/
def extension (input : ByteArray) (limit pos total : Nat) : Option (Nat × Nat) :=
  if h : pos < input.size then
    let b := input[pos].toNat
    if total + b > limit then none
    else if b = 255 then extension input limit (pos + 1) (total + b)
    else some (total + b, pos + 1)
  else none
termination_by input.size - pos

def readLength (input : ByteArray) (limit nibble base pos : Nat) : Option (Nat × Nat) :=
  if nibble + base > limit then none
  else if nibble = 15 then extension input limit pos (nibble + base)
  else some (nibble + base, pos)

/-- [inferred] A sequence is literals followed by either an offset/match length,
or input end. In particular, a final token's low nibble is irrelevant. -/
def sequence (input : ByteArray) (cap pos : Nat) : Option (Sequence × Nat) := do
  if h : pos < input.size then
    let token := input[pos].toNat
    let (lit, p) ← readLength input cap (token / 16) 0 (pos + 1)
    if p + lit > input.size then none else do
      let literals := input.extract p (p + lit)
      let q := p + lit
      if q = input.size then
        some (⟨literals, none⟩, q)
      else if hq : q + 1 < input.size then do
        let offset := input[q].toNat + 256 * input[q + 1].toNat
        let (len, next) ← readLength input cap (token % 16) 4 (q + 2)
        some (⟨literals, some ⟨offset, len⟩⟩, next)
      else none
  else none

/-- [inferred] The history's last `offset` bytes repeat periodically.
For 0 < offset ≤ history.size this is exactly the increasing-byte recurrence,
including when length > offset. Invalid offsets are refused before this call. -/
def matchBytes (history : ByteArray) (offset length : Nat) : ByteArray :=
  ⟨Array.ofFn fun j : Fin length =>
    history[history.size - offset + j.val % offset]!⟩

def ending (lastMatch : Option Nat) (finalLiterals decoded : Nat) : Bool :=
  match lastMatch with
  | none => true
  | some start => finalLiterals ≥ 5 && decoded ≥ start + 12

/-- [inferred] Each nonfinal sequence consumes input; there is no guessed fuel.
The last-match position is a decoded position, before that match's first byte. -/
def sequences (input : ByteArray) (cap pos : Nat) (history : ByteArray)
    (lastMatch : Option Nat) : Option ByteArray := do
  let (s, next) ← sequence input cap pos
  if history.size + s.literals.size > cap then none else do
    let out := history ++ s.literals
    match s.matchCopy with
    | none =>
      if next = input.size && ending lastMatch s.literals.size out.size then some out
      else none
    | some m =>
      if m.offset = 0 ∨ m.offset > out.size ∨ out.size + m.length > cap then none
      else if _h : pos < next ∧ next ≤ input.size then
        sequences input cap next (out ++ matchBytes out m.offset m.length) (some out.size)
      else none
termination_by input.size - pos

def decode (input : ByteArray) (cap : Nat) : Option ByteArray := do
  if input.size = 0 ∨ input.size > maxBytes ∨ cap > maxBytes then none
  else if cap = 0 then
    if input = ⟨#[0]⟩ then some ByteArray.empty else none
  else do
    let out ← sequences input cap 0 ByteArray.empty none
    if out.size ≤ cap then some out else none

end Lz4Spec
