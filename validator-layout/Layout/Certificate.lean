import Validator.Arm64.Exec

-- @ref LLP 0002.003#34-producers — [inferred] untrusted layout hints carry no semantic proof.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] the checker uses the existing decoder.
namespace Layout
open Validator Arm64

inductive Edit where
  | unchanged
  | complement
  | deleteJump
  | insertJump
  deriving Repr, BEq, DecidableEq, Inhabited

/-- Word indices, including zero-length new blocks made by deleting a lone b.
An inserted jump follows the old terminator; it is executed only on fallthrough. -/
structure Block where
  oldStart : Nat
  words : Nat
  newStart : Nat
  edit : Edit
  deriving Repr, BEq, DecidableEq, Inhabited

def Block.newWords (b : Block) : Nat :=
  match b.edit with
  | .deleteJump => b.words - 1
  | .insertJump => b.words + 1
  | _ => b.words

structure Certificate where
  oldCodeWords : Nat
  newCodeWords : Nat
  oldEntry : Nat
  newEntry : Nat
  /-- Old address order. -/
  blocks : Array Block
  /-- A permutation of block indices, in new address order. -/
  order : Array Nat
  /-- Untrusted inverse of order; checking both directions is linear. -/
  positions : Array Nat
  deriving Repr, Inhabited

/-- Addresses inside old code must be instruction aligned. Literal bytes keep
their position relative to the beginning of the pool/padding suffix. -/
def Certificate.relocate (c : Certificate) (oldByte : Nat) : Option Nat :=
  if oldByte < 4*c.oldCodeWords then
    if oldByte % 4 != 0 then none else do
      let b ← c.blocks.find? fun b =>
        b.oldStart ≤ oldByte/4 && oldByte/4 < b.oldStart+b.words
      return 4*(b.newStart + (oldByte/4-b.oldStart))
  else some (4*c.newCodeWords + (oldByte-4*c.oldCodeWords))

def Certificate.isLeader (c : Certificate) (oldByte : Nat) : Bool :=
  c.blocks.any fun b => oldByte == 4*b.oldStart

end Layout
