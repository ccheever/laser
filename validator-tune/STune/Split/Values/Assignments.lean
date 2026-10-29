import STune.Split.Values.State
import SClean.RegisterControl

/-!
[inferred] Ordinary meanings survive memory and control effects independently
of LR payloads. The LR update is interpreted by the separate origin relation.
-- @ref LLP 0002.003#34-producers — preserve scalar meanings across actual loads, stores and calls.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem view_pc (state : Arm64.State) (pc : Addr) (q : Nat) :
    SClean.Expressions.view {state with pc := pc} q = SClean.Expressions.view state q := by
  unfold SClean.Expressions.view
  split <;> first | rfl | (split <;> first | rfl | (split <;> rfl))

theorem assign_holds (values : Nat → Term) (environment : Environment) (state : Arm64.State)
    (holds : Holds values environment state) (register : Reg) (term : Term) (word pc : Addr)
    (value : term.eval environment = word) :
    Holds (Replay.update values register.toNat term) environment {state.writeX register word with pc := pc} := by
  intro q ordinary valid
  rw [interpretation_view _ q ordinary,view_pc,write_view state register word q (ordinary_valid q ordinary valid)]
  unfold Replay.update
  split
  · exact value
  · exact (holds q ordinary valid).trans (interpretation_view state q ordinary)

theorem untracked_assignment (values : Nat → Term) (environment : Environment) (state : Arm64.State)
    (holds : Holds values environment state) (term : Term) (word pc : Addr) :
    Holds (Replay.update values 30 term) environment {state.writeX 30 word with pc := pc} := by
  intro q ordinary valid
  have other : q ≠ (30 : Reg).toNat := ordinary.2
  rw [interpretation_view _ q ordinary,view_pc,write_view state 30 word q (ordinary_valid q ordinary valid),if_neg other]
  simpa only [Replay.update,if_neg ordinary.2] using
    (holds q ordinary valid).trans (interpretation_view state q ordinary)

theorem store_holds (values : Nat → Term) (environment : Environment) (state : Arm64.State)
    (holds : Holds values environment state) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (scalar : size ≠ .q) (form : plain mode) :
    Holds values environment (Arm64.exec (.memory false size rt rn mode) state) := by
  intro q ordinary valid
  rw [store_state state size rt rn mode scalar form]
  exact (holds q ordinary valid).trans
    (SClean.StoreInterpretation.small_view 0 state _ _ q (by have := ordinary.1; omega)).symm

theorem control_holds (values : Nat → Term) (environment : Environment) (state : Arm64.State)
    (holds : Holds values environment state) (instruction : Instr)
    (control : SClean.RegisterControl.supported instruction = true) :
    Holds values environment (Arm64.exec instruction state) :=
  SClean.RegisterControl.represents Ordinary values environment 0 state instruction control holds

theorem link_load_holds (values : Nat → Term) (environment : Environment) (state : Arm64.State)
    (holds : Holds values environment state) (size : Arm64.Size) (rn : Reg) (mode : Address)
    (scalar : size ≠ .q) (form : plain mode) (term : Term) :
    Holds (Replay.update values 30 term) environment (Arm64.exec (.memory true size 30 rn mode) state) := by
  rw [load_state state size 30 rn mode scalar form]
  exact untracked_assignment values environment state holds term _ _

theorem call_holds (values : Nat → Term) (environment : Environment) (state : Arm64.State)
    (holds : Holds values environment state) (offset : Addr) (term : Term) :
    Holds (Replay.update values 30 term) environment (Arm64.exec (.branch true offset) state) :=
  untracked_assignment values environment state holds term _ _

theorem adr_holds (values : Nat → Term) (environment : Environment) (state : Arm64.State)
    (holds : Holds values environment state) (register : Reg) (offset : Addr) (term : Term)
    (value : term.eval environment = state.pc+offset) :
    Holds (Replay.update values register.toNat term) environment (Arm64.exec (.adr false register offset) state) :=
  assign_holds values environment state holds register term _ _ value

def Based (environment : Environment) (base : Addr) : Prop := environment ⟨3,0,0⟩ = base

theorem based_extend (environment : Environment) (base : Addr) (index : Nat) (new : Environment)
    (based : Based environment base) : Based (SClean.Interpretation.extend environment index new) base := by
  change (Term.input ⟨3,0,0⟩).eval (SClean.Interpretation.extend environment index new) = base
  rw [SClean.Interpretation.old_eval environment index new _
    (SClean.Interpretation.input_stable index ⟨3,0,0⟩ (Or.inl (by decide)))]
  exact based

#print axioms assign_holds
#print axioms store_holds
end STune.Split.Values
