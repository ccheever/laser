import SInline.RootScalarPath
import SInline.RootIndentationCode
import SInline.RootSuccessCode
import S4Shape.V2.RootJoint.VariantScanPrefix
import Validator.Showcase.LexerCore.RootIndentScan.ReadPrefix

-- @ref LLP 0002.003#118-s4-the-route — checked literal stack reads retain their initialized-byte and access evidence.
namespace SInline.RootIndentation
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def scanPrepV : Stmt := RootCode.rewrite S4Shape.V2.RootJoint.Indentation.scanPrepV
def scanCondV : Expr := S4Shape.V2.RootJoint.Indentation.scanCondV
def scanArgsV : Stmt := RootCode.rewrite S4Shape.V2.RootJoint.Indentation.scanArgsV
def scanTailV : Stmt := RootCode.rewrite S4Shape.V2.RootJoint.Indentation.scanTailV

theorem scan_conditional_shapeV : scanConditional = .ite scanPrepV scanCondV (.seq scanArgsV scanTailV) .skip := rfl

 theorem variant_read_path (a : EntryInput) (c : Config) (stmt : Stmt) (rest : List Task)
    (live : LiveFrame inlineRoot c) (todo : c.todo = .stmt stmt :: rest)
    (agree : Agrees c.frame c.state env) (preserved : ∀ n ∈ inlineRoot.params.flatMap paramNames, n ∈ readonly)
    (lens : ∀ n, Sound (lengths n) (eval c.frame c.state (.len n)))
    (reads : FetchSound inlineProgram a c.frame c.state.mem c.state.initialized fetch)
    (run : execWith (readAtom inlineRoot.locals readonly lengths fetch)
      inlineRoot.locals readonly lengths env stmt = .ok (env',none)) :
    ∃ t, RootTrace a inlineRoot (rootWrites a) [] c t ∧ t.todo = rest ∧ t.frame = c.frame ∧ t.callers = c.callers ∧
      ReadEffect readonly c.frame c.state t.state ∧ Agrees t.frame t.state env' := by
  let d := {c with todo := rest}
  obtain ⟨t,checked,frame,effect,afterAgree⟩ := execRead_sound inlineProgram a stmt d
    live.shape live.distinct agree lens reads run
  have start : {d with todo := .stmt stmt :: d.todo} = c := Split.restore_todo todo
  have callers : t.callers = c.callers := by cases checked.segment; assumption
  have restricted : ReadEffect (inlineRoot.params.flatMap paramNames) c.frame c.state t.state :=
    ⟨effect.1.restrict preserved,effect.2⟩
  refine ⟨t,?_,?_,frame,callers,effect,afterAgree⟩
  · refine ⟨checked.count,?_,by simpa only [start] using checked.safe,checked.immutable,?_⟩
    · cases checked.segment with | normal path _ _ => simpa only [start] using path
    · exact (effect_of_read live frame callers restricted).weaken (fun _ h => False.elim h)
  · cases checked.segment; assumption

 theorem variant_scan_prefix_read_path (a : EntryInput) (c : Config) (rest : List Task)
    (live : LiveFrame inlineRoot c)
    (todo : c.todo = .stmt RootSnapshotCode.afterSnapshot :: rest)
    (agree : Agrees c.frame c.state env₀)
    (preserved : ∀ n ∈ inlineRoot.params.flatMap paramNames, n ∈ readonly)
    (lengths : Name → EvalM Value) (fetch : Symbolic.Fetch)
    (lens : ∀ n, Sound (lengths n) (eval c.frame c.state (.len n)))
    (reads : FetchSound inlineProgram a c.frame c.state.mem c.state.initialized fetch)
    (exec₁ : execWith (readAtom inlineRoot.locals readonly lengths fetch)
      inlineRoot.locals readonly lengths env₀ indentation = .ok (env₁,none))
    (exec₂ : Symbolic.exec inlineRoot.locals readonly Symbolic.noLengths env₁ flags = .ok (env₂,none))
    (exec₃ : Symbolic.exec inlineRoot.locals readonly Symbolic.noLengths env₂ scanPrepV = .ok (env₃,none))
    (condition : Symbolic.eval env₃ Symbolic.noLengths scanCondV = .ok (.bool true))
    (exec₄ : Symbolic.exec inlineRoot.locals readonly Symbolic.noLengths env₃ scanArgsV = .ok (env₄,none)) :
    ∃ t, RootTrace a inlineRoot (rootWrites a) [] c t ∧ t.todo = .stmt scanTailV :: .stmt RootSuccessCode.recovery :: .stmt RootSuccessCode.advance :: rest ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧
      ReadEffect readonly c.frame c.state t.state ∧ Agrees t.frame t.state env₄ := by
  have shape : c.todo = .stmt (.seq indentation (.seq flags
      (.seq (.seq scanConditional RootSuccessCode.recovery) RootSuccessCode.advance))) :: rest := by
    rw [todo,after_shape]; rfl
  let r₁ := .stmt (.seq flags (.seq (.seq scanConditional RootSuccessCode.recovery) RootSuccessCode.advance)) :: rest
  let d₁ := {c with todo := .stmt indentation :: r₁}
  have p₁ : RootTrace a inlineRoot (rootWrites a) [] c d₁ := RootScalarPath.seq_path a c indentation _ rest live shape
  obtain ⟨t₁,q₁,todo₁,frame₁,callers₁,effect₁,agree₁⟩ :=
    variant_read_path a d₁ indentation r₁ (Split.live_todo live _) rfl agree preserved lens reads exec₁
  have live₁ := Split.live_after live (p₁.trans q₁).effect
  let r₂ := .stmt (.seq (.seq scanConditional RootSuccessCode.recovery) RootSuccessCode.advance) :: rest
  let d₂ := {t₁ with todo := .stmt flags :: r₂}
  have p₂ : RootTrace a inlineRoot (rootWrites a) [] t₁ d₂ := RootScalarPath.seq_path a t₁ flags _ rest live₁ todo₁
  obtain ⟨t₂,q₂,todo₂,frame₂,callers₂,effect₂,agree₂⟩ :=
    RootScalarPath.scalar_path a d₂ flags r₂ (Split.live_todo live₁ _) rfl agree₁ preserved exec₂
  have live₂ := Split.live_after live₁ (p₂.trans q₂).effect
  let r₃ := .stmt RootSuccessCode.advance :: rest
  let d₃ := {t₂ with todo := .stmt (.seq scanConditional RootSuccessCode.recovery) :: r₃}
  have p₃ : RootTrace a inlineRoot (rootWrites a) [] t₂ d₃ := RootScalarPath.seq_path a t₂ (.seq scanConditional RootSuccessCode.recovery) RootSuccessCode.advance rest live₂ todo₂
  let r₄ := .stmt RootSuccessCode.recovery :: r₃
  let d₄ := {t₂ with todo := .stmt scanConditional :: r₄}
  have p₄ : RootTrace a inlineRoot (rootWrites a) [] d₃ d₄ := RootScalarPath.seq_path a d₃ scanConditional RootSuccessCode.recovery r₃ (Split.live_todo live₂ _) rfl
  let yes : Stmt := .seq scanArgsV scanTailV
  let d₅ := {t₂ with todo := .stmt scanPrepV :: .branch scanCondV yes .skip :: r₄}
  have p₅ : RootTrace a inlineRoot (rootWrites a) [] d₄ d₅ := by
    apply RootTrace.todoStep a (Split.live_todo live₂ _)
    simp only [step,perform,d₄,scan_conditional_shapeV,performStmt,Pure.pure,Except.pure]
    rfl
  obtain ⟨t₃,q₃,todo₃,frame₃,callers₃,effect₃,agree₃⟩ := RootScalarPath.scalar_path a d₅ scanPrepV
    (.branch scanCondV yes .skip :: r₄) (Split.live_todo live₂ _) rfl agree₂ preserved exec₃
  have live₃ := Split.live_after live₂ q₃.effect
  have actualCondition : evalBool t₃.frame t₃.state scanCondV = .ok true := by
    unfold evalBool
    rw [eval_sound agree₃ (Symbolic.noLengths_sound _ _) _ _ condition]
    rfl
  let d₆ := {t₃ with todo := .stmt yes :: r₄}
  have p₆ : RootTrace a inlineRoot (rootWrites a) [] t₃ d₆ := by
    apply RootTrace.todoStep a live₃
    simp only [step,perform,todo₃,actualCondition,Bind.bind,Except.bind,Pure.pure,Except.pure]
    rfl
  let r₅ := .stmt scanTailV :: r₄
  let d₇ := {t₃ with todo := .stmt scanArgsV :: r₅}
  have p₇ : RootTrace a inlineRoot (rootWrites a) [] d₆ d₇ := RootScalarPath.seq_path a d₆ scanArgsV scanTailV r₄ (Split.live_todo live₃ _) rfl
  obtain ⟨t₄,q₄,todo₄,frame₄,callers₄,effect₄,agree₄⟩ := RootScalarPath.scalar_path a d₇ scanArgsV r₅
    (Split.live_todo live₃ _) rfl agree₃ preserved exec₄
  have e₂ : LocalEffect c.frame readonly t₁.state t₂.state := by simpa only [d₂,frame₁,d₁] using effect₂
  have e₃ : LocalEffect c.frame readonly t₂.state t₃.state := by simpa only [d₅,frame₂,d₂,frame₁,d₁] using effect₃
  have e₄ : LocalEffect c.frame readonly t₃.state t₄.state := by simpa only [d₇,frame₃,d₅,frame₂,d₂,frame₁,d₁] using effect₄
  have total : RootTrace a inlineRoot (rootWrites a) [] c t₄ := by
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

#print axioms variant_read_path
#print axioms variant_scan_prefix_read_path
end SInline.RootIndentation
