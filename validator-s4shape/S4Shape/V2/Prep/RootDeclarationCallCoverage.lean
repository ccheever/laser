import S4Shape.V2.Prep.RootStructuralCoverage

-- @ref LLP 0002.003#118-s4-the-route — cover the unchanged declaration call at its original source coordinates, using S3's exact checked execution.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit RootSplit.Structural RootSplit.Snapshot
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 32768
set_option linter.unusedSimpArgs false

theorem root_declaration_call_covered (pre : RootPre a entry) (c : Config)
    (source : RootSourceAt entry {c with todo := .stmt declarationCall :: c.todo})
    (begin finish : Nat) (live : LiveFrame LaserFragment.fn_935 c) (buffers : RootBuffers a c)
    (ordered : begin ≤ finish) (finishBound : finish ≤ a.n)
    (arguments : Inputs c [("$callArgument121",u64 begin),("$callArgument122",u64 finish)]) :
    ∃ t b, Hoare.Checked lexerS3 a declarationCall c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (fun _ => False) ∧ Keeps keep c t ∧ Inputs t [("$callResult123",.bool b)] ∧
      RootCoveredPath a entry {c with todo := .stmt declarationCall :: c.todo} t := by
  let isolated := {c with todo := []}
  obtain ⟨last,b,checked,effect,keeps,reads⟩ := declaration_call_checked a (helper_summaries a) isolated begin finish
    (Split.live_todo live _) buffers ordered finishBound arguments
  have callers : c.callers = [] := root_callers_empty live
  have initialEq : outerSuffix c.todo isolated = c := by
    cases c
    simp_all [isolated,outerSuffix,outerCallers]
  have actualChecked := root_checked_outerSuffix (suffix := c.todo) checked
  rw [initialEq] at actualChecked
  have actualEffect := root_effect_outerSuffix (suffix := c.todo) effect
  rw [initialEq] at actualEffect
  let call := outerSuffix entry.todo {c with todo := .stmt declarationCall :: c.todo}
  obtain ⟨globalCount,reached⟩ := source.extended pre (Steps.refl _)
  have pending : call.todo = .stmt declarationCall :: (c.todo ++ entry.todo) := by
    simp only [call,outerSuffix,callers,List.isEmpty_nil,ite_true,List.cons_append]
  have facts : SizeSiteFacts .declaration LaserFragment.fn_935 [] a entry call := by
    apply sizeSiteFacts_of_arguments .declaration (root_source_policy pre reached source.choose_spec.2)
    exact ⟨"$callArgument121","$callArgument122","$callResult123",⟨"lexer.lsr",229,38,[]⟩,_,begin,finish,pending,
      arguments ("$callArgument121",u64 begin) (by simp),
      arguments ("$callArgument122",u64 finish) (by simp),ordered,finishBound⟩
  have covered := root_atomic_call_covered pre source callers checked
    (effect.weaken (fun _ h => False.elim h)) (root_admissions_of_declaration facts pending)
  exact ⟨outerSuffix c.todo last,b,actualChecked,actualEffect,keeps,reads,covered⟩

#print axioms root_declaration_call_covered
end S4Shape.Callee
