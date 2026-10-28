import SClean.Symbolic
import SPromote.ScalarMachine
import SPromote.ScalarFrame

/-!
[inferred] Interpret symbolic registers, flags, SP and private words in actual
machine state. Fresh load names extend a valuation without changing old terms.
-- @ref LLP 0002.003#34-producers — connect checked value expressions to real register and memory effects.
-/
namespace SClean.Interpretation
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

abbrev Environment := Variable → Addr

def static (variable : Variable) : Prop := variable.kind ∈ [0,1,3,4]

def prior (index : Nat) (variable : Variable) : Prop := static variable ∨ variable.index < index

def Agrees (index : Nat) (left right : Environment) : Prop := ∀ variable, prior index variable → left variable = right variable

def Stable (index : Nat) (term : Term) : Prop := ∀ left right, Agrees index left right → term.eval left = term.eval right

theorem input_stable (index : Nat) (variable : Variable) (old : prior index variable) : Stable index (.input variable) :=
  fun left right equal => equal variable old

theorem literal_stable (index : Nat) (value : Addr) : Stable index (.literal value) := fun _ _ _ => rfl

theorem apply_stable (index : Nat) (operation : Operation) (a b c d : Term)
    (sa : Stable index a) (sb : Stable index b) (sc : Stable index c) (sd : Stable index d) :
    Stable index (Expressions.apply operation a b c d) := by
  intro left right equal
  simp only [Expressions.apply_eval,sa left right equal,sb left right equal,sc left right equal,sd left right equal]

theorem normalize_stable (index : Nat) (term : Term) (stable : Stable index term) : Stable index term.normalize := by
  intro left right equal
  simpa only [Term.normalize_eval] using stable left right equal

theorem stable_mono (early later : Nat) (ordered : early ≤ later) (term : Term) (stable : Stable early term) : Stable later term := by
  intro left right equal
  apply stable left right
  intro variable old
  apply equal variable
  rcases old with fixed | before
  · exact Or.inl fixed
  · exact Or.inr (Nat.lt_of_lt_of_le before ordered)

def extend (environment : Environment) (index : Nat) (new : Environment) : Environment :=
  fun variable => if variable.index = index ∧ ¬ static variable then new variable else environment variable

theorem extend_agrees (environment : Environment) (index : Nat) (new : Environment) :
    Agrees index environment (extend environment index new) := by
  intro variable old
  unfold extend
  rw [if_neg]
  rintro ⟨same,notStatic⟩
  rcases old with fixed | earlier
  · exact notStatic fixed
  · rw [same] at earlier; omega

theorem old_eval (environment : Environment) (index : Nat) (new : Environment) (term : Term)
    (stable : Stable index term) : term.eval (extend environment index new) = term.eval environment :=
  (stable environment (extend environment index new) (extend_agrees environment index new)).symm

theorem new_eval (environment : Environment) (index : Nat) (new : Environment) (kind location : Nat)
    (dynamic : kind ∉ [0,1,3,4]) :
    (Symbolic.atom kind index location).eval (extend environment index new) = new ⟨kind,index,location⟩ := by
  simp [Symbolic.atom,Term.eval,extend,static,dynamic]

def view (frame : Addr) (state : Arm64.State) (q : Nat) : Addr :=
  if q = 33 then state.sp else SPromote.WordView.view 3238 frame state q

def valid (q : Nat) : Bool := SPromote.WordView.valid 3238 q || decide (q = 33)

def Represents (values : Nat → Term) (environment : Environment) (frame : Addr) (state : Arm64.State) : Prop :=
  ∀ q, valid q = true → (values q).eval environment = view frame state q

theorem scalar_holds (values : Nat → Term) (environment : Environment) (frame : Addr) (state : Arm64.State)
    (holds : Represents values environment frame state) : Expressions.Holds values environment state := by
  intro q allowed
  rcases allowed with physical | rfl | rfl
  · have represented := holds q (by simp [valid,SPromote.WordView.valid,physical])
    simpa only [view,Expressions.view,SPromote.WordView.view,physical,↓reduceDIte,
      show q ≠ 33 by omega,↓reduceIte] using represented
  · simpa [view,Expressions.view,SPromote.WordView.view] using holds 32 (by decide +kernel)
  · simpa [view,Expressions.view] using holds 33 (by decide +kernel)

