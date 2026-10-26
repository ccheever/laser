import S4Shape.V2.ScanJoint.Control

-- @ref LLP 0002.003#118-s4-the-route — finite interior branches use the same path relation without asserting loop-header first-token flags.
namespace S4Shape.V2.ScanJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanProgress (Path)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem control_select_path (live : LiveFrame fn c) (agree : Agrees c.frame c.state env)
    (todo : c.todo = .stmt (.ite prep condition yes no) :: rest)
    (executed : pureExec fn.locals readonly env prep = .ok (out,.normal))
    (test : Symbolic.eval out noLengths condition = .ok (.bool selected)) :
    ∃ t, Path p a c t ∧ LiveFrame fn t ∧ t.frame = c.frame ∧
      LocalEffect c.frame readonly c.state t.state ∧ Agrees t.frame t.state out ∧
      t.todo = .stmt (if selected then yes else no) :: rest := by
  let tasks := .stmt prep :: .branch condition yes no :: rest
  let entry := {c with todo := tasks}
  have enter : step p c = .next entry := by
    simp [step,perform,todo,performStmt,tasks,entry,Pure.pure,Except.pure]
  have first := Path.todoStep p a c enter
  obtain ⟨m,middle,after,frame,effect,reads,todoM⟩ := control_path
    (Split.live_todo live tasks) agree rfl executed
  have tested : evalBool m.frame m.state condition = .ok selected := by
    unfold evalBool
    rw [Symbolic.eval_sound reads (noLengths_sound _ _) condition (.bool selected) test]
    rfl
  let final := .stmt (if selected then yes else no) :: rest
  have last : Path p a m {m with todo := final} := Path.todoStep p a m
    (by simp [step,perform,todoM,tested,Bind.bind,Except.bind,Pure.pure,Except.pure,final])
  exact ⟨_,first.trans (middle.trans last),Split.live_todo after final,frame,effect,reads,rfl⟩

#print axioms control_select_path
end S4Shape.V2.ScanJoint
