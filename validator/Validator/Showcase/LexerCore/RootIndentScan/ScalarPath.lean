import Validator.Showcase.LexerCore.RootIndentScan.Syntax
import Validator.Showcase.LexerCore.Rules.Pure
import Validator.Showcase.LexerCore.Rules.LocalRestrict
import Validator.Showcase.LexerCore.StateFacts

/-!
[inferred] Convert scalar certificates to the root's complete path effect.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — scalar prefixes preserve the root's public inputs.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare Hoare.CoreRules Hoare.CoreRules.Symbolic

 theorem scalar_path (a : EntryInput) (c : Config) (stmt : Stmt) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_935 c) (todo : c.todo = .stmt stmt :: rest)
    (agree : Agrees c.frame c.state env) (preserved : ∀ n ∈ LaserFragment.fn_935.params.flatMap paramNames,
      n ∈ readonly)
    (exec : Symbolic.exec LaserFragment.fn_935.locals readonly Symbolic.noLengths env stmt =
      .ok (env',none)) :
    ∃ t, Path a c t ∧ t.todo = rest ∧ t.frame = c.frame ∧ t.callers = c.callers ∧
      LocalEffect c.frame readonly c.state t.state ∧ Agrees t.frame t.state env' := by
  let d := {c with todo := rest}
  obtain ⟨t,checked,frame,effect,agree⟩ := Symbolic.exec_sound lexerS3 a stmt d
    live.shape live.distinct agree (Symbolic.noLengths_sound _ _) exec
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
    (live : LiveFrame LaserFragment.fn_935 c)
    (todo : c.todo = .stmt (.seq left right) :: rest) :
    Path a c {c with todo := .stmt left :: .stmt right :: rest} := by
  apply Split.Path.todoStep a live
  simp only [step,perform,todo,performStmt,Pure.pure,Except.pure]

 theorem stages_path (a : EntryInput) (c : Config)
    (first second third fourth fifth : Stmt) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_935 c)
    (todo : c.todo = .stmt (.seq first (.seq second (.seq (.seq third fourth) fifth))) :: rest)
    (agree : Agrees c.frame c.state env₀)
    (preserved : ∀ n ∈ LaserFragment.fn_935.params.flatMap paramNames, n ∈ readonly)
    (exec₁ : Symbolic.exec LaserFragment.fn_935.locals readonly Symbolic.noLengths env₀ first = .ok (env₁,none))
    (exec₂ : Symbolic.exec LaserFragment.fn_935.locals readonly Symbolic.noLengths env₁ second = .ok (env₂,none))
    (exec₃ : Symbolic.exec LaserFragment.fn_935.locals readonly Symbolic.noLengths env₂ third = .ok (env₃,none)) :
    ∃ t, Path a c t ∧ t.todo = .stmt fourth :: .stmt fifth :: rest ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧
      LocalEffect c.frame readonly c.state t.state ∧ Agrees t.frame t.state env₃ := by
  let r₁ := .stmt (.seq second (.seq (.seq third fourth) fifth)) :: rest
  let d₁ := {c with todo := .stmt first :: r₁}
  have p₁ : Path a c d₁ := seq_path a c first _ rest live todo
  obtain ⟨t₁,q₁,todo₁,frame₁,callers₁,effect₁,agree₁⟩ :=
    scalar_path a d₁ first r₁ (Split.live_todo live _) rfl agree preserved exec₁
  have live₁ := Split.live_after live (p₁.trans q₁).effect
  let r₂ := .stmt (.seq (.seq third fourth) fifth) :: rest
  let d₂ := {t₁ with todo := .stmt second :: r₂}
  have p₂ : Path a t₁ d₂ := seq_path a t₁ second _ rest live₁ todo₁
  obtain ⟨t₂,q₂,todo₂,frame₂,callers₂,effect₂,agree₂⟩ :=
    scalar_path a d₂ second r₂ (Split.live_todo live₁ _) rfl agree₁ preserved exec₂
  have live₂ := Split.live_after live₁ (p₂.trans q₂).effect
  let r₃ := .stmt fifth :: rest
  let d₃ := {t₂ with todo := .stmt (.seq third fourth) :: r₃}
  have p₃ : Path a t₂ d₃ := seq_path a t₂ (.seq third fourth) fifth rest live₂ todo₂
  let r₄ := .stmt fourth :: r₃
  let d₄ := {t₂ with todo := .stmt third :: r₄}
  have p₄ : Path a d₃ d₄ := seq_path a d₃ third fourth r₃ (Split.live_todo live₂ _) rfl
  obtain ⟨t₃,q₃,todo₃,frame₃,callers₃,effect₃,agree₃⟩ :=
    scalar_path a d₄ third r₄ (Split.live_todo live₂ _) rfl agree₂ preserved exec₃
  refine ⟨t₃,p₁.trans (q₁.trans (p₂.trans (q₂.trans (p₃.trans (p₄.trans q₃))))),
    todo₃,frame₃.trans (frame₂.trans frame₁),callers₃.trans (callers₂.trans callers₁),?_,agree₃⟩
  have e₂ : LocalEffect c.frame readonly t₁.state t₂.state := by
    simpa only [d₂,frame₁,d₁] using effect₂
  have e₃ : LocalEffect c.frame readonly t₂.state t₃.state := by
    simpa only [d₄,frame₂,d₂,frame₁,d₁] using effect₃
  exact (effect₁.trans e₂).trans e₃

 theorem local_inputs (effect : LocalEffect c.frame readonly c.state t.state)
    (frame : t.frame = c.frame) (inputs : Inputs c xs)
    (preserved : ∀ nv ∈ xs, nv.1 ∈ readonly) : Inputs t xs := by
  intro nv hn
  rw [frame,effect.2.2.2.2.2 nv.1 (preserved nv hn)]
  exact inputs nv hn

end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