def normalized (action : Scalar.Action) : Scalar.Action :=
  {action with value := action.value.normalize, flags := action.flags.map Term.normalize}

theorem normalized_run (action : Scalar.Action) (values : Nat → Term) (environment : Environment) (q : Nat) :
    ((normalized action).run values q).eval environment = (action.run values q).eval environment := by
  unfold normalized Scalar.Action.run
  cases flags : action.flags with
  | none =>
    simp only [flags,Option.map_none]
    unfold Scalar.write Scalar.set
    split <;> first | (split <;> simp [Term.normalize_eval]) | simp [Term.normalize_eval]
  | some term =>
    simp only [flags,Option.map_some]
    unfold Scalar.set
    split
    · exact Term.normalize_eval term environment
    · unfold Scalar.write Scalar.set
      split <;> first | (split <;> simp [Term.normalize_eval]) | simp [Term.normalize_eval]

theorem action_private (action : Scalar.Action) (values : Nat → Term) (q : Nat) (privateBound : 100000 ≤ q) :
    action.run values q = values q := by
  have register : q ≠ action.destination.toNat := by have := action.destination.isLt; omega
  have flags : q ≠ 32 := by omega
  have stack : q ≠ 33 := by omega
  unfold Scalar.Action.run
  cases current : action.flags <;> simp only [current]
  all_goals
    unfold Scalar.write Scalar.set
    split <;> first | (split <;> simp [register,flags,stack]) | simp [register,flags,stack]

theorem pure (instruction : Arm64.Instr) (values next : Nat → Term) (environment : Environment)
    (frame : Addr) (state : Arm64.State) (holds : Represents values environment frame state)
    (compiled : Symbolic.executeScalar instruction values = some next) :
    Represents next environment frame (Arm64.exec instruction state) := by
  unfold Symbolic.executeScalar at compiled
  cases actual : Scalar.compile instruction values with
  | none => simp only [actual] at compiled; contradiction
  | some action =>
    simp only [actual] at compiled
    cases compiled
    have ordinary := Scalar.compile_holds instruction values environment state action actual (scalar_holds values environment frame state holds)
    have eligible : SPromote.PureSound.supported instruction = true := by
      cases instruction <;> simp only [Scalar.compile] at actual <;> first | contradiction | rfl
    intro q allowed
    rw [normalized_run]
    by_cases scalar : q < 31 ∨ q = 32 ∨ q = 33
    · have result := ordinary q scalar
      rcases scalar with physical | rfl | rfl
      · simpa only [view,Expressions.view,SPromote.WordView.view,physical,↓reduceDIte,
          show q ≠ 33 by omega,↓reduceIte] using result
      · simpa [view,Expressions.view,SPromote.WordView.view] using result
      · simpa [view,Expressions.view] using result
    · have privateBound : 100000 ≤ q := by
        simp only [valid,SPromote.WordView.valid,Bool.or_eq_true,decide_eq_true_eq,beq_iff_eq,Bool.and_eq_true] at allowed
        simp only [not_or] at scalar
        rcases allowed with ((physical | flag) | slot) | stack
        · exact False.elim (scalar.1 physical)
        · exact False.elim (scalar.2.1 flag)
        · exact slot.1.1
        · exact False.elim (scalar.2.2 stack)
      rw [action_private action values q privateBound,holds q allowed]
      unfold view SPromote.WordView.view
      simp only [show ¬q < 31 by omega,show q ≠ 32 by omega,show q ≠ 33 by omega,↓reduceIte,↓reduceDIte]
      rw [SPromote.ScalarFrame.pure_memory instruction state eligible]

#print axioms old_eval
#print axioms pure
end SClean.Interpretation
