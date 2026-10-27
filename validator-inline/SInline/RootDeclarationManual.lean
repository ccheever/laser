import SInline.RootDeclarationCode
import SInline.RootStageBlocksNamed
import SInline.ExtendReadStores
import SInline.StoreEffects
import S4Shape.V2.RootJoint.ManualModel
import S4Shape.V2.EmitSafety
import Validator.Showcase.LexerCore.RootStructural.TokenPreservation

/-! [inferred] Initialized token read-modify-write, with one-slot accounting.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain committed-prefix validity through the actual manual stores.
-/
namespace SInline.RootDeclaration
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.SnapshotCopy.Declaration RootSplit RootSplit.Snapshot RootSplit.Structural
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem manual_pair (a : EntryInput) (c d : Config) (s : LexState) (count paid : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count paid)
    (positive : 0 < s.ntok) (credit : Credit a s.ntok 1)
    (liveV : LiveFrame inlineRoot d)
    (pair : Stages.StatePair a (.lineTail base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d)) :
    ∃ t u, Checked lexerS3 a manualNewline c .normal [] t ∧ Checked inlineProgram a manual d .normal [] u ∧
      Effect LaserFragment.fn_935 c t (TokenRange a s.ntok 1) ∧ Effect inlineRoot d u (TokenRange a s.ntok 1) ∧
      Current a t {s with ntok := s.ntok+1} count ∧ IndentStack a t a.scratch count paid ∧
      Stages.StatePair a (.lineTail base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ Keeps manualKeep c t ∧ Keeps manualKeep d u := by
  have live := current.2.1
  have samePublic : PublicEqual (Public a) c d := pair.memory
  have buffers := current.1
  have tokens := root_tokens buffers
  have hn : a.n ≤ 16777214 := buffers.1.1.1
  have cap : a.tokenCapacity < 9007199254740992 := buffers.1.1.2.2.1
  have inside : s.ntok < a.tokenCapacity := by rcases credit with ⟨h1,h2⟩; omega
  have oldPrefix := current.2.2.2.2.2.1
  let last := readToken c.state.mem a.tokens (s.ntok-1)
  have valid : TokenValid a last := oldPrefix.2.2 (s.ntok-1) (by omega)
  have bounds := newline_column_bounds valid
  have initialized : ∀ off ∈ [0,4,8,12], initializedRange c.state (Simple.tokenAddress a (s.ntok-1) off) 4 = true := by
    intro off member
    have offBound : off ≤ 12 := by simp only [List.mem_cons,List.not_mem_nil,or_false] at member; omega
    apply List.all_eq_true.mpr
    intro j hj
    have jBound := List.mem_range.mp hj
    have address : Simple.tokenAddress a (s.ntok-1) off+BitVec.ofNat 64 j =
        a.tokens+BitVec.ofNat 64 (16*(s.ntok-1)+(off+j)) := by
      rw [Simple.token_address_offset,Simple.token_address_base]
      simp only [BitVec.ofNat_add,BitVec.add_assoc]
    rw [address]
    simpa only [Nat.zero_add] using oldPrefix.2.1 (16*(s.ntok-1)+(off+j)) (by omega)
  have fields := token_field_reads a c.state (s.ntok-1)
  have repr : tokenFields last.start.toNat last.finish.toNat last.line.toNat last.colKind.toNat = last := by
    simp only [tokenFields,BitVec.ofNat_toNat,BitVec.setWidth_eq]
  have run := Snapshot.manual_exec a c.state s.ntok last.start.toNat last.finish.toNat last.line.toNat last.colKind.toNat
    hn positive inside cap valid.1 valid.2.1 valid.2.2.1 last.colKind.isLt valid.2.2.2.2.1
    (by simpa only [newlineColumn] using bounds.2.1) initialized
    (by simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq,last] using fields.1)
    (by simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq,last] using fields.2.1)
    (by simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq,last] using fields.2.2.1)
    (by simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq,last] using fields.2.2.2)
  rw [repr] at run
  have inputs : Inputs c [("s@5117.ntok",u64 s.ntok)] := by
    intro nv hm
    have eq := List.mem_singleton.mp hm
    subst nv
    exact current.2.2.2.2.1 _ (by simp [LexState.values])
  have agree : Symbolic.Agrees c.frame c.state [("s@5117.ntok",u64 s.ntok)] := by
    simpa only [Symbolic.Agrees,Symbolic.read,CoreRules.Symbolic.Agrees,CoreRules.Symbolic.read] using agrees_of_inputs inputs
  obtain ⟨t,checked,frame,rel,agrees⟩ := execReadStores_sound lexerS3 a c (Simple.tokenLookup a)
    (Simple.token_lookup_sound tokens) c live.shape live.distinct agree (storeRelation_refl c manualKeep)
    (Simple.token_lengths tokens) run
  have subset : ∀ name ∈ LaserFragment.fn_935.params.flatMap paramNames, name ∈ manualKeep := by
    simp [LaserFragment.fn_935,paramNames,manualKeep,keep,stateKeep,LexState.names]
  have rel' : StoreRelation c (LaserFragment.fn_935.params.flatMap paramNames) t.frame t.state (manualModel a c.state s.ntok last) := by
    refine ⟨rel.1,?_,rel.2.2⟩
    have localEffect := rel.2.1
    exact ⟨localEffect.1,localEffect.2.1,localEffect.2.2.1,localEffect.2.2.2.1,
      localEffect.2.2.2.2.1,fun name member => localEffect.2.2.2.2.2 name (subset name member)⟩
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have byte := manualModel_effect tokens c.state s.ntok inside (last := last)
  have effect := effect_of_storeRelation live frame callers rel' byte
  have keeps : Keeps manualKeep c t := by
    intro name member
    simpa only [Frame.read,frame] using rel.2.1.2.2.2.2.2 name member
  let modelConfig := {c with state := manualModel a c.state s.ntok last}
  have keptPrefix : TokenPrefix a modelConfig s.ntok := Simple.tokenPrefix_preserved
    (Simple.token_nowrap tokens) inside (by omega) oldPrefix byte
  have newPrefix : TokenPrefix a modelConfig (s.ntok+1) := Simple.tokenPrefix_extend keptPrefix (by omega)
    (manualModel_initialized tokens c.state s.ntok inside)
    (by rw [manualModel_read tokens c.state s.ntok inside]; exact recovered_token_valid hn valid)
  have tokPrefix : TokenPrefix a t (s.ntok+1) := by
    simpa only [TokenPrefix,Initialized,modelConfig,rel.2.2.1,rel.2.2.2.1] using newPrefix
  have ntokRead : t.frame.read t.state "s@5117.ntok" = .ok (u64 (s.ntok+1)) :=
    agrees _ _ (by simp [manualAfter,Symbolic.read,Option.toExcept])
  have afterInputs : Inputs t (({s with ntok := s.ntok+1} : LexState).values "s@5117"++
      [("count@5214",u64 count),("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)]) := by
    intro nv hm
    simp only [LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) | (rfl | rfl | rfl)
    · exact ntokRead
    all_goals
      rw [keeps _ (by simp [manualKeep,keep,stateKeep,LexState.names])]
      exact current.2.2.2.2.1 _ (by simp [LexState.values])
  have tokenEq := S4Shape.V2.RootMemory.token_equal current.1.1.1 samePublic (s.ntok-1) (by omega)
  have fieldsV := token_field_reads a d.state (s.ntok-1)
  have initV : ∀ off ∈ [0,4,8,12], initializedRange d.state (Simple.tokenAddress a (s.ntok-1) off) 4 = true := by
    intro off member
    have fit : off+4 ≤ 16 := by simp only [List.mem_cons,List.not_mem_nil,or_false] at member; omega
    rw [←token_initialized_equal tokens samePublic (by omega : s.ntok-1 < a.tokenCapacity) fit]
    exact initialized off member
  have runV0 := S4Shape.V2.RootJoint.SnapshotCopy.Declaration.manual_exec a d.state s.ntok last.start.toNat last.finish.toNat last.line.toNat last.colKind.toNat
    hn positive inside cap valid.1 valid.2.1 valid.2.2.1 last.colKind.isLt valid.2.2.2.2.1
    (by simpa only [newlineColumn] using bounds.2.1) initV
    (by simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq,←tokenEq,last] using fieldsV.1)
    (by simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq,←tokenEq,last] using fieldsV.2.1)
    (by simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq,←tokenEq,last] using fieldsV.2.2.1)
    (by simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq,←tokenEq,last] using fieldsV.2.2.2)
  rw [repr] at runV0
  have runV := ExtendReadStores.readStores (Simple.tokenLookup a) S4Shape.V2.shapeRoot.locals inlineRoot.locals
    CallerDeclarations.root manualKeep (Simple.tokenLengths a) S4Shape.V2.RootJoint.SnapshotCopy.Declaration.manualCode _ _ none runV0
  have vTokens : S4Shape.V2.EmitProof.VTokens a d := ⟨(by rw [S4Shape.V2.input_contract_eq]; exact contract_of_public (RootPhysical.root_source buffers) samePublic),
    (pair.buffers "toks" (by simp)).symm.trans tokens.2⟩
  have inputsV : Inputs d [("s@5117.ntok",u64 s.ntok)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact (Projection.named_read S4Shape.V2.shapeRoot inlineRoot d root_original_locals liveV.shape "s@5117.ntok" (by decide +kernel)).symm.trans
      ((pair.reads "s@5117.ntok" (by simp [Stages.readNames,Stages.coreNames])).symm.trans
        (inputs ("s@5117.ntok",u64 s.ntok) (by simp)))
  have agreeV : Symbolic.Agrees d.frame d.state [("s@5117.ntok",u64 s.ntok)] := by
    simpa only [Symbolic.Agrees,Symbolic.read,CoreRules.Symbolic.Agrees,CoreRules.Symbolic.read] using agrees_of_inputs inputsV
  have oldLookup := S4Shape.V2.EmitProof.token_lookup_v vTokens
  have lookupV : StoreLookupSound inlineProgram a d.frame (Simple.tokenLookup a) :=
    ⟨oldLookup.address,oldLookup.allowed,oldLookup.immutable⟩
  obtain ⟨u,checkedV,frameV,relV,agreesV⟩ := execReadStores_sound inlineProgram a d (Simple.tokenLookup a)
    lookupV d liveV.shape liveV.distinct agreeV (storeRelation_refl d manualKeep)
    (S4Shape.V2.EmitProof.token_lengths_v vTokens) runV
  have paramsV : ∀ name ∈ inlineRoot.params.flatMap paramNames, name ∈ manualKeep := by
    have same : inlineRoot.params.flatMap paramNames = LaserFragment.fn_935.params.flatMap paramNames := rfl
    rw [same]; exact subset
  have relV' : StoreRelation d (inlineRoot.params.flatMap paramNames) u.frame u.state (manualModel a d.state s.ntok last) := by
    have h := relV.2.1
    exact ⟨relV.1,⟨h.1,h.2.1,h.2.2.1,h.2.2.2.1,h.2.2.2.2.1,fun n hn => h.2.2.2.2.2 n (paramsV n hn)⟩,relV.2.2⟩
  have callersV : u.callers = d.callers := by cases checkedV.segment <;> assumption
  have effectV : Effect inlineRoot d u (TokenRange a s.ntok 1) := StoreEffects.effect liveV callersV relV
    (manualModel_effect tokens d.state s.ntok inside (last := last)) (fun name member _ => paramsV name member)
  have keepsV : Keeps manualKeep d u := fun name member => by
    simpa only [Frame.read,frameV] using relV.2.1.2.2.2.2.2 name member
  have ntokReadV : u.frame.read u.state "s@5117.ntok" = .ok (u64 (s.ntok+1)) :=
    agreesV _ _ (by simp [manualOut,Snapshot.manualAfter,manualNames,Symbolic.read,Option.toExcept])
  have bytes : PublicEqual (Public a) t u := by
    have models := manual_models_equal samePublic s.ntok last
    intro addr member
    obtain ⟨memory,initialized⟩ := models addr member
    exact ⟨(congrFun rel.2.2.1 addr).trans (memory.trans (congrFun relV.2.2.1 addr).symm),
      (congrFun rel.2.2.2.1 addr).trans (initialized.trans (congrFun relV.2.2.2.1 addr).symm)⟩
  have paired : Stages.StatePair a (.lineTail base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) := by
    refine ⟨bytes,?_,Projection.root_live u (Split.live_after liveV effectV),callersV.trans pair.callers,?_,?_⟩
    · intro name member
      change t.frame.buffer name = u.frame.buffer name
      rw [frame,frameV]; exact pair.buffers name member
    · intro name member
      have declared := RootProjection.stage_names (.lineTail base) name member
      have beforeRead := Projection.named_read S4Shape.V2.shapeRoot inlineRoot d root_original_locals liveV.shape name declared
      have afterRead := Projection.named_read S4Shape.V2.shapeRoot inlineRoot u root_original_locals (Split.live_after liveV effectV).shape name declared
      by_cases same : name = "s@5117.ntok"
      · subst name; exact ntokRead.trans (afterRead.trans ntokReadV).symm
      · have kept : name ∈ manualKeep := List.mem_filter.mpr ⟨StageBlocks.line_names name member,by simpa using same⟩
        exact (keeps name kept).trans ((pair.reads name member).trans (beforeRead.trans ((keepsV name kept).symm.trans afterRead.symm)))
    · change distinct (u.frame.buffers.map (·.name)) = true
      rw [frameV]; exact pair.bufferDistinct
  have checkedV' : Checked inlineProgram a manual d .normal [] u := by
    simpa only [manual,S4Shape.V2.RootJoint.SnapshotCopy.Declaration.manual_code,Hoare.Symbolic.exitOf,Hoare.Symbolic.valuesOf] using checkedV
  refine ⟨t,u,?_,checkedV',effect,effectV,?_,stack_after_token buffers effect tokPrefix.1 stack,paired,keeps,keepsV⟩
  · rw [Snapshot.manual_code]
    exact checked
  · exact ⟨root_buffers_after buffers effect.1 effect.2.2.2.2.2.1 checked.immutable,
      Split.live_after live effect,callers.trans current.2.2.1,⟨tokPrefix.1,current.2.2.2.1.2⟩,
      afterInputs,tokPrefix,refusalPrefix_after_token buffers effect tokPrefix.1 current.2.2.2.2.2.2⟩

#print axioms manual_pair
end SInline.RootDeclaration
