import S4Shape.V2.RootMemory.AttributeStep
import S4Shape.V2.RootJoint.BlankStage

-- @ref LLP 0002.003#118-s4-the-route — compose snapshot scalar blocks with one public state relation rather than a second field replay.
namespace S4Shape.V2.RootJoint.StageBlocks
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open RootMemory RootSplit RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem line_names : ∀ name ∈ Stages.readNames (.lineTail base), name ∈ keep := by
  intro name member
  simp only [Stages.readNames,Stages.coreNames,Stages.lineNames,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) |
    (rfl | rfl | rfl | rfl) <;> simp [keep]

theorem paired_after (pair : Stages.StatePair a (.lineTail base) c d)
    (effectF : Effect LaserFragment.fn_935 c t allowed) (effectV : Effect shapeRoot d u allowed)
    (bytes : PublicEqual (Public a) t u)
    (keptF : Keeps keep c t) (keptV : Keeps keep d u) : Stages.StatePair a (.lineTail base) t u := by
  refine ⟨bytes,?_,Split.live_after pair.live effectV,effectV.2.1.trans pair.callers,?_,?_⟩
  · intro name member; rw [effectF.1,effectV.1]; exact pair.buffers name member
  · intro name member
    exact (keptF name (line_names name member)).trans
      ((pair.reads name member).trans (keptV name (line_names name member)).symm)
  · rw [effectV.1]; exact pair.bufferDistinct

theorem pure (a : EntryInput) (c d : Config) (stmtF stmtV : Stmt)
    (envF envV outF outV : Hoare.CoreRules.Symbolic.Env)
    (live : LiveFrame LaserFragment.fn_935 c) (pair : Stages.StatePair a (.lineTail base) c d)
    (inputsF : Inputs c envF) (inputsV : Inputs d envV)
    (execF : Hoare.CoreRules.Symbolic.exec LaserFragment.fn_935.locals keep Hoare.CoreRules.Symbolic.noLengths envF stmtF = .ok (outF,none))
    (execV : Hoare.CoreRules.Symbolic.exec shapeRoot.locals keep Hoare.CoreRules.Symbolic.noLengths envV stmtV = .ok (outV,none)) :
    ∃ t u, Checked lexerS3 a stmtF c .normal [] t ∧ Checked shapeProgram a stmtV d .normal [] u ∧
      Effect LaserFragment.fn_935 c t (fun _ => False) ∧ Effect shapeRoot d u (fun _ => False) ∧
      Stages.StatePair a (.lineTail base) t u ∧ Keeps keep c t ∧ Keeps keep d u ∧
      Hoare.CoreRules.Symbolic.Agrees t.frame t.state outF ∧ Hoare.CoreRules.Symbolic.Agrees u.frame u.state outV := by
  obtain ⟨t,checkedF,frameF,localF,agreeF⟩ := Hoare.CoreRules.Symbolic.exec_sound lexerS3 a stmtF c
    live.shape live.distinct (agrees_of_inputs inputsF) (Hoare.CoreRules.Symbolic.noLengths_sound _ _) execF
  obtain ⟨u,checkedV,frameV,localV,agreeV⟩ := Hoare.CoreRules.Symbolic.exec_sound shapeProgram a stmtV d
    pair.live.shape pair.live.distinct (agrees_of_inputs inputsV) (Hoare.CoreRules.Symbolic.noLengths_sound _ _) execV
  have callersF : t.callers = c.callers := by cases checkedF.segment <;> assumption
  have callersV : u.callers = d.callers := by cases checkedV.segment <;> assumption
  have paramsV : ∀ n ∈ shapeRoot.params.flatMap paramNames, n ∈ keep := by
    have params : shapeRoot.params.flatMap paramNames = LaserFragment.fn_935.params.flatMap paramNames := rfl
    rw [params]; exact keep_params
  have effectF := effect_of_local live frameF callersF (effect_params_of_subset localF keep_params)
  have effectV := effect_of_local pair.live frameV callersV (effect_params_of_subset localV paramsV)
  have keepF : Keeps keep c t := fun name member => by rw [frameF]; exact localF.2.2.2.2.2 name member
  have keepV : Keeps keep d u := fun name member => by rw [frameV]; exact localV.2.2.2.2.2 name member
  have bytes := public_equal_of_effects pair.memory effectF effectV (fun _ impossible => impossible.elim)
  exact ⟨t,u,checkedF,checkedV,effectF,effectV,paired_after pair effectF effectV bytes keepF keepV,keepF,keepV,agreeF,agreeV⟩

theorem pure_named (a : EntryInput) (c d : Config) (stmtF stmtV : Stmt)
    (envF envV outF outV : Hoare.CoreRules.Symbolic.Env)
    (readonly : List Name) (namesKept : ∀ name ∈ Stages.readNames (.lineTail base), name ∈ readonly)
    (paramsF : ∀ name ∈ LaserFragment.fn_935.params.flatMap paramNames, name ∈ readonly)
    (live : LiveFrame LaserFragment.fn_935 c) (pair : Stages.StatePair a (.lineTail base) c d)
    (inputsF : Inputs c envF) (inputsV : Inputs d envV)
    (execF : Hoare.CoreRules.Symbolic.exec LaserFragment.fn_935.locals readonly Hoare.CoreRules.Symbolic.noLengths envF stmtF = .ok (outF,none))
    (execV : Hoare.CoreRules.Symbolic.exec shapeRoot.locals readonly Hoare.CoreRules.Symbolic.noLengths envV stmtV = .ok (outV,none)) :
    ∃ t u, Checked lexerS3 a stmtF c .normal [] t ∧ Checked shapeProgram a stmtV d .normal [] u ∧
      Effect LaserFragment.fn_935 c t (fun _ => False) ∧ Effect shapeRoot d u (fun _ => False) ∧
      Stages.StatePair a (.lineTail base) t u ∧ Keeps readonly c t ∧ Keeps readonly d u ∧
      Hoare.CoreRules.Symbolic.Agrees t.frame t.state outF ∧ Hoare.CoreRules.Symbolic.Agrees u.frame u.state outV := by
  obtain ⟨t,checkedF,frameF,localF,agreeF⟩ := Hoare.CoreRules.Symbolic.exec_sound lexerS3 a stmtF c
    live.shape live.distinct (agrees_of_inputs inputsF) (Hoare.CoreRules.Symbolic.noLengths_sound _ _) execF
  obtain ⟨u,checkedV,frameV,localV,agreeV⟩ := Hoare.CoreRules.Symbolic.exec_sound shapeProgram a stmtV d
    pair.live.shape pair.live.distinct (agrees_of_inputs inputsV) (Hoare.CoreRules.Symbolic.noLengths_sound _ _) execV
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
      exact (keepF name (namesKept name member)).trans ((pair.reads name member).trans (keepV name (namesKept name member)).symm)
    · rw [frameV]; exact pair.bufferDistinct),keepF,keepV,agreeF,agreeV⟩

#print axioms pure_named
#print axioms pure
end S4Shape.V2.RootJoint.StageBlocks
