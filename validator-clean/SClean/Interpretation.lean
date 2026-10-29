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

abbrev fixed (symbol : Variable) : Prop := symbol.kind ∈ [0,1,3,4]

def prior (index : Nat) (symbol : Variable) : Prop := fixed symbol ∨ symbol.index < index

def Agrees (index : Nat) (left right : Environment) : Prop := ∀ symbol, prior index symbol → left symbol = right symbol

def Stable (index : Nat) (term : Term) : Prop := ∀ left right, Agrees index left right → term.eval left = term.eval right

theorem input_stable (index : Nat) (symbol : Variable) (old : prior index symbol) : Stable index (.input symbol) :=
  fun left right equal => equal symbol old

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
  intro symbol old
  apply equal symbol
  rcases old with fixed | before
  · exact Or.inl fixed
  · exact Or.inr (Nat.lt_of_lt_of_le before ordered)

def extend (environment : Environment) (index : Nat) (new : Environment) : Environment :=
  fun symbol => if symbol.index = index ∧ ¬ fixed symbol then new symbol else environment symbol

theorem extend_agrees (environment : Environment) (index : Nat) (new : Environment) :
    Agrees index environment (extend environment index new) := by
  intro symbol old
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
  simp [Symbolic.atom,Term.eval,extend,fixed,dynamic]

def view (frame : Addr) (state : Arm64.State) (q : Nat) : Addr :=
  if q = 33 then state.sp else SPromote.WordView.view 3238 frame state q

def valid (q : Nat) : Bool := SPromote.WordView.valid 3238 q || decide (q = 33)

def Represents (tracked : Nat → Prop) (values : Nat → Term) (environment : Environment) (frame : Addr) (state : Arm64.State) : Prop :=
  ∀ q, tracked q → valid q = true → (values q).eval environment = view frame state q

theorem scalar_holds (tracked : Nat → Prop) (closed : ∀ q, q < 31 ∨ q = 32 ∨ q = 33 → tracked q) (values : Nat → Term) (environment : Environment) (frame : Addr) (state : Arm64.State)
    (holds : Represents tracked values environment frame state) : Expressions.Holds values environment state := by
  intro q allowed
  rcases allowed with physical | rfl | rfl
  · have represented := holds q (closed q (Or.inl physical)) (by simp [valid,SPromote.WordView.valid,physical])
    simpa only [view,Expressions.view,SPromote.WordView.view,physical,↓reduceDIte,
      show q ≠ 33 by omega,↓reduceIte] using represented
  · simpa [view,Expressions.view,SPromote.WordView.view] using holds 32 (closed 32 (by simp)) (by decide +kernel)
  · simpa [view,Expressions.view] using holds 33 (closed 33 (by simp)) (by decide +kernel)

def normalized (action : Scalar.Action) : Scalar.Action :=
  {action with value := action.value.normalize, flags := action.flags.map Term.normalize}

private theorem write_eval_congr (values : Nat → Term) (environment : Environment)
    (rd : Arm64.Reg) (stack : Bool) (left right : Term)
    (equal : left.eval environment = right.eval environment) (q : Nat) :
    (Scalar.write values rd left stack q).eval environment = (Scalar.write values rd right stack q).eval environment := by
  by_cases physical : rd.toNat < 31
  · by_cases hit : q = rd.toNat <;> simp_all [Scalar.write,Scalar.set]
  · have invalid : rd.toNat = 31 := by have := rd.isLt; omega
    cases stack with
    | false => simp [Scalar.write,invalid]
    | true => by_cases hit : q = 33 <;> simp_all [Scalar.write,Scalar.set,invalid]

theorem normalized_run (action : Scalar.Action) (values : Nat → Term) (environment : Environment) (q : Nat) :
    ((normalized action).run values q).eval environment = (action.run values q).eval environment := by
  unfold normalized Scalar.Action.run
  cases flags : action.flags with
  | none =>
    simp only [Option.map_none]
    exact write_eval_congr values environment action.destination action.stack _ _
      (Term.normalize_eval action.value environment) q
  | some term =>
    simp only [Option.map_some]
    unfold Scalar.set
    by_cases same : q = 32
    · simp only [same,↓reduceIte]
      exact Term.normalize_eval term environment
    · simp only [same,↓reduceIte]
      exact write_eval_congr values environment action.destination action.stack _ _
        (Term.normalize_eval action.value environment) q

private theorem write_other (values : Nat → Term) (rd : Arm64.Reg) (value : Term) (stack : Bool) (q : Nat)
    (register : q ≠ rd.toNat) (notStack : q ≠ 33) : Scalar.write values rd value stack q = values q := by
  unfold Scalar.write
  by_cases physical : rd.toNat < 31
  · rw [if_pos physical]
    exact if_neg register
  · rw [if_neg physical]
    cases stack with
    | false => rfl
    | true => exact if_neg notStack

theorem action_private (action : Scalar.Action) (values : Nat → Term) (q : Nat) (privateBound : 100000 ≤ q) :
    action.run values q = values q := by
  have register : q ≠ action.destination.toNat := by have := action.destination.isLt; omega
  have flags : q ≠ 32 := by omega
  have stack : q ≠ 33 := by omega
  unfold Scalar.Action.run
  cases current : action.flags with
  | none => exact write_other values action.destination action.value action.stack q register stack
  | some flag =>
    change (if q = 32 then flag else Scalar.write values action.destination action.value action.stack q) = values q
    rw [if_neg flags]
    exact write_other values action.destination action.value action.stack q register stack

theorem pure (tracked : Nat → Prop) (closed : ∀ q, q < 31 ∨ q = 32 ∨ q = 33 → tracked q) (instruction : Arm64.Instr) (values next : Nat → Term) (environment : Environment)
    (frame : Addr) (state : Arm64.State) (holds : Represents tracked values environment frame state)
    (compiled : Symbolic.executeScalar instruction values = some next) :
    Represents tracked next environment frame (Arm64.exec instruction state) := by
  unfold Symbolic.executeScalar at compiled
  cases actual : Scalar.compile instruction values with
  | none => simp only [actual] at compiled; contradiction
  | some action =>
    simp only [actual] at compiled
    cases compiled
    have ordinary := Scalar.compile_holds instruction values environment state action actual (scalar_holds tracked closed values environment frame state holds)
    have eligible : SPromote.PureSound.supported instruction = true := by
      cases instruction <;> simp only [Scalar.compile] at actual <;> first | contradiction | rfl
    intro q member allowed
    change ((normalized action).run values q).eval environment = _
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
      rw [action_private action values q privateBound,holds q member allowed]
      unfold view SPromote.WordView.view
      simp only [show ¬q < 31 by omega,show q ≠ 32 by omega,show q ≠ 33 by omega,↓reduceIte,↓reduceDIte]
      rw [SPromote.ScalarFrame.pure_memory instruction state eligible]

#print axioms old_eval
#print axioms pure
end SClean.Interpretation
