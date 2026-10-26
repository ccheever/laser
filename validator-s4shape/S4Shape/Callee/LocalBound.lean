import S4Shape.Callee.ScopeReturn
import S4Shape.Callee.PrepBudget

-- @ref LLP 0002.003#118-s4-the-route — freshness excludes re-entry after the original pending return.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

variable {q : Program} {fn : Function} {P : EntryInput → Config → Prop}

theorem localPrefixBound_of_oldActivation
    (writes : EntryInput → Config → Addr → Prop) (mutable : List Name)
    (i : Invocation q fn fn P)
    (old : OldActivation lexerS3 i.frozen.frame i.frozen.state.nextCell) :
    LocalPrefixBound writes mutable i := by
  intro run count n c t final reached frame callers noCall next suffix_ stopped
  by_cases bounded : count < run.count
  · exact bounded
  apply False.elim
  have le : run.count ≤ count := by omega
  have tail := cancel_prefix run.segment.path reached le
  have boundary : LocalStop i run.exit := by
    refine ⟨run.effect.1,run.effect.2.1,?_⟩
    cases run.segment with
    | returned _ pending _ _ => exact ⟨_,_,pending⟩
  have counter : i.frozen.state.nextCell ≤ run.exit.state.nextCell :=
    by simpa only using steps_nextCell_mono run.segment.path
  generalize countEq : count-run.count = k at tail
  cases tail with
  | refl =>
    have absent := frameAbsent_steps old (Nat.le_trans counter (step_nextCell_mono next))
      (localStop_next_absent i boundary next) suffix_
    exact absent.1 stopped.1
  | cons first rest =>
    have absent := frameAbsent_steps old (Nat.le_trans counter (step_nextCell_mono first))
      (localStop_next_absent i boundary first) rest
    exact absent.1 frame

#print axioms localPrefixBound_of_oldActivation
end S4Shape.Callee
