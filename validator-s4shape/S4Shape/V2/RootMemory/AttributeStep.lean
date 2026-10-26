import S4Shape.V2.RootMemory.AttributeCode

-- @ref LLP 0002.003#118-s4-the-route — pair the frozen and literal checked attribute stores with exact models and complete effects.
namespace S4Shape.V2.RootMemory.AttributeStep
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open RootSplit RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem pair_todo (h : Stages.StatePair a stage c d) (tasksF tasksV : List Task) :
    Stages.StatePair a stage {c with todo := tasksF} {d with todo := tasksV} :=
  ⟨h.memory,h.buffers,Split.live_todo h.live _,h.callers,h.reads,h.bufferDistinct⟩

theorem recovery_names : ∀ name ∈ Stages.readNames (.recovery base), name ∈ keep := by
  intro name member
  simp only [Stages.readNames,Stages.coreNames,Stages.lineNames,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with (((rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) |
    (rfl | rfl | rfl | rfl)) | (rfl | rfl | rfl | rfl)) <;> simp [keep]

theorem paired_after (pair : Stages.StatePair a (.recovery base) c d)
    (allowed : Addr → Prop)
    (effectF : Effect LaserFragment.fn_935 c t allowed) (effectV : Effect shapeRoot d u allowed)
    (bytes : PublicEqual (Public a) t u)
    (keptF : Keeps keep c t) (keptV : Keeps keep d u) : Stages.StatePair a (.recovery base) t u := by
  refine ⟨bytes,?_,Split.live_after pair.live effectV,effectV.2.1.trans pair.callers,?_,?_⟩
  · intro name member
    rw [effectF.1,effectV.1]
    exact pair.buffers name member
  · intro name member
    exact (keptF name (recovery_names name member)).trans
      ((pair.reads name member).trans (keptV name (recovery_names name member)).symm)
  · rw [effectV.1]
    exact pair.bufferDistinct

theorem pure (a : EntryInput) (c d : Config) (stmtF stmtV : Stmt)
    (envF envV outF outV : Symbolic.Env)
    (live : LiveFrame LaserFragment.fn_935 c) (pair : Stages.StatePair a (.recovery base) c d)
    (inputsF : Inputs c envF) (inputsV : Inputs d envV)
    (execF : Hoare.CoreRules.Symbolic.exec LaserFragment.fn_935.locals keep Hoare.CoreRules.Symbolic.noLengths envF stmtF = .ok (outF,none))
    (execV : Hoare.CoreRules.Symbolic.exec shapeRoot.locals keep Hoare.CoreRules.Symbolic.noLengths envV stmtV = .ok (outV,none)) :
    ∃ t u, Checked lexerS3 a stmtF c .normal [] t ∧ Checked shapeProgram a stmtV d .normal [] u ∧
      Effect LaserFragment.fn_935 c t (fun _ => False) ∧ Effect shapeRoot d u (fun _ => False) ∧
      Stages.StatePair a (.recovery base) t u ∧ Keeps keep c t ∧ Keeps keep d u ∧
      Hoare.CoreRules.Symbolic.Agrees t.frame t.state outF ∧ Hoare.CoreRules.Symbolic.Agrees u.frame u.state outV := by
  obtain ⟨t,checkedF,frameF,localF,agreeF⟩ := Hoare.CoreRules.Symbolic.exec_sound lexerS3 a stmtF c
    live.shape live.distinct (agrees_of_inputs inputsF) (Hoare.CoreRules.Symbolic.noLengths_sound _ _) execF
  obtain ⟨u,checkedV,frameV,localV,agreeV⟩ := Hoare.CoreRules.Symbolic.exec_sound shapeProgram a stmtV d
    pair.live.shape pair.live.distinct (agrees_of_inputs inputsV) (Hoare.CoreRules.Symbolic.noLengths_sound _ _) execV
  have callersF : t.callers = c.callers := by cases checkedF.segment <;> assumption
  have callersV : u.callers = d.callers := by cases checkedV.segment <;> assumption
  have paramsV : ∀ n ∈ shapeRoot.params.flatMap paramNames, n ∈ keep := by
    have params : shapeRoot.params.flatMap paramNames = LaserFragment.fn_935.params.flatMap paramNames := rfl
    rw [params]
    exact keep_params
  have effectF := effect_of_local live frameF callersF (effect_params_of_subset localF keep_params)
  have effectV := effect_of_local pair.live frameV callersV (effect_params_of_subset localV paramsV)
  have keepF : Keeps keep c t := fun name member => by rw [frameF]; exact localF.2.2.2.2.2 name member
  have keepV : Keeps keep d u := fun name member => by rw [frameV]; exact localV.2.2.2.2.2 name member
  have bytes := public_equal_of_effects pair.memory effectF effectV (fun _ impossible => impossible.elim)
  exact ⟨t,u,checkedF,checkedV,effectF,effectV,paired_after pair _ effectF effectV bytes keepF keepV,
    keepF,keepV,agreeF,agreeV⟩

theorem replay (a : EntryInput) (c d : Config) (i count : Nat)
    (live : LiveFrame LaserFragment.fn_935 c) (buffers : RootBuffers a c)
    (pair : Stages.StatePair a (.recovery base) c d) (inside : i < count) (cap : count ≤ 5793)
    (inputsF : Inputs c (("j@8550",u64 i)::Structural.headerEnv i count))
    (inputsV : Inputs d (("j@8550",u64 i)::AttributeCode.headerEnv i count)) :
    ∃ t u, Checked lexerS3 a attrBody c .normal [] t ∧ Checked shapeProgram a AttributeCode.body d .normal [] u ∧
      Effect LaserFragment.fn_935 c t (AttrWrites a) ∧ Effect shapeRoot d u (AttrWrites a) ∧
      Stages.StatePair a (.recovery base) t u ∧ Keeps keep c t ∧ Keeps keep d u ∧
      Inputs t (Structural.headerEnv (i+1) count) ∧ Inputs u (AttributeCode.headerEnv (i+1) count) := by
  let envF := ("j@8550",u64 i)::Structural.headerEnv i count
  let envV := ("j@8550",u64 i)::AttributeCode.headerEnv i count
  have execF := attr_body_exec a c.state i envF (by omega) rfl
    (by simp [envF,Structural.headerEnv,Structural.sym_read_cons])
  have execV := AttributeCode.body_exec a d.state i envV (by omega) rfl
    (by simp [envV,AttributeCode.headerEnv,Structural.sym_read_cons])
  have levelV : d.frame.buffer "levels" = .ok (levelBuffer a) :=
    (pair.buffers "levels" (by simp)).symm.trans (level_buffer buffers)
  have lengthsV : ∀ name, Sound (levelLengths name) (Showcase.FragmentV1.eval d.frame d.state (.len name)) := by
    intro name v supplied
    unfold levelLengths at supplied
    split at supplied
    next equal =>
      subst name
      cases supplied
      simp [Showcase.FragmentV1.eval,levelV,levelBuffer,u64,Bind.bind,Except.bind,Pure.pure,Except.pure]
    next => contradiction
  obtain ⟨t,checkedF,frameF,relF,agreeF⟩ := execStores_sound lexerS3 a c (attrLookup a)
    (attr_lookup_sound buffers) c live.shape live.distinct (agrees_of_inputs inputsF)
    (storeRelation_refl c keep) (level_lengths buffers) execF
  obtain ⟨u,checkedV,frameV,relV,agreeV⟩ := execStores_sound shapeProgram a d (attrLookup a)
    (AttributeMemory.variant_lookup_sound buffers levelV) d pair.live.shape pair.live.distinct
    (agrees_of_inputs inputsV) (storeRelation_refl d keep) lengthsV execV
  have relF' : StoreRelation c (LaserFragment.fn_935.params.flatMap paramNames) t.frame t.state
      (storedState c.state (levelBuffer a) attrField (levelAddress a i 8) (.bool false) ⟨"lexer.lsr",311,11,[]⟩) :=
    by
      have h := relF.2.1
      exact ⟨relF.1,⟨h.1,h.2.1,h.2.2.1,h.2.2.2.1,h.2.2.2.2.1,
        fun n hn => h.2.2.2.2.2 n (keep_params n hn)⟩,relF.2.2⟩
  have paramsV : ∀ n ∈ shapeRoot.params.flatMap paramNames, n ∈ keep := by
    have params : shapeRoot.params.flatMap paramNames = LaserFragment.fn_935.params.flatMap paramNames := rfl
    rw [params]
    exact keep_params
  have relV' : StoreRelation d (shapeRoot.params.flatMap paramNames) u.frame u.state
      (storedState d.state (levelBuffer a) attrField (levelAddress a i 8) (.bool false) ⟨"lexer.lsr",311,11,[]⟩) :=
    by
      have h := relV.2.1
      exact ⟨relV.1,⟨h.1,h.2.1,h.2.2.1,h.2.2.2.1,h.2.2.2.2.1,
        fun n hn => h.2.2.2.2.2 n (paramsV n hn)⟩,relV.2.2⟩
  have callersF : t.callers = c.callers := by cases checkedF.segment <;> assumption
  have callersV : u.callers = d.callers := by cases checkedV.segment <;> assumption
  have effectF := Recovery.effect_of_model live callersF relF'
    (attr_byteEffect a c.state i (by omega) (level_nowrap buffers) ⟨"lexer.lsr",311,11,[]⟩)
  have effectV := Recovery.effect_of_model pair.live callersV relV'
    (attr_byteEffect a d.state i (by omega) (level_nowrap buffers) ⟨"lexer.lsr",311,11,[]⟩)
  have keepF : Keeps keep c t := by
    intro name member
    simpa only [Frame.read,frameF] using relF.2.1.2.2.2.2.2 name member
  have keepV : Keeps keep d u := by
    intro name member
    simpa only [Frame.read,frameV] using relV.2.1.2.2.2.2.2 name member
  have bytes : PublicEqual (Public a) t u := by
    have models := StoreLockstep.store_public_equal pair.memory (levelBuffer a) (levelBuffer a)
      attrField (levelAddress a i 8) (.bool false) ⟨"lexer.lsr",311,11,[]⟩ ⟨"lexer.lsr",311,11,[]⟩
    intro addr member
    obtain ⟨memory,initialized⟩ := models addr member
    exact ⟨(congrFun relF.2.2.1 addr).trans (memory.trans (congrFun relV.2.2.1 addr).symm),
      (congrFun relF.2.2.2.1 addr).trans (initialized.trans (congrFun relV.2.2.2.1 addr).symm)⟩
  refine ⟨t,u,checkedF,checkedV,effectF,effectV,paired_after pair _ effectF effectV bytes keepF keepV,keepF,keepV,?_,?_⟩
  · apply inputs_of_agrees agreeF
    simp [Structural.bodyEnv,envF,Structural.headerEnv,Symbolic.read,Hoare.CoreRules.Symbolic.read,Option.toExcept]
  · apply inputs_of_agrees agreeV
    simp [AttributeCode.bodyEnv,envV,AttributeCode.headerEnv,Symbolic.read,Hoare.CoreRules.Symbolic.read,Option.toExcept]

#print axioms replay
end S4Shape.V2.RootMemory.AttributeStep
