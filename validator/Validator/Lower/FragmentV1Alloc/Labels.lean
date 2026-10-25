import Validator.Lower.FragmentV1Alloc.Symbolic
import Validator.Lower.FragmentV1Encode.Layout
import Std.Data.TreeMap.Raw.Basic

/-!
[inferred] Resolve symbolic labels with a balanced map before invoking B1's
layout. Its instruction encoder, pool placement and image checker stay in use.
-- @ref LLP 0002.003#34-producers — fixed four-byte words make label erasure preserve offsets.
-/
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1

abbrev Labels := Std.TreeMap.Raw String Nat Ord.compare

def labelOffset (labels : Labels) (name : Encode.Label) : LowerM Nat :=
  requireSome (labels.get? name) ("missing label: " ++ name)

def gatherLabels : List Encode.Item → Nat → Labels → LowerM (Labels × Nat)
  | [], pc, labels => .ok (labels, pc)
  | .label name :: rest, pc, labels =>
    if labels.contains name then .error (.layout ("duplicate label: " ++ name))
    else gatherLabels rest pc (labels.insert name pc)
  | _ :: rest, pc, labels =>
    if pc+4 ≤ 2^32 then gatherLabels rest (pc+4) labels
    else .error (.layout "code exceeds 32-bit image extent")

def withPools (labels : Labels) (pools : List FragmentV1Machine.PoolOffset) : LowerM Labels := do
  let mut all := labels
  for pool in pools do
    if all.contains pool.name then throw (.layout ("duplicate pool label: " ++ pool.name))
    all := all.insert pool.name pool.offset
  return all

def relativeLabel (labels : Labels) (pc : Nat) (target : Encode.Label) : LowerM Addr := do
  let offset ← labelOffset labels target
  return BitVec.ofInt 64 (Int.ofNat offset - Int.ofNat pc)

def resolveItem (code all : Labels) (pc : Nat) : Encode.Item → LowerM (Option Arm64.Instr)
  | .label _ => .ok none
  | .instruction instruction => .ok (some instruction)
  | .branch link target => do return some (.branch link (← relativeLabel code pc target))
  | .branchCond cond target => do return some (.branchCond cond (← relativeLabel code pc target))
  | .compareBranch width nonzero reg target => do
    return some (.compareBranch width nonzero reg (← relativeLabel code pc target))
  | .adr reg target => do return some (.adr false reg (← relativeLabel all pc target))

def resolveItems (code all : Labels) : List Encode.Item → Nat → LowerM (List Arm64.Instr)
  | [], _ => .ok []
  | item :: rest, pc => do
    match ← resolveItem code all pc item with
    | none => resolveItems code all rest pc
    | some instruction => return instruction :: (← resolveItems code all rest (pc+4))

theorem gatherLabels_append (head tail : List Encode.Item) (pc : Nat) (labels : Labels) :
    gatherLabels (head ++ tail) pc labels = (do
      let (next, finish) ← gatherLabels head pc labels
      gatherLabels tail finish next) := by
  induction head generalizing pc labels with
  | nil => rfl
  | cons item head ih =>
    cases item <;> simp only [List.cons_append, gatherLabels]
    all_goals split <;> simp_all [bind, Except.bind]

def itemBytes : List Encode.Item → Nat
  | [] => 0
  | .label _ :: rest => itemBytes rest
  | _ :: rest => 4 + itemBytes rest

theorem resolveItems_append (code all : Labels) (head tail : List Encode.Item) (pc : Nat) :
    resolveItems code all (head ++ tail) pc = (do
      let a ← resolveItems code all head pc
      let b ← resolveItems code all tail (pc + itemBytes head)
      return a ++ b) := by
  induction head generalizing pc with
  | nil => cases h : resolveItems code all tail pc <;> simp [resolveItems, itemBytes, h, bind, Except.bind, pure, Except.pure]
  | cons item head ih =>
    cases item with
    | label name => simpa [resolveItems, resolveItem, itemBytes, bind, Except.bind, pure, Except.pure] using ih pc
    | instruction instruction =>
      cases hh : resolveItems code all head (pc+4) <;>
        cases ht : resolveItems code all tail (pc+4+itemBytes head) <;>
        simp_all [resolveItems, resolveItem, itemBytes, ih, hh, ht, Nat.add_assoc, Nat.add_comm 4, bind, Except.bind, pure, Except.pure]
    | branch link target | branchCond cond target | compareBranch width nz reg target =>
      cases hr : relativeLabel code pc target <;>
        cases hh : resolveItems code all head (pc+4) <;>
        cases ht : resolveItems code all tail (pc+4+itemBytes head) <;>
        simp_all [resolveItems, resolveItem, itemBytes, ih, hr, hh, ht, Nat.add_assoc, Nat.add_comm 4, bind, Except.bind, pure, Except.pure]
    | adr reg target =>
      cases hr : relativeLabel all pc target <;>
        cases hh : resolveItems code all head (pc+4) <;>
        cases ht : resolveItems code all tail (pc+4+itemBytes head) <;>
        simp_all [resolveItems, resolveItem, itemBytes, ih, hr, hh, ht, Nat.add_assoc, Nat.add_comm 4, bind, Except.bind, pure, Except.pure]

end Validator.Lower.FragmentV1Alloc
