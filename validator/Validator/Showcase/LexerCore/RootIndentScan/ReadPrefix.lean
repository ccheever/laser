import Validator.Showcase.LexerCore.RootIndentScan.EqualSyntax
import Validator.Showcase.LexerCore.RootIndentScan.ScanPrefix

/-!
[inferred] Read-only indentation admission composes with the same frozen
scalar continuation as the tab and nested paths.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — real read traces at the scan boundary.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

 theorem read_path (a : EntryInput) (c : Config) (stmt : Stmt) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_935 c) (todo : c.todo = .stmt stmt :: rest)
    (agree : Agrees c.frame c.state env) (preserved : ∀ n ∈ LaserFragment.fn_935.params.flatMap paramNames, n ∈ readonly)
    (lens : ∀ n, Sound (lengths n) (eval c.frame c.state (.len n)))
    (reads : FetchSound lexerS3 a c.frame c.state.mem c.state.initialized fetch)
    (run : execWith (readAtom LaserFragment.fn_935.locals readonly lengths fetch)
      LaserFragment.fn_935.locals readonly lengths env stmt = .ok (env',none)) :
    ∃ t, Path a c t ∧ t.todo = rest ∧ t.frame = c.frame ∧ t.callers = c.callers ∧
      ReadEffect readonly c.frame c.state t.state ∧ Agrees t.frame t.state env' := by
  let d := {c with todo := rest}
  obtain ⟨t,checked,frame,effect,afterAgree⟩ := execRead_sound lexerS3 a stmt d
    live.shape live.distinct agree lens reads run
  have start : {d with todo := .stmt stmt :: d.todo} = c := Split.restore_todo todo
  have callers : t.callers = c.callers := by cases checked.segment; assumption
  have restricted : ReadEffect (LaserFragment.fn_935.params.flatMap paramNames) c.frame c.state t.state :=
    ⟨effect.1.restrict preserved,effect.2⟩
  refine ⟨t,?_,?_,frame,callers,effect,afterAgree⟩
  · refine ⟨checked.count,?_,by simpa only [start] using checked.safe,checked.immutable,?_⟩
    · cases checked.segment with | normal path _ _ => simpa only [start] using path
    · exact (effect_of_read live frame callers restricted).weaken (fun _ h => False.elim h)
  · cases checked.segment; assumption

 theorem read_inputs (effect : ReadEffect readonly c.frame c.state t.state)
    (frame : t.frame = c.frame) (inputs : Inputs c xs)
    (preserved : ∀ nv ∈ xs, nv.1 ∈ readonly) : Inputs t xs := by
  intro nv member
  rw [frame]
  exact (effect.1.2.2.2.2.2 nv.1 (preserved nv member)).trans (inputs nv member)

 theorem scan_prefix_read_path (a : EntryInput) (c : Config) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_935 c)
    (todo : c.todo = .stmt afterSnapshot :: rest)
    (agree : Agrees c.frame c.state env₀)
    (preserved : ∀ n ∈ LaserFragment.fn_935.params.flatMap paramNames, n ∈ readonly)
    (lengths : Name → EvalM Value) (fetch : Symbolic.Fetch)
    (lens : ∀ n, Sound (lengths n) (eval c.frame c.state (.len n)))
    (reads : FetchSound lexerS3 a c.frame c.state.mem c.state.initialized fetch)
    (exec₁ : execWith (readAtom LaserFragment.fn_935.locals readonly lengths fetch)
      LaserFragment.fn_935.locals readonly lengths env₀ indentationAndSeen = .ok (env₁,none))
    (exec₂ : Symbolic.exec LaserFragment.fn_935.locals readonly Symbolic.noLengths env₁ classificationReset = .ok (env₂,none))
    (exec₃ : Symbolic.exec LaserFragment.fn_935.locals readonly Symbolic.noLengths env₂ scanPreparation = .ok (env₃,none))
    (condition : Symbolic.eval env₃ Symbolic.noLengths scanCondition = .ok (.bool true))
    (exec₄ : Symbolic.exec LaserFragment.fn_935.locals readonly Symbolic.noLengths env₃ scanArguments = .ok (env₄,none)) :
    ∃ t, Path a c t ∧ t.todo = .stmt (scanTail scanSite) :: .stmt recovery :: .stmt RootSplit.advance :: rest ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧
      ReadEffect readonly c.frame c.state t.state ∧ Agrees t.frame t.state env₄ := by
  have shape : c.todo = .stmt (.seq indentationAndSeen (.seq classificationReset
      (.seq (.seq scanConditional recovery) RootSplit.advance))) :: rest := by
    rw [todo,after_snapshot_shape]; rfl
  let r₁ := .stmt (.seq classificationReset (.seq (.seq scanConditional recovery) RootSplit.advance)) :: rest
  let d₁ := {c with todo := .stmt indentationAndSeen :: r₁}
  have p₁ : Path a c d₁ := seq_path a c indentationAndSeen _ rest live shape
  obtain ⟨t₁,q₁,todo₁,frame₁,callers₁,effect₁,agree₁⟩ :=
    read_path a d₁ indentationAndSeen r₁ (Split.live_todo live _) rfl agree preserved lens reads exec₁
  have live₁ := Split.live_after live (p₁.trans q₁).effect
  let r₂ := .stmt (.seq (.seq scanConditional recovery) RootSplit.advance) :: rest
  let d₂ := {t₁ with todo := .stmt classificationReset :: r₂}
  have p₂ : Path a t₁ d₂ := seq_path a t₁ classificationReset _ rest live₁ todo₁
  obtain ⟨t₂,q₂,todo₂,frame₂,callers₂,effect₂,agree₂⟩ :=
    scalar_path a d₂ classificationReset r₂ (Split.live_todo live₁ _) rfl agree₁ preserved exec₂
  have live₂ := Split.live_after live₁ (p₂.trans q₂).effect
  let r₃ := .stmt RootSplit.advance :: rest
  let d₃ := {t₂ with todo := .stmt (.seq scanConditional recovery) :: r₃}
  have p₃ : Path a t₂ d₃ := seq_path a t₂ (.seq scanConditional recovery) RootSplit.advance rest live₂ todo₂
  let r₄ := .stmt recovery :: r₃
  let d₄ := {t₂ with todo := .stmt scanConditional :: r₄}
  have p₄ : Path a d₃ d₄ := seq_path a d₃ scanConditional recovery r₃ (Split.live_todo live₂ _) rfl
  let yes : Stmt := .seq scanArguments (scanTail scanSite)
  let d₅ := {t₂ with todo := .stmt scanPreparation :: .branch scanCondition yes .skip :: r₄}
  have p₅ : Path a d₄ d₅ := by
    apply Split.Path.todoStep a (Split.live_todo live₂ _)
    simp only [step,perform,d₄,scan_conditional_shape,performStmt,Pure.pure,Except.pure]
    rfl
  obtain ⟨t₃,q₃,todo₃,frame₃,callers₃,effect₃,agree₃⟩ := scalar_path a d₅ scanPreparation
    (.branch scanCondition yes .skip :: r₄) (Split.live_todo live₂ _) rfl agree₂ preserved exec₃
  have live₃ := Split.live_after live₂ q₃.effect
  have actualCondition : evalBool t₃.frame t₃.state scanCondition = .ok true := by
    unfold evalBool
    rw [eval_sound agree₃ (Symbolic.noLengths_sound _ _) _ _ condition]
    rfl
  let d₆ := {t₃ with todo := .stmt yes :: r₄}
  have p₆ : Path a t₃ d₆ := by
    apply Split.Path.todoStep a live₃
    simp only [step,perform,todo₃,actualCondition,Bind.bind,Except.bind,Pure.pure,Except.pure]
    rfl
  let r₅ := .stmt (scanTail scanSite) :: r₄
  let d₇ := {t₃ with todo := .stmt scanArguments :: r₅}
  have p₇ : Path a d₆ d₇ := seq_path a d₆ scanArguments (scanTail scanSite) r₄ (Split.live_todo live₃ _) rfl
  obtain ⟨t₄,q₄,todo₄,frame₄,callers₄,effect₄,agree₄⟩ := scalar_path a d₇ scanArguments r₅
    (Split.live_todo live₃ _) rfl agree₃ preserved exec₄
  have e₂ : LocalEffect c.frame readonly t₁.state t₂.state := by simpa only [d₂,frame₁,d₁] using effect₂
  have e₃ : LocalEffect c.frame readonly t₂.state t₃.state := by simpa only [d₅,frame₂,d₂,frame₁,d₁] using effect₃
  have e₄ : LocalEffect c.frame readonly t₃.state t₄.state := by simpa only [d₇,frame₃,d₅,frame₂,d₂,frame₁,d₁] using effect₄
  have total : Path a c t₄ := by
    apply p₁.trans
    apply q₁.trans
    apply p₂.trans
    apply q₂.trans
    apply p₃.trans
    apply p₄.trans
    apply p₅.trans
    apply q₃.trans
    apply p₆.trans
    exact p₇.trans q₄
  refine ⟨t₄,total,
    todo₄,frame₄.trans (frame₃.trans (frame₂.trans frame₁)),
    callers₄.trans (callers₃.trans (callers₂.trans callers₁)),effect₁.trans (ReadEffect.localUpdate (e₂.trans (e₃.trans e₄))),agree₄⟩


#print axioms scan_prefix_read_path
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
