import SInline.RootStageBlocks
import SInline.ExtendReadStores
import S4Shape.V2.RootMemory.AttributeStep

-- @ref LLP 0002.003#118-s4-the-route — run the unchanged attribute-store certificate under the actual inline frame and preserve the existing recovery relation.
namespace SInline.RootAttributeStep
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape S4Shape.V2.RootMemory RootSplit RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
export RootStageBlocks (pure)
theorem replay (a : EntryInput) (c d : Config) (i count : Nat)
    (live : LiveFrame LaserFragment.fn_935 c) (buffers : RootBuffers a c)
    (liveV : LiveFrame inlineRoot d)
    (pair : Stages.StatePair a (.recovery base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d)) (inside : i < count) (cap : count ≤ 5793)
    (inputsF : Inputs c (("j@8550",u64 i)::Structural.headerEnv i count))
    (inputsV : Inputs d (("j@8550",u64 i)::AttributeCode.headerEnv i count)) :
    ∃ t u, Checked lexerS3 a attrBody c .normal [] t ∧ Checked inlineProgram a AttributeCode.body d .normal [] u ∧
      Effect LaserFragment.fn_935 c t (AttrWrites a) ∧ Effect inlineRoot d u (AttrWrites a) ∧
      Stages.StatePair a (.recovery base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ Keeps keep c t ∧ Keeps keep d u ∧
      Inputs t (Structural.headerEnv (i+1) count) ∧ Inputs u (AttributeCode.headerEnv (i+1) count) := by
  let envF := ("j@8550",u64 i)::Structural.headerEnv i count
  let envV := ("j@8550",u64 i)::AttributeCode.headerEnv i count
  have execF := attr_body_exec a c.state i envF (by omega) rfl
    (by simp [envF,Structural.headerEnv,Structural.sym_read_cons])
  have certV := AttributeCode.body_exec a d.state i envV (by omega) rfl
    (by simp [envV,AttributeCode.headerEnv,Structural.sym_read_cons])
  have execV := ExtendReadStores.tracked S4Shape.V2.shapeRoot.locals inlineRoot.locals CallerDeclarations.root
    _ _ (fun _ _ => .refl _) keep levelLengths AttributeCode.body _ _ none certV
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
  have original := AttributeMemory.variant_lookup_sound buffers levelV
  have lookupV : StoreLookupSound inlineProgram a d.frame (attrLookup a) :=
    ⟨original.address,original.allowed,original.immutable⟩
  obtain ⟨u,checkedV,frameV,relV,agreeV⟩ := execStores_sound inlineProgram a d (attrLookup a)
    lookupV d liveV.shape liveV.distinct
    (agrees_of_inputs inputsV) (storeRelation_refl d keep) lengthsV execV
  have relF' : StoreRelation c (LaserFragment.fn_935.params.flatMap paramNames) t.frame t.state
      (storedState c.state (levelBuffer a) attrField (levelAddress a i 8) (.bool false) ⟨"lexer.lsr",311,11,[]⟩) :=
    by
      have h := relF.2.1
      exact ⟨relF.1,⟨h.1,h.2.1,h.2.2.1,h.2.2.2.1,h.2.2.2.2.1,
        fun n hn => h.2.2.2.2.2 n (keep_params n hn)⟩,relF.2.2⟩
  have paramsV : ∀ n ∈ inlineRoot.params.flatMap paramNames, n ∈ keep := by
    have params : inlineRoot.params.flatMap paramNames = LaserFragment.fn_935.params.flatMap paramNames := rfl
    rw [params]
    exact keep_params
  have relV' : StoreRelation d (inlineRoot.params.flatMap paramNames) u.frame u.state
      (storedState d.state (levelBuffer a) attrField (levelAddress a i 8) (.bool false) ⟨"lexer.lsr",311,11,[]⟩) :=
    by
      have h := relV.2.1
      exact ⟨relV.1,⟨h.1,h.2.1,h.2.2.1,h.2.2.2.1,h.2.2.2.2.1,
        fun n hn => h.2.2.2.2.2 n (paramsV n hn)⟩,relV.2.2⟩
  have callersF : t.callers = c.callers := by cases checkedF.segment <;> assumption
  have callersV : u.callers = d.callers := by cases checkedV.segment <;> assumption
  have effectF := Recovery.effect_of_model live callersF relF'
    (attr_byteEffect a c.state i (by omega) (level_nowrap buffers) ⟨"lexer.lsr",311,11,[]⟩)
  have effectV := Recovery.effect_of_model liveV callersV relV'
    (attr_byteEffect a d.state i (by omega) (level_nowrap buffers) ⟨"lexer.lsr",311,11,[]⟩)
  have keepF : Keeps keep c t := by
    intro name member
    simpa only [Frame.read,frameF] using relF.2.1.2.2.2.2.2 name member
  have keepV : Keeps keep d u := by
    intro name member
    simpa only [Frame.read,frameV] using relV.2.1.2.2.2.2.2 name member
  have bytes : PublicEqual (Public a) t u := by
    have models := StoreLockstep.store_public_equal (show PublicEqual (Public a) c d from pair.memory) (levelBuffer a) (levelBuffer a)
      attrField (levelAddress a i 8) (.bool false) ⟨"lexer.lsr",311,11,[]⟩ ⟨"lexer.lsr",311,11,[]⟩
    intro addr member
    obtain ⟨memory,initialized⟩ := models addr member
    exact ⟨(congrFun relF.2.2.1 addr).trans (memory.trans (congrFun relV.2.2.1 addr).symm),
      (congrFun relF.2.2.2.1 addr).trans (initialized.trans (congrFun relV.2.2.2.1 addr).symm)⟩
  refine ⟨t,u,checkedF,checkedV,effectF,effectV,RootStageBlocks.paired_after pair liveV effectF effectV bytes keepF keepV,keepF,keepV,?_,?_⟩
  · apply inputs_of_agrees agreeF
    simp [Structural.bodyEnv,envF,Structural.headerEnv,Symbolic.read,Hoare.CoreRules.Symbolic.read,Option.toExcept]
  · apply inputs_of_agrees agreeV
    simp [AttributeCode.bodyEnv,envV,AttributeCode.headerEnv,Symbolic.read,Hoare.CoreRules.Symbolic.read,Option.toExcept]

#print axioms replay
end SInline.RootAttributeStep
