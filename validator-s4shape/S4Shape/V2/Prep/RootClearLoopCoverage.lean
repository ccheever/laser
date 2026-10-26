import S4Shape.V2.Prep.RootReinsertCoverage
import S4Shape.V2.Prep.RootCallFreeEpoch

-- @ref LLP 0002.003#118-s4-the-route — reuse S3's entire call-free attribute-clearing range under the actual continuation.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules RootSplit RootSplit.IndentScan
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 65536

theorem root_clear_loop_covered (a : EntryInput) (c : Config) (l : Line) (s : LexState)
    (count savedDepth indent : Nat) (rest : List Task)
    (ctx : LineContext a c l s count savedDepth) (stack : IndentStack a c a.scratch count l.pos)
    (held : Inputs c (indentHeld indent)) (range : Inputs c (clearRangeCode.inputs 0 count))
    (todo : c.todo = .stmt clearLoop :: rest) :
    ∃ t, Path a c t ∧ t.todo = rest ∧ LineContext a t l s count savedDepth ∧
      IndentStack a t a.scratch count l.pos ∧ Inputs t (indentHeld indent) ∧ RootCoveredPath a entry c t := by
  let base := {c with todo := rest}
  have run : ∃ t, CoreRules.Checked lexerS3 a clearLoop {base with todo := []} .normal [] t ∧
      Effect LaserFragment.fn_935 {base with todo := []} t (rootWrites a) ∧
      (LineContext a t l s count savedDepth ∧ IndentStack a t a.scratch count l.pos ∧ Inputs t (indentHeld indent)) := by
    let initial := {c with todo := [.stmt clearLoop]}
    obtain ⟨t,path,todo,ctx,stack,held⟩ := clear_loop_path a initial l s count savedDepth indent []
      (ctx.todo _) stack held range rfl
    have checked : CoreRules.Checked lexerS3 a clearLoop {base with todo := []} .normal [] t :=
      ⟨path.count,.normal path.steps todo path.effect.2.1,path.safe,path.immutable⟩
    exact ⟨t,checked,path.effect,ctx,stack,held⟩
  obtain ⟨t,checked,effect,⟨ctx',stack',held'⟩,epoch⟩ := root_callfree_epoch_lift (c := base) ctx.current.2.2.1
    (by
      unfold FlowTasks
      repeat' constructor
      all_goals decide +kernel)
    (by intro t todo post; exact ⟨post.1.todo todo,post.2⟩) run
  have startEq : {base with todo := .stmt clearLoop :: base.todo} = c := Split.restore_todo todo
  have path : Path a c t := by
    have actual : Path a {base with todo := .stmt clearLoop :: base.todo} t :=
      ⟨checked.count,checked.segment.path,checked.safe,checked.immutable,effect⟩
    rwa [startEq] at actual
  have endTodo : t.todo = rest := by cases checked.segment <;> assumption
  exact ⟨t,path,endTodo,ctx',stack',held',root_covered_of_no_allocation path epoch⟩

#print axioms root_clear_loop_covered
end S4Shape.Callee
