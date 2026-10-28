import SClean.StoreDemand
import SClean.TargetDemand

/-!
[inferred] A finite snapshot preserves every demanded interpretation when the
checked demand lies within its materialized keys. Extra dead table entries
need no semantic meaning.
-- @ref LLP 0002.003#34-producers — connect finite certificate reduction to the live-value relation.
-/
namespace SClean.TableInterpretation
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation
open Expressions (Term)
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem represents (keys : List Nat) (tracked : Nat → Prop) (values : Nat → Term)
    (environment : Environment) (frame : Addr) (state : Arm64.State)
    (holds : Represents tracked values environment frame state) (contained : ∀ q, tracked q → q ∈ keys) :
    Represents tracked (Tables.get (Tables.snapshot keys values)) environment frame state := by
  intro q member valid
  rw [Tables.get_snapshot keys values q (contained q member)]
  exact holds q member valid

theorem missing (keys : List Nat) (values : Nat → Term) (q : Nat) (absent : q ∉ keys) :
    Tables.get (Tables.snapshot keys values) q = Expressions.zero := by
  induction keys with
  | nil => rfl
  | cons head tail ih =>
    have different : head ≠ q := by intro same; subst head; exact absent (by simp)
    have rest : q ∉ tail := fun member => absent (List.mem_cons_of_mem head member)
    simpa [Tables.get,Tables.snapshot,different,Ne.symm different] using ih rest

theorem stable (keys : List Nat) (index : Nat) (values : Nat → Term) (holds : Stability.Values index values) :
    Stability.Values index (Tables.get (Tables.snapshot keys values)) := by
  intro q
  by_cases member : q ∈ keys
  · rw [Tables.get_snapshot keys values q member]
    exact holds q
  · rw [missing keys values q member]
    exact literal_stable index 0

#print axioms represents
#print axioms stable
end SClean.TableInterpretation
