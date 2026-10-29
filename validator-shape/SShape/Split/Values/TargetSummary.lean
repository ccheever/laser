import SShape.Split.Values.MacroStatic
import SShape.Split.Values.MacroTarget

-- @ref LLP 0002.003#34-producers — summarize actual target values and sequential control at the macro boundary.
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem target_summary (number : Nat) (bound : number < 4) (state : Arm64.State) :
    (Lower.execList (targetCode number) state).x (macroDst number) =
      if macroPredicate number (state.x (macroSrc number)) then 1 else 0 := by
  match number with
  | 0 =>
    change (Lower.execList (Certificate.emitted 3362) state).x 0 = if initialPredicate (state.x 12) then 1 else 0
    rw [MacroTarget.target0,MacroTarget.letters_value state 12 0 (by decide) (by decide) (by decide),←initial_fold]
  | 1 =>
    change (Lower.execList (Certificate.emitted 3390) state).x 0 = if wordPredicate (state.x 4) then 1 else 0
    rw [MacroTarget.target1,MacroTarget.word_value state 4 0 (by decide) (by decide) (by decide),←word_fold]
  | 2 =>
    change (Lower.execList (Certificate.emitted 1844) state).x 0 = if wordPredicate (state.x 12) then 1 else 0
    rw [MacroTarget.target2,MacroTarget.word_value state 12 0 (by decide) (by decide) (by decide),←word_fold]
  | 3 =>
    change (Lower.execList (Certificate.emitted 3934) state).x 7 = if wordPredicate (state.x 4) then 1 else 0
    rw [MacroTarget.target3,MacroTarget.word_value state 4 7 (by decide) (by decide) (by decide),←word_fold]
  | n+4 => omega

theorem sequential_list_pc (code : List Instr) (state : Arm64.State)
    (data : code.all STune.Checker.internal = true) :
    (Lower.execList code state).pc = state.pc+BitVec.ofNat 64 (4*code.length) := by
  induction code generalizing state with
  | nil => simp [Lower.execList]
  | cons instruction rest ih =>
    simp only [List.all_cons,Bool.and_eq_true] at data
    rw [Lower.execList_cons,ih (Arm64.exec instruction state) data.2,
      STune.Split.Values.sequential_pc instruction state data.1]
    simp only [List.length_cons,Nat.mul_add,BitVec.ofNat_add]
    bv_omega

end SShape.Split.Values
