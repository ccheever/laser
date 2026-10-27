import S4Shape.V2.RootJoint.IndentCode

-- @ref LLP 0002.003#118-s4-the-route — execute three concrete literal scalar groups while retaining the actual recovery continuation.
namespace SInline.ScalarStages
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules Hoare.CoreRules.Symbolic
open S4Shape.V2.RootMemory RootSplit RootSplit.IndentScan
variable {targetProgram : Program} {targetFunction : Function}
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

 theorem variant_stages (a : EntryInput) (c : Config)
    (first second third fourth fifth : Stmt) (rest : List Task)
    (live : LiveFrame targetFunction c)
    (todo : c.todo = .stmt (.seq first (.seq second (.seq (.seq third fourth) fifth))) :: rest)
    (agree : Agrees c.frame c.state env₀)
    (preserved : ∀ n ∈ targetFunction.params.flatMap paramNames, n ∈ readonly)
    (exec₁ : Hoare.CoreRules.Symbolic.exec targetFunction.locals readonly Hoare.CoreRules.Symbolic.noLengths env₀ first = .ok (env₁,none))
    (exec₂ : Hoare.CoreRules.Symbolic.exec targetFunction.locals readonly Hoare.CoreRules.Symbolic.noLengths env₁ second = .ok (env₂,none))
    (exec₃ : Hoare.CoreRules.Symbolic.exec targetFunction.locals readonly Hoare.CoreRules.Symbolic.noLengths env₂ third = .ok (env₃,none)) :
    ∃ t, Nonempty (ScalarLockstep.Prefix targetProgram targetFunction readonly c t) ∧
      t.todo = .stmt fourth :: .stmt fifth :: rest ∧ Agrees t.frame t.state env₃ := by
  let r₁ := .stmt (.seq second (.seq (.seq third fourth) fifth)) :: rest
  let d₁ := {c with todo := .stmt first :: r₁}
  have p₁ : step targetProgram c = .next d₁ := by
    simp only [step,perform,todo,performStmt,Pure.pure,Except.pure,d₁,r₁]
  obtain ⟨t₁,⟨q₁⟩,agree₁,todo₁⟩ := ScalarLockstep.block targetProgram a targetFunction readonly d₁ first _ _
    (Split.live_todo live _) agree exec₁ rfl
  let r₂ := .stmt (.seq (.seq third fourth) fifth) :: rest
  let d₂ := {t₁ with todo := .stmt second :: r₂}
  have p₂ : step targetProgram t₁ = .next d₂ := by
    simp only [step,perform,todo₁,performStmt,Pure.pure,Except.pure,d₂,r₂,r₁]
  obtain ⟨t₂,⟨q₂⟩,agree₂,todo₂⟩ := ScalarLockstep.block targetProgram a targetFunction readonly d₂ second _ _
    (Split.live_todo q₁.live _) agree₁ exec₂ rfl
  let r₃ := .stmt fifth :: rest
  let d₃ := {t₂ with todo := .stmt (.seq third fourth) :: r₃}
  have p₃ : step targetProgram t₂ = .next d₃ := by
    simp only [step,perform,todo₂,performStmt,Pure.pure,Except.pure,d₃,r₃,r₂]
  let r₄ := .stmt fourth :: r₃
  let d₄ := {t₂ with todo := .stmt third :: r₄}
  have p₄ : step targetProgram d₃ = .next d₄ := by rfl
  obtain ⟨t₃,⟨q₃⟩,agree₃,todo₃⟩ := ScalarLockstep.block targetProgram a targetFunction readonly d₄ third _ _
    (Split.live_todo q₂.live _) agree₂ exec₃ rfl
  have e₂ : CoreRules.LocalEffect c.frame readonly t₁.state t₂.state := by
    simpa only [d₂,q₁.frame,d₁] using q₂.effect
  have e₃ : CoreRules.LocalEffect c.frame readonly t₂.state t₃.state := by
    simpa only [d₄,q₂.frame,d₂,q₁.frame,d₁] using q₃.effect
  have total : CoreRules.LocalEffect c.frame readonly c.state t₃.state := (q₁.effect.trans e₂).trans e₃
  exact ⟨t₃,⟨⟨q₁.count+1+(q₂.count+1)+(q₃.count+1+1),
    ((Steps.cons p₁ q₁.path).trans (Steps.cons p₂ q₂.path)).trans (Steps.cons p₃ (Steps.cons p₄ q₃.path)),
    q₃.frame.trans (q₂.frame.trans q₁.frame),q₃.callers.trans (q₂.callers.trans q₁.callers),total,q₃.live⟩⟩,todo₃,agree₃⟩

#print axioms variant_stages
end SInline.ScalarStages
