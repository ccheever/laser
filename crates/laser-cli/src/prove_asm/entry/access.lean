-- @ref LLP 0049.017.013.010#memory-effects
namespace Batch

inductive Mode where
  | offset | pre | post
  deriving DecidableEq

structure Access where
  load : Bool
  vector : Bool
  first : Nat
  second : Option Nat
  base : Nat
  mode : Mode
  bytes : Int
  deriving DecidableEq

namespace Access

def signed (raw half : Nat) : Int :=
  if raw < half then raw else (raw : Int) - 2*half

-- Match all fixed bits. Pair displacement is scaled by element
-- width, single writeback is in bytes, offset singles are unsigned.
def decode (w : Nat) : Option Access := do
  let d := w%32
  let a := w/32%32
  let e := w/1024%32
  let load := w/4194304%2
  let common := load*4194304 + a*32+d
  let q := (w/2^26)%2 == 1
  let unit : Nat := if q then 16 else 4
  let good := fun r => if q then Quad.allowed r else decide (r < 16)
  guard (a < 16 && good d)
  let mode := w/2^23%4
  let pair := (if q then 0xac000000 else 0x28000000) + mode*2^23
  let raw := w/32768%128
  if w == pair + raw*32768 + e*1024 + common then
    guard (good e && (load == 0 || d != e))
    let how ← match mode with
      | 1 => some Mode.post
      | 2 => some Mode.offset
      | 3 => some Mode.pre
      | _ => none
    guard (q || how == .offset || (d != a && e != a))
    return ⟨load == 1,q,d,some e,a,how,signed raw 64 * unit⟩
  let op := (if q then 0x3c800000 else 0xb8000000) + common
  let k := w/1024%4096
  if w == op + 0x01000000 + k*1024 then
    return ⟨load == 1,q,d,none,a,.offset,k*unit⟩
  let raw := w/4096%512
  let form := op + raw*4096
  guard ((q || d != a) && raw%4 == 0)
  if w == form + 0x400 then return ⟨load == 1,q,d,none,a,.post,signed raw 256⟩
  guard (w == form + 0xc00)
  return ⟨load == 1,q,d,none,a,.pre,signed raw 256⟩

-- This check covers typed constructors too, including the older
-- non-updating forms. Q and X are different register banks.
def authorized (op : Access) (edit : Bool) (writes : List Nat) : Bool :=
  let ok := fun d => writes.contains (if op.vector then 32+d else d)
  (op.load || edit) &&
  (!op.load || (op.second != some op.first && ok op.first && op.second.all ok)) &&
  (op.mode == .offset || (writes.contains op.base &&
    (op.vector || (op.base != op.first && op.second != some op.base))))

-- Use signed arithmetic until both addresses have been checked.
-- The updated position may be one-past even on a terminal path.
def positions (op : Access) (cursor width : Nat) : Option (Nat × Nat) := do
  guard (op.bytes % 4 == 0 && decide (cursor ≤ width))
  let shifted := (cursor : Int) + op.bytes/4
  let atCell := if op.mode == .post then (cursor : Int) else shifted
  let after := if op.mode == .offset then (cursor : Int) else shifted
  let cells : Nat := (if op.vector then 4 else 1) * (if op.second.isSome then 2 else 1)
  guard (0 ≤ atCell ∧ atCell+cells ≤ width ∧ 0 ≤ after ∧ after ≤ width)
  return (atCell.toNat,after.toNat)

theorem inside {op : Access} {j width i k : Nat}
    (ok : op.positions j width = some (i,k)) :
    i + (if op.vector then 4 else 1) * (if op.second.isSome then 2 else 1) ≤ width ∧
    k ≤ width ∧ (op.mode = .post → i = j) ∧ (op.mode = .offset → k = j) ∧
    (op.mode ≠ .post → (i : Int) = (j : Int) + op.bytes/4) ∧
    (op.mode ≠ .offset → (k : Int) = (j : Int) + op.bytes/4) := by
  simp only [positions, guard, bind, Option.bind] at ok
  split at ok <;> try contradiction
  split at ok <;> try contradiction
  cases t : op.mode <;> simp [t] at * <;> omega

end Access
end Batch
