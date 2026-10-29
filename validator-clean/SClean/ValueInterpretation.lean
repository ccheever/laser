import SClean.Stability
import SClean.MemoryEquality

/-!
[inferred] Interpret both sides of a joint block with one valuation. Initial
live names share their actual value; dead names retain independent values.
A checked endpoint equality is then actual demanded-value equality.
-- @ref LLP 0002.003#34-producers — do not identify symbolic names with arbitrary machine values without an interpretation.
-/
namespace SClean.ValueInterpretation
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation
open Expressions (Term Variable)
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def initialEnvironment (frame sourcePool targetPool : Addr) (source target : Arm64.State) : Environment :=
  fun symbol => match symbol.kind with
    | 0 => Interpretation.view frame source symbol.location
    | 1 => Interpretation.view frame target symbol.location
    | 3 => sourcePool
    | 4 => targetPool
    | _ => 0

theorem initial (frame sourcePool targetPool : Addr) (source target : Arm64.State) (live : List Nat)
    (equal : ∀ q ∈ live, valid q = true → Interpretation.view frame source q = Interpretation.view frame target q)
    (stack : source.sp = target.sp) :
    Represents (fun _ => True) (Symbolic.initial live).source (initialEnvironment frame sourcePool targetPool source target) frame source ∧
      Represents (fun _ => True) (Symbolic.initial live).target (initialEnvironment frame sourcePool targetPool source target) frame target := by
  constructor
  · intro q _ _; rfl
  · intro q _ allowed
    change Term.eval (initialEnvironment frame sourcePool targetPool source target)
      (if q ∈ live ∨ q = 33 then Symbolic.atom 0 0 q else Symbolic.atom 1 0 q) = Interpretation.view frame target q
    by_cases shared : q ∈ live ∨ q = 33
    · rw [if_pos shared]
      rcases shared with member | rfl
      · exact equal q member allowed
      · exact stack
    · rw [if_neg shared]
      rfl

theorem initial_stable (index : Nat) (live : List Nat) :
    Stability.Values index (Symbolic.initial live).source ∧ Stability.Values index (Symbolic.initial live).target := by
  constructor
  · intro q
    exact input_stable index ⟨0,0,q⟩ (Or.inl (by simp [fixed]))
  · intro q
    change Stable index (if q ∈ live ∨ q = 33 then Symbolic.atom 0 0 q else Symbolic.atom 1 0 q)
    split
    · exact input_stable index ⟨0,0,q⟩ (Or.inl (by simp [fixed]))
    · exact input_stable index ⟨1,0,q⟩ (Or.inl (by simp [fixed]))

theorem snapshot (keys : List Nat) (values : Nat → Term) (environment : Environment) (frame : Addr) (state : Arm64.State)
    (holds : Represents (fun q => q ∈ keys) values environment frame state) :
    Represents (fun q => q ∈ keys) (Tables.get (Tables.snapshot keys values)) environment frame state := by
  intro q member allowed
  rw [Tables.get_snapshot keys values q member]
  exact holds q member allowed

theorem output (block : BlockData.Block) (values : Symbolic.Pair) (environment : Environment)
    (frame : Addr) (source target : Arm64.State)
    (left : Represents (fun q => q ∈ block.out) values.source environment frame source)
    (right : Represents (fun q => q ∈ block.out) values.target environment frame target)
    (checked : Symbolic.outputCheck block values = true) :
    ∀ q ∈ block.out, q ≠ 30 → valid q = true → Interpretation.view frame source q = Interpretation.view frame target q := by
  intro q member nonlink allowed
  have equal := List.all_eq_true.mp checked q member
  simp only [Symbolic.outputCheck] at checked
  change (if q = 30 then true else Symbolic.same (values.source q) (values.target q)) = true at equal
  rw [if_neg nonlink] at equal
  have terms : values.source q = values.target q := of_decide_eq_true equal
  rw [←left q member allowed,←right q member allowed,terms]

theorem register (frame : Addr) (source target : Arm64.State) (r : Fin 31)
    (same : Interpretation.view frame source r.val = Interpretation.view frame target r.val) : source.x r = target.x r := by
  simpa [Interpretation.view,SPromote.WordView.view,r.isLt,show r.val ≠ 33 by have := r.isLt; omega] using same

theorem flags (frame : Addr) (source target : Arm64.State)
    (same : Interpretation.view frame source 32 = Interpretation.view frame target 32) : source.flags = target.flags :=
  SPromote.WordView.flagsWord_injective _ _ same

#print axioms initial
#print axioms output
end SClean.ValueInterpretation
