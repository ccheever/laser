import STune.Split.Values.ControlRows
import STune.Split.Values.SiteFacts
import STune.Split.Values.StepEquations

/-!
[inferred] The conditional recipe changes no ordinary data. Its two checked
guards also expose that its selected word is a genuine control instruction.
-- @ref LLP 0002.003#34-producers — interpret conditional data effects independently of branch selection.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem conditional_row (run : STune.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (values result : Symbolic.Pair)
    (meaning : Meaning run.a.imageBase values source.machine target.machine)
    (instruction : Instr) (next : Option Instr)
    (checked : Replay.conditionalStep instruction next values = some result) :
    Meaning run.a.imageBase result (Word.exec instruction source).machine (optional next target).machine ∧
      DataAfter run (Word.exec instruction source) (optional next target) := by
  cases next with
  | none => contradiction
  | some candidate =>
    unfold Replay.conditionalStep at checked
    simp only [Bind.bind,Option.bind] at checked
    cases first : Symbolic.guard instruction values.source with
    | none => simp only [first,Bind.bind,Option.bind] at checked; contradiction
    | some left =>
      cases second : Symbolic.guard candidate values.target with
      | none => simp only [first,second,Bind.bind,Option.bind] at checked; contradiction
      | some right =>
        simp only [first,second,Bind.bind,Option.bind] at checked
        split at checked
        · cases Option.some.inj checked
          exact control_row run index source target pair values meaning instruction (some candidate)
            (guard_control instruction values.source left first)
            (by intro next member; have same : next = candidate := by simpa only [Option.toList_some,List.mem_singleton] using member
                subst next
                exact guard_control candidate values.target right second)
        · contradiction

#print axioms conditional_row
end STune.Split.Values
