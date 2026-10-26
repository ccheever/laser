import S4Shape.V2.RootMemory.CopySourceCode

-- @ref LLP 0002.003#118-s4-the-route — actual paired saved-to-live copy iteration, including initialized reads, both stores and the range increment.
namespace S4Shape.V2.RootMemory.CopyReplay
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open RootSplit RootSplit.Recovery RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem params_relation {c t : Config} {fn : Function} {model : State} (rel : StoreRelation c keep t.frame t.state model)
    (subset : ∀ name ∈ fn.params.flatMap paramNames, name ∈ keep) :
    StoreRelation c (fn.params.flatMap paramNames) t.frame t.state model := by
  have h := rel.2.1
  exact ⟨rel.1,⟨h.1,h.2.1,h.2.2.1,h.2.2.2.1,h.2.2.2.2.1,
    fun name member => h.2.2.2.2.2 name (subset name member)⟩,rel.2.2⟩

theorem variant_lengths (buffers : RootBuffers a c) (pair : Stages.StatePair a stage c d) :
    ∀ name, Sound (Recovery.lengths name) (Showcase.FragmentV1.eval d.frame d.state (.len name)) := by
  intro name value run
  unfold Recovery.lengths at run
  split at run
  next good =>
    rcases good with rfl | rfl
    all_goals
      cases run
      unfold Showcase.FragmentV1.eval
      rw [←pair.buffers _ (by simp)]
      exact (lengths_sound buffers _) _ rfl
  next other =>
    split at run
    next eq =>
      subst name
      cases run
      unfold Showcase.FragmentV1.eval
      rw [←pair.buffers _ (by simp)]
      exact (lengths_sound buffers _) _ rfl
    next => contradiction

theorem replay (a : EntryInput) (c d : Config) (i count : Nat)
    (live : LiveFrame LaserFragment.fn_935 c) (buffers : RootBuffers a c)
    (pair : Stages.StatePair a (.recovery base) c d)
    (saved : LevelPrefix c (savedBase a) count) (inside : i < count) (cap : count ≤ 5793)
    (envF envV : Symbolic.Env) (inputsF : Inputs c envF) (inputsV : Inputs d envV)
    (hjF : Symbolic.read envF "j@8094" = .ok (u64 i))
    (hiF : Symbolic.read envF "$rangeCursor274" = .ok (u64 i))
    (hjV : Symbolic.read envV "j@8094" = .ok (u64 i))
    (hiV : Symbolic.read envV "$rangeCursor274" = .ok (u64 i)) :
    ∃ t u, Checked lexerS3 a copyBody c .normal [] t ∧ Checked shapeProgram a CopyCode.body d .normal [] u ∧
      Effect LaserFragment.fn_935 c t (slotWrites a i) ∧ Effect shapeRoot d u (slotWrites a i) ∧
      Stages.StatePair a (.recovery base) t u ∧ Keeps keep c t ∧ Keeps keep d u ∧
      StoreRelation c keep t.frame t.state (copyModel a c.state i) ∧
      StoreRelation d keep u.frame u.state (copyModel a d.state i) ∧
      Symbolic.Agrees t.frame t.state (attributeEnv a c.state i (indentEnv a c.state i envF)) ∧
      Symbolic.Agrees u.frame u.state (CopyCode.tailEnv a d.state i (CopyCode.indentEnv a d.state i envV)) := by
  have index : i < 5793 := by omega
  have initIndentF := (saved_read_initialized saved inside).1
  have initAttributeF := saved_attribute_initialized buffers saved inside cap
  have initIndentV : initializedRange d.state (address a .saved i 0) 8 = true :=
    (RecordByteLockstep.initialized buffers pair.memory .saved i 0 8 index (by decide +kernel)).symm.trans initIndentF
  have initAttributeV : initializedRange (copyWriteIndent a d.state i) (address a .saved i 8) 1 = true :=
    (RecordByteLockstep.initialized buffers (CopyModelLockstep.indent buffers pair.memory index)
      .saved i 8 1 index (by decide +kernel)).symm.trans initAttributeF
  have execF := CopySourceCode.body_exec a c.state i envF index hjF hiF initIndentF initAttributeF
  have execV := CopyCode.body_exec a d.state i envV index hjV hiV initIndentV initAttributeV
  obtain ⟨t,checkedF,frameF,relF,agreeF⟩ := execMemory_sound lexerS3 a c (lookup a)
    (lookup_sound buffers) c live.shape live.distinct (agrees_hoare inputsF)
    (storeRelation_refl c keep) (lengths_sound buffers) execF
  obtain ⟨u,checkedV,frameV,relV,agreeV⟩ := execMemory_sound shapeProgram a d (lookup a)
    (RecordMemoryLockstep.variant_lookup buffers pair) d pair.live.shape pair.live.distinct (agrees_hoare inputsV)
    (storeRelation_refl d keep) (variant_lengths buffers pair) execV
  have paramsV : ∀ name ∈ shapeRoot.params.flatMap paramNames, name ∈ keep := by
    have same : shapeRoot.params.flatMap paramNames = LaserFragment.fn_935.params.flatMap paramNames := rfl
    rw [same]
    exact keep_params
  have callersF : t.callers = c.callers := by cases checkedF.segment <;> assumption
  have callersV : u.callers = d.callers := by cases checkedV.segment <;> assumption
  have effectF := Recovery.effect_of_model live callersF (params_relation relF keep_params) (copy_bytes buffers index c.state)
  have effectV := Recovery.effect_of_model pair.live callersV (params_relation relV paramsV) (copy_bytes buffers index d.state)
  have keptF : Keeps keep c t := by
    intro name member
    simpa only [Frame.read,frameF] using relF.2.1.2.2.2.2.2 name member
  have keptV : Keeps keep d u := by
    intro name member
    simpa only [Frame.read,frameV] using relV.2.1.2.2.2.2.2 name member
  have bytes : PublicEqual (Public a) t u := by
    have models := CopyModelLockstep.iteration buffers pair.memory index
    intro addr member
    obtain ⟨memory,initialized⟩ := models addr member
    exact ⟨(congrFun relF.2.2.1 addr).trans (memory.trans (congrFun relV.2.2.1 addr).symm),
      (congrFun relF.2.2.2.1 addr).trans (initialized.trans (congrFun relV.2.2.2.1 addr).symm)⟩
  exact ⟨t,u,checkedF,checkedV,effectF,effectV,
    AttributeStep.paired_after pair _ effectF effectV bytes keptF keptV,keptF,keptV,relF,relV,agreeF,agreeV⟩

#print axioms replay
end S4Shape.V2.RootMemory.CopyReplay
