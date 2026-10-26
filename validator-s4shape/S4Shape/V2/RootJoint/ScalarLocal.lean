import S4Shape.V2.RootJoint.ScalarPair

-- @ref LLP 0002.003#118-s4-the-route — retain the scalar local effects needed by the frozen recovery resource transfer.
namespace S4Shape.V2.RootJoint.ScalarLocal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open RootMemory RootSplit RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem block (a : EntryInput) (c d : Config) (stmtF stmtV : Stmt)
    (envF envV outF outV : Hoare.CoreRules.Symbolic.Env)
    (readonly : List Name) (synced : ∀ name ∈ Stages.readNames target,
      (∃ value, Hoare.CoreRules.Symbolic.read outF name = .ok value ∧ Hoare.CoreRules.Symbolic.read outV name = .ok value) ∨
      (name ∈ readonly ∧ name ∈ Stages.readNames stage))
    (paramsF : ∀ name ∈ LaserFragment.fn_935.params.flatMap paramNames, name ∈ readonly)
    (live : LiveFrame LaserFragment.fn_935 c) (pair : Stages.StatePair a stage c d)
    (inputsF : Hoare.CoreRules.Symbolic.Agrees c.frame c.state envF) (inputsV : Hoare.CoreRules.Symbolic.Agrees d.frame d.state envV)
    (execF : Hoare.CoreRules.Symbolic.exec LaserFragment.fn_935.locals readonly Hoare.CoreRules.Symbolic.noLengths envF stmtF = .ok (outF,none))
    (execV : Hoare.CoreRules.Symbolic.exec shapeRoot.locals readonly Hoare.CoreRules.Symbolic.noLengths envV stmtV = .ok (outV,none)) :
    ∃ t u, Checked lexerS3 a stmtF c .normal [] t ∧ Checked shapeProgram a stmtV d .normal [] u ∧
      Effect LaserFragment.fn_935 c t (fun _ => False) ∧ Effect shapeRoot d u (fun _ => False) ∧
      Stages.StatePair a target t u ∧ Keeps readonly c t ∧ Keeps readonly d u ∧
      Hoare.CoreRules.Symbolic.Agrees t.frame t.state outF ∧ Hoare.CoreRules.Symbolic.Agrees u.frame u.state outV ∧
      Hoare.CoreRules.LocalEffect c.frame readonly c.state t.state ∧
      Hoare.CoreRules.LocalEffect d.frame readonly d.state u.state := by
  obtain ⟨t,checkedF,frameF,localF,agreeF⟩ := Hoare.CoreRules.Symbolic.exec_sound lexerS3 a stmtF c
    live.shape live.distinct inputsF (Hoare.CoreRules.Symbolic.noLengths_sound _ _) execF
  obtain ⟨u,checkedV,frameV,localV,agreeV⟩ := Hoare.CoreRules.Symbolic.exec_sound shapeProgram a stmtV d
    pair.live.shape pair.live.distinct inputsV (Hoare.CoreRules.Symbolic.noLengths_sound _ _) execV
  have callersF : t.callers = c.callers := by cases checkedF.segment <;> assumption
  have callersV : u.callers = d.callers := by cases checkedV.segment <;> assumption
  have paramsV : ∀ n ∈ shapeRoot.params.flatMap paramNames, n ∈ readonly := by
    have params : shapeRoot.params.flatMap paramNames = LaserFragment.fn_935.params.flatMap paramNames := rfl
    rw [params]; exact paramsF
  have effectF := effect_of_local live frameF callersF (effect_params_of_subset localF paramsF)
  have effectV := effect_of_local pair.live frameV callersV (effect_params_of_subset localV paramsV)
  have keepF : Keeps readonly c t := fun name member => by rw [frameF]; exact localF.2.2.2.2.2 name member
  have keepV : Keeps readonly d u := fun name member => by rw [frameV]; exact localV.2.2.2.2.2 name member
  have bytes := public_equal_of_effects pair.memory effectF effectV (fun _ impossible => impossible.elim)
  exact ⟨t,u,checkedF,checkedV,effectF,effectV,(by
    refine ⟨bytes,?_,Split.live_after pair.live effectV,effectV.2.1.trans pair.callers,?_,?_⟩
    · intro name member; rw [frameF,frameV]; exact pair.buffers name member
    · intro name member
      rcases synced name member with ⟨value,readF,readV⟩ | ⟨kept,old⟩
      · exact (agreeF name value readF).trans (agreeV name value readV).symm
      · exact (keepF name kept).trans ((pair.reads name old).trans (keepV name kept).symm)
    · rw [frameV]; exact pair.bufferDistinct),keepF,keepV,agreeF,agreeV,localF,localV⟩

#print axioms block
end S4Shape.V2.RootJoint.ScalarLocal
