import STune.Split.Values.Replay
import SClean.Stability

/-!
[inferred] Fresh load names change the valuation only at their own site.
Block prefixes visit strictly increasing sites, so earlier meanings survive.
-- @ref LLP 0002.003#34-producers — justify extension of actual load valuations.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions
open SClean.Interpretation
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Certificate.source Certificate.selected Certificate.proposal

abbrev StableValues := SClean.Stability.Values

theorem stable_norm (index : Nat) (operation : Operation) (a b c d : Term)
    (sa : Stable index a) (sb : Stable index b) (sc : Stable index c) (sd : Stable index d) :
    Stable index (Symbolic.norm operation a b c d) :=
  normalize_stable index _ (apply_stable index operation a b c d sa sb sc sd)

theorem stable_update (index : Nat) (values : Nat → Term) (q : Nat) (term : Term)
    (old : StableValues index values) (new : Stable index term) :
    StableValues index (fun r => if r = q then term else values r) := by
  intro r
  dsimp only
  split
  · exact new
  · exact old r

theorem stable_initial (block : Certificate.Block) (index : Nat) :
    StableValues index (initial block).source ∧ StableValues index (initial block).target := by
  have atom (kind q : Nat) (fixed : kind ∈ [0,1,3,4]) :
      Stable index (.input ⟨kind,0,q⟩) := input_stable _ _ (Or.inl fixed)
  have targetFlags : Stable index
      (if block.flagsEqual || decide (33 = 32 ∨ 30 = 32 ∨ 32 ∈ common block.start)
       then Term.input ⟨0,0,32⟩ else Term.input ⟨1,0,32⟩) := by
    split <;> exact atom _ _ (by decide)
  have flags : Stable index
      (if block.flagsEqual || decide (32 = 33 ∨ 32 = 30 ∨ 32 ∈ common block.start)
       then Term.input ⟨0,0,32⟩ else Term.input ⟨1,0,32⟩) := by
    split <;> exact atom _ _ (by decide)
  have value (q : Nat) : Stable index
      (match block.claims.find? (fun claim => claim.1 == q) with
       | none => Term.input ⟨0,0,q⟩
       | some claim => Symbolic.norm (.select .x64 .csinc (BitVec.ofNat 4 claim.2)) zero zero zero
         (if block.flagsEqual || decide (32 = 33 ∨ 32 = 30 ∨ 32 ∈ common block.start)
          then Term.input ⟨0,0,32⟩ else Term.input ⟨1,0,32⟩)) := by
    split
    · exact atom _ _ (by decide)
    · apply stable_norm <;> first | exact literal_stable _ _ | exact flags
  constructor
  · intro q
    change Stable index (if q = 32 ∧ block.flagsEqual then _ else _)
    split
    · exact flags
    · exact value q
  · intro q
    change Stable index (if q = 32 then _ else if q = 33 ∨ q = 30 ∨ q ∈ common block.start then _ else _)
    split
    · exact flags
    · split
      · exact value q
      · exact atom _ _ (by decide)

theorem stable_scalar (index : Nat) (instruction : Instr) (values next : Nat → Term)
    (old : StableValues index values) (checked : Symbolic.scalar instruction values = some next) :
    StableValues index next := by
  rw [scalar_adapter] at checked
  exact SClean.Stability.executeScalar index instruction values next old checked

def termPrior (index : Nat) : Term → Bool
  | .input symbol => decide (symbol.kind ∈ [0,1,3,4] ∨ symbol.index < index)
  | .literal _ => true
  | .apply _ a b c d => termPrior index a && termPrior index b && termPrior index c && termPrior index d

theorem termPrior_sound (index : Nat) (term : Term) (checked : termPrior index term = true) :
    Stable index term := by
  induction term with
  | input symbol =>
    change decide (symbol.kind ∈ [0,1,3,4] ∨ symbol.index < index) = true at checked
    have priorChecked : symbol.kind ∈ [0,1,3,4] ∨ symbol.index < index := of_decide_eq_true checked
    exact input_stable index symbol priorChecked
  | literal value => exact literal_stable index value
  | apply operation a b c d ia ib ic id =>
    simp only [termPrior,Bool.and_eq_true] at checked
    intro left right equal
    simp only [Term.eval,(ia checked.1.1.1) left right equal,(ib checked.1.1.2) left right equal,
      (ic checked.1.2) left right equal,(id checked.2) left right equal]

def freshValues (index : Nat) (values : Nat → Term) : Bool :=
  (List.range 34).all (fun q => termPrior index (values q))

theorem freshValues_sound (index : Nat) (values : Nat → Term) (checked : freshValues index values = true)
    (q : Nat) (small : q < 34) : Stable index (values q) :=
  termPrior_sound index (values q) (List.all_eq_true.mp checked q (List.mem_range.mpr small))

#print axioms freshValues_sound
end STune.Split.Values
