import S4Shape.V2.RootJoint.VariantPath

-- @ref LLP 0002.003#118-s4-the-route — checked variant root prefixes use their actual steps, safety and caller effects.
namespace S4Shape.V2.RootJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open RootMemory RootSplit
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

 theorem scalar_path (a : EntryInput) (c : Config) (stmt : Stmt) (rest : List Task)
    (live : LiveFrame shapeRoot c) (todo : c.todo = .stmt stmt :: rest)
    (agree : Agrees c.frame c.state env) (preserved : ∀ n ∈ shapeRoot.params.flatMap paramNames,
      n ∈ readonly)
    (exec : Hoare.CoreRules.Symbolic.exec shapeRoot.locals readonly Hoare.CoreRules.Symbolic.noLengths env stmt =
      .ok (env',none)) :
    ∃ t, VariantPath a shapeRoot (rootWrites a) [] c t ∧ t.todo = rest ∧ t.frame = c.frame ∧ t.callers = c.callers ∧
      Hoare.CoreRules.LocalEffect c.frame readonly c.state t.state ∧ Agrees t.frame t.state env' := by
  let d := {c with todo := rest}
  obtain ⟨t,checked,frame,effect,agree⟩ := Hoare.CoreRules.Symbolic.exec_sound shapeProgram a stmt d
    live.shape live.distinct agree (Hoare.CoreRules.Symbolic.noLengths_sound _ _) exec
  have start : {d with todo := .stmt stmt :: d.todo} = c := by
    dsimp [d]
    exact Split.restore_todo todo
  have callers : t.callers = c.callers := by cases checked.segment; assumption
  refine ⟨t,?_,?_,frame,callers,effect,agree⟩
  · refine ⟨checked.count,?_,?_,checked.immutable,?_⟩
    · cases checked.segment with | normal steps _ _ => exact start ▸ steps
    · exact start ▸ checked.safe
    · exact (effect_of_local live frame callers (effect.restrict preserved)).weaken (fun _ h => False.elim h)
  · cases checked.segment; assumption

 theorem seq_path (a : EntryInput) (c : Config) (left right : Stmt) (rest : List Task)
    (live : LiveFrame shapeRoot c)
    (todo : c.todo = .stmt (.seq left right) :: rest) :
    VariantPath a shapeRoot (rootWrites a) [] c {c with todo := .stmt left :: .stmt right :: rest} := by
  apply VariantPath.todoStep a live
  simp only [step,perform,todo,performStmt,Pure.pure,Except.pure]

#print axioms scalar_path
end S4Shape.V2.RootJoint
