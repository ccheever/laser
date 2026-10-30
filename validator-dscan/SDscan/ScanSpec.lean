import Validator.Showcase.ClassifierProof
import SDscan.Contract

/-! [inferred] Read-only scan specifications for the row lanes. These are
definitions, not asserted substitutions or extra entry assumptions.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — least-boundary semantics and exact continuations remain row obligations.
-/
namespace SDscan.ScanSpec
open Validator Showcase

def byteAt (memory : Mem) (source : Addr) (index : Nat) : Byte :=
  memory (source+BitVec.ofNat 64 index)

def identKeep (memory : Mem) (source : Addr) (index : Nat) : Bool :=
  Spec.continues (byteAt memory source index) (byteAt memory source (index+1))

def lineKeep (memory : Mem) (source : Addr) (index : Nat) : Bool :=
  byteAt memory source index != 10

def quoteKeep (memory : Mem) (source : Addr) (index : Nat) : Bool :=
  let byte := byteAt memory source index
  byte != 34 && byte != 92 && byte != 10

def LeastBoundary (keep : Nat → Bool) (start limit result : Nat) : Prop :=
  start ≤ result ∧ result ≤ limit ∧
  (∀ index, start ≤ index → index < result → keep index = true) ∧
  (result < limit → keep result = false)

/-- [inferred] Direct specification of the first boundary, clamped at the logical limit. -/
def boundary (keep : Nat → Bool) (start limit : Nat) : Nat :=
  start + ((List.range (limit-start)).takeWhile (fun i => keep (start+i))).length

/-- [observed] Exact physical coordinates, not a promise of liveness at these points. -/
structure Site where
  entryWord : Nat
  cursor : Fin 31
  limit : Fin 31
  sourceHome : Nat
  resumes : List Nat
  deriving Repr, DecidableEq

def helper : Site := ⟨1832,11,10,0x20e8,[1889]⟩
def inlineIdent : Site := ⟨3360,5,7,0x47c8,[3446]⟩
def quote : Site := ⟨3669,11,9,0x47c8,[3677,3719]⟩
def line : Site := ⟨76,13,9,0x4ca0,[84]⟩

end SDscan.ScanSpec
