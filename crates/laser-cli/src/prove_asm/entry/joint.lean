-- @ref LLP 0049.019.006#one-image
-- The inspector supplies the symbol lookup and word comparison.
-- Replay layout arithmetic separately over the emitted positions.
namespace Laser.Portable

structure LinkedEntry where
  source : Definition
  symbol : List Nat
  origin : Nat
  offset : Nat
  alignment : Nat
  words : List Nat
  labels : List Nat
  names : Option (List (List Nat × Nat))
  gpr : List Nat
  simd : List Nat
  nzcv : Bool

def LinkedEntry.bytes (a : LinkedEntry) := 4 * a.words.length

def LinkedEntry.apart (a b : LinkedEntry) :=
  (a.origin + a.bytes ≤ b.origin ∨ b.origin + b.bytes ≤ a.origin) ∧
  (a.offset + a.bytes ≤ b.offset ∨ b.offset + b.bytes ≤ a.offset)

instance (a b : LinkedEntry) : Decidable (a.apart b) := by
  unfold LinkedEntry.apart
  infer_instance

def placedEntries : List LinkedEntry → Bool
  | [] => true
  | a::rest =>
    decide (a.bytes > 0 ∧ a.alignment ∈ [4,8,16,32,64] ∧ a.origin % a.alignment = 0 ∧
      a.origin + a.bytes ≤ 18446744073709551616 ∧ a.offset % 4 = 0) &&
    rest.all (fun b => decide (a.source.name ≠ b.source.name ∧ a.symbol ≠ b.symbol ∧ a.apart b)) &&
    placedEntries rest
