import S4Shape.V2.Scan.Paths
import Validator.Showcase.LexerCore.ScanCommit.Path

-- @ref LLP 0002.003#118-s4-the-route — lift bounded scalar certificates to their actual continuation in either program.
namespace S4Shape.V2.ScanValues.Lockstep
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanProgress (Path)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

/-- No result or callee precondition is assumed: this runs a scalar literal
certificate and returns its real pending continuation. -/
theorem scalar_path (live : LiveFrame fn c) (agree : Symbolic.Agrees c.frame c.state env)
    (todo : c.todo = .stmt code :: rest)
    (executed : Symbolic.exec fn.locals readonly Symbolic.noLengths env code = .ok (env',none)) :
    ∃ t, Path p a c t ∧ LiveFrame fn t ∧ t.frame = c.frame ∧
      LocalEffect c.frame readonly c.state t.state ∧ Symbolic.Agrees t.frame t.state env' ∧ t.todo = rest := by
  let base := {c with todo := rest}
  obtain ⟨t,checked,frame,effect,agree⟩ := Symbolic.exec_sound p a code base live.shape live.distinct
    agree (Symbolic.noLengths_sound _ _) executed
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have afterTodo : t.todo = rest := by cases checked.segment <;> assumption
  have steps := checked.segment.path
  have safe := checked.safe
  change Steps p checked.count {c with todo := .stmt code :: rest} t at steps
  change AccessSafe p a checked.count {c with todo := .stmt code :: rest} at safe
  rw [Split.restore_todo todo] at steps safe
  exact ⟨t,⟨checked.count,steps,safe,checked.immutable,frame,callers⟩,
    live.local frame callers effect,frame,effect,agree,afterTodo⟩

/-- Reuse S3's syntactic spine relation; only its path theorem is generalized
to an arbitrary program, literal function, and protected-name list. -/
theorem spine_path (spine : ScanSplit.Commit.Spine prefix_ tail whole) :
    ∀ (c : Config) rest env env', LiveFrame fn c → Symbolic.Agrees c.frame c.state env →
      c.todo = .stmt whole :: rest →
      Symbolic.exec fn.locals readonly Symbolic.noLengths env prefix_ = .ok (env',none) →
      ∃ t, Path p a c t ∧ LiveFrame fn t ∧ t.frame = c.frame ∧
        LocalEffect c.frame readonly c.state t.state ∧ Symbolic.Agrees t.frame t.state env' ∧
        t.todo = .stmt tail :: rest := by
  induction spine with
  | last head tail =>
    intro c rest env env' live agree todo executed
    have next : step p c = .next {c with todo := .stmt head :: .stmt tail :: rest} := by
      simpa only [Split.restore_todo todo] using step_seq p {c with todo := rest} head tail
    have admin := Path.todoStep p a c next
    obtain ⟨t,path,afterLive,frame,effect,afterAgree,afterTodo⟩ := scalar_path
      (Split.live_todo live (.stmt head :: .stmt tail :: rest)) agree rfl executed
    exact ⟨t,admin.trans path,afterLive,frame,effect,afterAgree,afterTodo⟩
  | @seq prefix_ tail whole head spine ih =>
    intro c rest env env' live agree todo executed
    rcases Symbolic.bind_ok.mp executed with ⟨⟨middle,out⟩,first,second⟩
    cases out with
    | some values => simp [Pure.pure,Except.pure] at second
    | none =>
      have next : step p c = .next {c with todo := .stmt head :: .stmt whole :: rest} := by
        simpa only [Split.restore_todo todo] using step_seq p {c with todo := rest} head whole
      have admin := Path.todoStep p a c next
      obtain ⟨m,path,afterLive,frame,effect,afterAgree,afterTodo⟩ := scalar_path
        (Split.live_todo live (.stmt head :: .stmt whole :: rest)) agree rfl first
      obtain ⟨t,suffix_,liveT,frameT,effectT,agreeT,todoT⟩ := ih m rest middle env' afterLive afterAgree afterTodo second
      exact ⟨t,admin.trans (path.trans suffix_),liveT,frameT.trans frame,
        effect.trans (by simpa only [frame] using effectT),agreeT,todoT⟩

#print axioms scalar_path
#print axioms spine_path
end S4Shape.V2.ScanValues.Lockstep
