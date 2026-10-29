import STune.ScalarSound
import SClean.PureDemand

/-!
[inferred] Saved links have a separate origin interpretation. Data scalar
replay therefore excludes LR, while retaining dead scalar values and SP.
-- @ref LLP 0002.003#34-producers — reuse live scalar semantics without equating code pointers.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def dataLocation (q : Nat) : Prop := (q < 31 ∨ q = 32 ∨ q = 33) ∧ q ≠ 30

instance (q : Nat) : Decidable (dataLocation q) := by
  unfold dataLocation
  infer_instance

def DataHolds (values : Nat → Term) (environment : Variable → Addr) (state : Arm64.State) : Prop :=
  ∀ q, dataLocation q → (values q).eval environment = view state q

theorem scalar_bridge (instruction : Instr) (values : Nat → Term) :
    Symbolic.scalar instruction values = SClean.Symbolic.executeScalar instruction values := by
  unfold Symbolic.scalar SClean.Symbolic.executeScalar
  cases SClean.Scalar.compile instruction values <;> rfl

theorem view_bridge (frame : Addr) (state : Arm64.State) (q : Nat)
    (valid : q < 31 ∨ q = 32 ∨ q = 33) :
    SClean.Interpretation.view frame state q = view state q := by
  rcases valid with physical | rfl | rfl
  · simp [SClean.Interpretation.view,SPromote.WordView.view,view,physical,show q ≠ 33 by omega]
  · rfl
  · rfl

theorem scalar_data (instruction : Instr) (values next : Nat → Term)
    (environment : Variable → Addr) (state : Arm64.State)
    (holds : DataHolds values environment state) (summary : SPromote.Static.Effects)
    (effect : SPromote.Static.effects instruction = some summary)
    (inputs : ∀ q ∈ summary.uses, dataLocation q)
    (checked : Symbolic.scalar instruction values = some next) :
    DataHolds next environment (Arm64.exec instruction state) := by
  have actual := SClean.PureDemand.pure dataLocation dataLocation instruction summary values next environment 0 state
    (by
      intro q known valid
      rw [view_bridge 0 state q known.1]
      exact holds q known) effect inputs (by simp [dataLocation])
    (fun _ _ _ known _ => known) (by rw [←scalar_bridge]; exact checked)
  intro q known
  have valid : SClean.Interpretation.valid q = true := by
    rcases known.1 with physical | rfl | rfl
    · simp [SClean.Interpretation.valid,SPromote.WordView.valid,physical]
    · decide
    · decide
  rw [←view_bridge 0 _ q known.1]
  exact actual q known valid

#print axioms scalar_data
end STune.Split.Control
