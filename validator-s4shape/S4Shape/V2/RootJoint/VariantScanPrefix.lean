import S4Shape.V2.RootJoint.VariantScalarPath

-- @ref LLP 0002.003#118-s4-the-route — preserve the literal scalar and conditional tasks up to the actual V2 scan call.
namespace S4Shape.V2.RootJoint.Indentation
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open RootMemory RootSplit
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def scanPrepV : Stmt := match Indentation.scanConditional with | .ite p _ _ _ => p | _ => .skip
def scanCondV : Expr := match Indentation.scanConditional with | .ite _ e _ _ => e | _ => .lit (.bool false)
def scanYesV : Stmt := match Indentation.scanConditional with | .ite _ _ y _ => y | _ => .skip
def scanArgsV : Stmt := left scanYesV
def scanTailV : Stmt := right scanYesV

theorem scan_conditional_shapeV : Indentation.scanConditional = .ite scanPrepV scanCondV (.seq scanArgsV scanTailV) .skip := rfl
 theorem variant_scan_prefix (a : EntryInput) (c : Config) (rest : List Task)
    (live : LiveFrame shapeRoot c)
    (todo : c.todo = .stmt Stages.afterSnapshot :: rest)
    (agree : Agrees c.frame c.state env₀)
    (preserved : ∀ n ∈ shapeRoot.params.flatMap paramNames, n ∈ readonly)
    (exec₁ : Hoare.CoreRules.Symbolic.exec shapeRoot.locals readonly Hoare.CoreRules.Symbolic.noLengths env₀ indentation = .ok (env₁,none))
    (exec₂ : Hoare.CoreRules.Symbolic.exec shapeRoot.locals readonly Hoare.CoreRules.Symbolic.noLengths env₁ flags = .ok (env₂,none))
    (exec₃ : Hoare.CoreRules.Symbolic.exec shapeRoot.locals readonly Hoare.CoreRules.Symbolic.noLengths env₂ scanPrepV = .ok (env₃,none))
    (condition : Hoare.CoreRules.Symbolic.eval env₃ Hoare.CoreRules.Symbolic.noLengths scanCondV = .ok (.bool true))
    (exec₄ : Hoare.CoreRules.Symbolic.exec shapeRoot.locals readonly Hoare.CoreRules.Symbolic.noLengths env₃ scanArgsV = .ok (env₄,none)) :
    ∃ t, VariantPath a shapeRoot (rootWrites a) [] c t ∧ t.todo = .stmt scanTailV :: .stmt Stages.recovery :: .stmt Stages.advance :: rest ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧
      Hoare.CoreRules.LocalEffect c.frame readonly c.state t.state ∧ Agrees t.frame t.state env₄ := by
  have shape : c.todo = .stmt (.seq indentation (.seq flags
      (.seq (.seq Indentation.scanConditional Stages.recovery) Stages.advance))) :: rest := by
    rw [todo,Stages.after_snapshot_shape]; rfl
  let r₁ := .stmt (.seq flags (.seq (.seq Indentation.scanConditional Stages.recovery) Stages.advance)) :: rest
  let d₁ := {c with todo := .stmt indentation :: r₁}
  have p₁ : VariantPath a shapeRoot (rootWrites a) [] c d₁ := seq_path a c indentation _ rest live shape
  obtain ⟨t₁,q₁,todo₁,frame₁,callers₁,effect₁,agree₁⟩ :=
    scalar_path a d₁ indentation r₁ (Split.live_todo live _) rfl agree preserved exec₁
  have live₁ := Split.live_after live (p₁.trans q₁).effect
  let r₂ := .stmt (.seq (.seq Indentation.scanConditional Stages.recovery) Stages.advance) :: rest
  let d₂ := {t₁ with todo := .stmt flags :: r₂}
  have p₂ : VariantPath a shapeRoot (rootWrites a) [] t₁ d₂ := seq_path a t₁ flags _ rest live₁ todo₁
  obtain ⟨t₂,q₂,todo₂,frame₂,callers₂,effect₂,agree₂⟩ :=
    scalar_path a d₂ flags r₂ (Split.live_todo live₁ _) rfl agree₁ preserved exec₂
  have live₂ := Split.live_after live₁ (p₂.trans q₂).effect
  let r₃ := .stmt Stages.advance :: rest
  let d₃ := {t₂ with todo := .stmt (.seq Indentation.scanConditional Stages.recovery) :: r₃}
  have p₃ : VariantPath a shapeRoot (rootWrites a) [] t₂ d₃ := seq_path a t₂ (.seq Indentation.scanConditional Stages.recovery) Stages.advance rest live₂ todo₂
  let r₄ := .stmt Stages.recovery :: r₃
  let d₄ := {t₂ with todo := .stmt Indentation.scanConditional :: r₄}
  have p₄ : VariantPath a shapeRoot (rootWrites a) [] d₃ d₄ := seq_path a d₃ Indentation.scanConditional Stages.recovery r₃ (Split.live_todo live₂ _) rfl
  let yes : Stmt := .seq scanArgsV scanTailV
  let d₅ := {t₂ with todo := .stmt scanPrepV :: .branch scanCondV yes .skip :: r₄}
  have p₅ : VariantPath a shapeRoot (rootWrites a) [] d₄ d₅ := by
    apply VariantPath.todoStep a (Split.live_todo live₂ _)
    simp only [step,perform,d₄,scan_conditional_shapeV,performStmt,Pure.pure,Except.pure]
    rfl
  obtain ⟨t₃,q₃,todo₃,frame₃,callers₃,effect₃,agree₃⟩ := scalar_path a d₅ scanPrepV
    (.branch scanCondV yes .skip :: r₄) (Split.live_todo live₂ _) rfl agree₂ preserved exec₃
  have live₃ := Split.live_after live₂ q₃.effect
  have actualCondition : evalBool t₃.frame t₃.state scanCondV = .ok true := by
    unfold evalBool
    rw [eval_sound agree₃ (Hoare.CoreRules.Symbolic.noLengths_sound _ _) _ _ condition]
    rfl
  let d₆ := {t₃ with todo := .stmt yes :: r₄}
  have p₆ : VariantPath a shapeRoot (rootWrites a) [] t₃ d₆ := by
    apply VariantPath.todoStep a live₃
    simp only [step,perform,todo₃,actualCondition,Bind.bind,Except.bind,Pure.pure,Except.pure]
    rfl
  let r₅ := .stmt scanTailV :: r₄
  let d₇ := {t₃ with todo := .stmt scanArgsV :: r₅}
  have p₇ : VariantPath a shapeRoot (rootWrites a) [] d₆ d₇ := seq_path a d₆ scanArgsV scanTailV r₄ (Split.live_todo live₃ _) rfl
  obtain ⟨t₄,q₄,todo₄,frame₄,callers₄,effect₄,agree₄⟩ := scalar_path a d₇ scanArgsV r₅
    (Split.live_todo live₃ _) rfl agree₃ preserved exec₄
  have e₂ : Hoare.CoreRules.LocalEffect c.frame readonly t₁.state t₂.state := by simpa only [d₂,frame₁,d₁] using effect₂
  have e₃ : Hoare.CoreRules.LocalEffect c.frame readonly t₂.state t₃.state := by simpa only [d₅,frame₂,d₂,frame₁,d₁] using effect₃
  have e₄ : Hoare.CoreRules.LocalEffect c.frame readonly t₃.state t₄.state := by simpa only [d₇,frame₃,d₅,frame₂,d₂,frame₁,d₁] using effect₄
  have total : VariantPath a shapeRoot (rootWrites a) [] c t₄ := by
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
    callers₄.trans (callers₃.trans (callers₂.trans callers₁)),(effect₁.trans e₂).trans (e₃.trans e₄),agree₄⟩

#print axioms variant_scan_prefix
end S4Shape.V2.RootJoint.Indentation
