import STune.Split.Control.Predicates
import STune.Split.Control.Scalars

/-!
[inferred] Complete only LR with a private interpretation when invoking the
whole-register guard theorem. Real data branch operands remain unchanged.
-- @ref LLP 0002.003#34-producers — interpret guards without identifying relocated LR values.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def dataState (values : Nat → Term) (environment : Variable → Addr) (state : Arm64.State) : Arm64.State :=
  {state with x := fun r => if r.val = 30 then (values 30).eval environment else state.x r}

theorem data_state_holds (values : Nat → Term) (environment : Variable → Addr) (state : Arm64.State)
    (holds : DataHolds values environment state) : Holds values environment (dataState values environment state) := by
  intro q valid
  by_cases link : q = 30
  · subst q
    rfl
  · have known := holds q ⟨valid,link⟩
    rcases valid with physical | rfl | rfl
    · simpa only [dataState,view,physical,↓reduceDIte,link,↓reduceIte] using known
    · exact known
    · exact known

def predicateData : Instr → Prop
  | .compareBranch _ _ register _ | .testBranch _ register _ _ => register.toNat ≠ 30
  | _ => True

theorem data_state_predicate (instruction : Instr) (values : Nat → Term)
    (environment : Variable → Addr) (state : Arm64.State) (ordinary : predicateData instruction) :
    predicate instruction (dataState values environment state) = predicate instruction state := by
  cases instruction <;> first | rfl | skip
  all_goals
    simp only [predicate,Arm64.State.read,Arm64.State.readX,dataState]
    split <;> simp_all [predicateData]

theorem guard_sound_data (instruction : Instr) (values : Nat → Term) (environment : Variable → Addr)
    (state : Arm64.State) (holds : DataHolds values environment state) (ordinary : predicateData instruction)
    (booleans : ∀ register, (Symbolic.boolean (read values register)).isSome = true → BooleanTerm (read values register))
    (guard : Symbolic.Guard) (found : Symbolic.guard instruction values = some guard) :
    predicate instruction state = some (guardValue environment guard) := by
  rw [←data_state_predicate instruction values environment state ordinary]
  exact guard_sound instruction values environment _ (data_state_holds values environment state holds) booleans guard found

#print axioms guard_sound_data
end STune.Split.Control
