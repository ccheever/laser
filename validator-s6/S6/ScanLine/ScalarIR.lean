import S6.ScanLine.ReadIR
import Validator.Showcase.LexerCore.ScanIdentPunct.IdentifierAtoms

/-!
[inferred] A generic pure scalar stage stops at its actual continuation and
exposes its protected reads. Branch certificates remain ordinary evaluations.
-- @ref LLP 0002.003.001#8-the-s6-pilot — scalar composition without branch histories.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
variable {a : EntryInput} {c t : Config} {frame : Frame} {before after_ : State}

theorem finite_scalar_stage (live : LiveFrame scanLineFn c)
    (pending : c.todo = .stmt stmt::tail) (inputs : Inputs c env)
    (run : CoreRules.Symbolic.exec scanLineFn.locals keep CoreRules.Symbolic.noLengths env stmt = .ok (env',none)) :
    ∃ t, CoreRules.ReadPath lexerS3 a keep c t ∧ LiveFrame scanLineFn t ∧
      t.todo = tail ∧ CoreRules.Symbolic.Agrees t.frame t.state env' := by
  let base := {c with todo := tail}
  obtain ⟨t,checked,frame,effect,agree⟩ := CoreRules.Symbolic.exec_sound lexerS3 a stmt base live.shape live.distinct
    (agrees_of_inputs inputs) (CoreRules.Symbolic.noLengths_sound c.frame c.state) run
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have readEffect : CoreRules.ReadEffect keep c.frame c.state t.state := CoreRules.ReadEffect.localUpdate effect
  have path : CoreRules.ReadPath lexerS3 a keep c t := by
    have path := CoreRules.Checked.readPath checked frame readEffect
    change CoreRules.ReadPath lexerS3 a keep {c with todo := .stmt stmt::tail} t at path
    rwa [Split.restore_todo pending] at path
  refine ⟨t,path,live.local frame callers effect,?_,agree⟩
  cases checked.segment <;> assumption

theorem scalar_select_stage {cond : Validator.Showcase.FragmentV1.Expr} (live : LiveFrame scanLineFn c)
    (pending : c.todo = .stmt (.ite prep cond yes no)::tail) (inputs : Inputs c env)
    (run : CoreRules.Symbolic.exec scanLineFn.locals keep CoreRules.Symbolic.noLengths env prep = .ok (env',none))
    (test : CoreRules.Symbolic.eval env' CoreRules.Symbolic.noLengths cond = .ok (.bool flag)) :
    ∃ t, CoreRules.ReadPath lexerS3 a keep c t ∧ LiveFrame scanLineFn t ∧
      t.todo = .stmt (if flag then yes else no)::tail ∧ CoreRules.Symbolic.Agrees t.frame t.state env' := by
  let d := {c with todo := .stmt prep::.branch cond yes no::tail}
  have first : step lexerS3 c = .next d := by simp only [step,perform,pending,performStmt]; rfl
  have firstPath := CoreRules.ReadPath.todoStep lexerS3 a keep c first
  obtain ⟨m,path,mLive,mTodo,agree⟩ := finite_scalar_stage (Split.live_todo live d.todo) rfl inputs run
  have actual : evalBool m.frame m.state cond = .ok flag := by
    unfold evalBool
    rw [CoreRules.Symbolic.eval_sound agree (CoreRules.Symbolic.noLengths_sound m.frame m.state) cond (.bool flag) test]
    rfl
  let t := {m with todo := .stmt (if flag then yes else no)::tail}
  have last : step lexerS3 m = .next t := by simp only [step,perform,mTodo,actual]; rfl
  exact ⟨t,firstPath.trans (path.trans (CoreRules.ReadPath.todoStep lexerS3 a keep m last)),Split.live_todo mLive _,rfl,agree⟩

theorem alloc_effect_protect (effect : AllocReadEffect keep frame before after_)
    (reads : ∀ name ∈ more, frame.read after_ name = frame.read before name) :
    AllocReadEffect more frame before after_ :=
  ⟨effect.grows,effect.memory,effect.initialized,effect.outside,reads,effect.fresh,effect.reads⟩

#print axioms finite_scalar_stage
end S6.ScanLine
