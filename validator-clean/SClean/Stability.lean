import SClean.CopyInterpretation
import SClean.Tables

/-!
[inferred] A block-local symbolic value can mention initial values or earlier
loads, never a later load. Extending the valuation at a new instruction leaves
all existing values unchanged.
-- @ref LLP 0002.003#34-producers — justify fresh symbolic load names without assuming producer value facts.
-/
namespace SClean.Stability
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation
open Expressions (Term Variable Operation)
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def Values (index : Nat) (values : Nat → Term) : Prop := ∀ q, Stable index (values q)

theorem zero (index : Nat) : Stable index Expressions.zero := literal_stable index 0

theorem read (index : Nat) (values : Nat → Term) (stable : Values index values) (register : Reg) (stack : Bool) :
    Stable index (Expressions.read values register stack) := by
  unfold Expressions.read
  split
  · exact stable _
  · cases stack with
    | false => exact zero index
    | true => exact stable 33

theorem operand (index : Nat) (values : Nat → Term) (stable : Values index values) (width : Arm64.Width) (operand : Operand) :
    Stable index (Expressions.operand values width operand) := by
  cases operand <;> unfold Expressions.operand
  all_goals apply apply_stable
  all_goals first | exact read index values stable _ _ | exact literal_stable _ _ | exact zero index

def Action (index : Nat) (action : Scalar.Action) : Prop :=
  Stable index action.value ∧ ∀ flag, action.flags = some flag → Stable index flag

theorem compile (index : Nat) (instruction : Instr) (values : Nat → Term) (stable : Values index values)
    (action : Scalar.Action) (checked : Scalar.compile instruction values = some action) : Action index action := by
  cases instruction <;> simp only [Scalar.compile] at checked
  case addSub width subtract flags rd rn rhs =>
    cases flags <;> cases checked
    all_goals constructor
    all_goals first
      | (apply apply_stable <;> first | exact read index values stable _ _ | exact operand index values stable _ _ | exact zero index)
      | (intro flag equal; cases equal
         apply apply_stable <;> first | exact read index values stable _ _ | exact operand index values stable _ _ | exact zero index)
      | (intro flag equal; contradiction)
  case logical width kind invert rd rn rhs =>
    cases kind <;> cases checked
    all_goals constructor
    all_goals first
      | (apply apply_stable <;> first | exact read index values stable _ _ | exact operand index values stable _ _ | exact zero index)
      | (intro flag equal; cases equal
         apply apply_stable <;> first | exact read index values stable _ _ | exact operand index values stable _ _ | exact zero index)
      | (intro flag equal; contradiction)
  all_goals first
    | contradiction
    | (cases checked
       constructor
       · apply apply_stable
         all_goals first | exact read index values stable _ _ | exact zero index | exact stable _
       · intro flag equal; contradiction)

theorem set (index : Nat) (values : Nat → Term) (stable : Values index values) (location : Nat) (value : Term)
    (new : Stable index value) : Values index (Scalar.set values location value) := by
  intro q
  unfold Scalar.set
  split
  · exact new
  · exact stable q

theorem write (index : Nat) (values : Nat → Term) (stable : Values index values)
    (rd : Reg) (term : Term) (stack : Bool) (new : Stable index term) : Values index (Scalar.write values rd term stack) := by
  unfold Scalar.write
  split
  · exact set index values stable _ term new
  · cases stack with
    | false => exact stable
    | true => exact set index values stable _ term new

theorem run (index : Nat) (values : Nat → Term) (stable : Values index values) (action : Scalar.Action)
    (new : Action index action) : Values index (action.run values) := by
  unfold Scalar.Action.run
  cases flags : action.flags with
  | none => exact write index values stable _ _ _ new.1
  | some flag => exact set index _ (write index values stable _ _ _ new.1) _ _ (new.2 flag flags)

theorem executeScalar (index : Nat) (instruction : Instr) (values next : Nat → Term) (stable : Values index values)
    (checked : Symbolic.executeScalar instruction values = some next) : Values index next := by
  unfold Symbolic.executeScalar at checked
  cases found : Scalar.compile instruction values with
  | none => simp only [found] at checked; contradiction
  | some action =>
    simp only [found] at checked
    cases checked
    have built := compile index instruction values stable action found
    apply run index values stable
    constructor
    · exact normalize_stable index action.value built.1
    · intro flag equal
      change action.flags.map Term.normalize = some flag at equal
      cases old : action.flags with
      | none => simp [old] at equal
      | some term =>
        simp only [old,Option.map_some,Option.some.injEq] at equal
        subst flag
        exact normalize_stable index term (built.2 term old)

theorem snapshot (index : Nat) (selected : List Nat) (values : Nat → Term) (stable : Values index values) :
    Values index (Tables.get (Tables.snapshot selected values)) := by
  intro q
  by_cases member : q ∈ selected
  · rw [Tables.get_snapshot selected values q member]
    exact stable q
  · have empty : (Tables.snapshot selected values).find? (fun pair => pair.1 == q) = none := by
      apply Array.find?_eq_none.mpr
      intro pair present
      have pairMember : pair ∈ selected.map (fun r => (r,values r)) := by simpa [Tables.snapshot] using present
      obtain ⟨r,inSelected,rfl⟩ := List.mem_map.mp pairMember
      intro same
      have equal : r = q := beq_iff_eq.mp same
      apply member
      simpa only [equal] using inSelected
    simp only [Tables.get,empty,Option.map_none,Option.getD_none]
    exact zero index

#print axioms compile
#print axioms executeScalar
end SClean.Stability
