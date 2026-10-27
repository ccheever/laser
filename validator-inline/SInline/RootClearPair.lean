import SInline.RootFocusStores
import SInline.TrackedRewrite
import SInline.RootPairRead
import SInline.RootPopRouting
import S4Shape.V2.RootJoint.ClearCode

-- @ref LLP 0002.003#118-s4-the-route — one paired attribute-clear store preserves both source stack charge and all shared root reads.
namespace SInline.RootIndentation.Clear
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Indentation S4Shape.V2.RootJoint.Indentation.Clear RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

abbrev code := S4Shape.V2.RootJoint.Indentation.Clear.code
abbrev loop := S4Shape.V2.RootJoint.Indentation.Clear.loop

theorem body_pair (a : EntryInput) (c d : Config) (l : Line) (s : LexState) (count depth i : Nat) (restF restV : List Task)
    (ctx : LineContext a c l s count depth) (stack : IndentStack a c a.scratch count l.pos)
    (held : Inputs c (indentHeld (l.pos-s.base))) (pair : Stages.StatePair a (.afterSnapshot l.header.s.base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (rangeF : Inputs c (clearRangeCode.inputs i count)) (rangeV : Inputs d (JointRange.inputsV clearRangeCode i count))
    (indexF : Inputs c [("j@7724",u64 i)]) (indexV : Inputs d [("j@7724",u64 i)])
    (codesV : Inputs d [("refusal@6753",u32 0),("bad_col@6782",u32 1)]) (inside : i<count)
    (todoF : c.todo = .stmt clearRangeCode.body :: restF) (todoV : d.todo = .stmt code.body :: restV) :
    ∃ t u, Path a c t ∧ RootTrace a inlineRoot (rootWrites a) [] d u ∧
      Stages.StatePair a (.afterSnapshot l.header.s.base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ LineContext a t l s count depth ∧
      IndentStack a t a.scratch count l.pos ∧ Inputs t (indentHeld (l.pos-s.base)) ∧
      Inputs t (clearRangeCode.inputs (i+1) count) ∧ Inputs u (JointRange.inputsV clearRangeCode (i+1) count) ∧
      Inputs u [("refusal@6753",u32 0),("bad_col@6782",u32 1)] ∧ t.todo=restF ∧ u.todo=restV := by
  have envF : Inputs c (clearEnv i) := by
    intro nv member
    simp only [clearEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl
    · exact indexF _ (by simp)
    · exact rangeF _ (by simp [clearRangeCode,RangeCode.inputs])
  have envV : Inputs d (clearEnv i) := by
    intro nv member
    simp only [clearEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl
    · exact indexV _ (by simp)
    · exact rangeV _ (by simp [clearRangeCode,JointRange.inputsV])
  have iBound : i<5793 := by have := stack.2.1; omega
  obtain ⟨t,source,tailF,relF,agreeF⟩ := stores_prefix a c clearRangeCode.body restF ctx.current.2.1 ctx.current.1 todoF
    (agrees_of_inputs envF) (clear_body_exec a c.state i iBound)
  obtain ⟨u,variant,tailV,relV,agreeV⟩ := variant_stores_prefix a d code.body restV liveV ctx.current.1 pair todoV
    (agrees_of_inputs envV) (ExtendReadStores.tracked S4Shape.V2.shapeRoot.locals inlineRoot.locals CallerDeclarations.root _ _ (fun _ _ => .refl _) _ _ _ _ _ _ (body_execV a d.state i iBound))
  have paramsF : ∀ n ∈ LaserFragment.fn_935.params.flatMap paramNames, n ∈ clearProtected := by
    simp [LaserFragment.fn_935,paramNames,clearProtected,tabProtected]
  have paramsV : ∀ n ∈ inlineRoot.params.flatMap paramNames, n ∈ clearProtected := by
    have same : inlineRoot.params.flatMap paramNames = LaserFragment.fn_935.params.flatMap paramNames := rfl
    rw [same]; exact paramsF
  have effectF := store_effect a c t _ ctx.current.2.1 source.callers relF paramsF
    (clear_model_bytes a c.state i (levels_region_properties ctx.current.1).1 iBound)
  have effectV := variant_store_effect a d u _ liveV variant.callers relV paramsV
    (clear_model_bytes a d.state i (levels_region_properties ctx.current.1).1 iBound)
  have pathF := source.path (effectF.weaken (level_range_root a i iBound))
  have pathV := variant.path (effectV.weaken (level_range_root a i iBound))
  have stateInputs := store_inputs relF (current_state_count ctx.current)
    (by simp [clearProtected,tabProtected,LexState.values,LexState.names])
  have afterCtx := ctx.level_move pathF effectF (level_range_contains iBound) stateInputs
    (carry_store_relation relF (by simp [carryNames,clearProtected,tabProtected]))
  have values (j : Nat) (bound : j<count) : levelIndent t a.scratch j = levelIndent c a.scratch j := by
    change (t.state.mem.readLE (a.scratch+BitVec.ofNat 64 (16*j)) 8).toNat = _
    rw [relF.2.2.1]
    exact clear_model_indent a c i j (levels_region_properties ctx.current.1).1 iBound (by have := stack.2.1; omega)
  have afterStack := stack_same_indents stack effectF.2.2.2.2.2.1 values
  have paired : Stages.StatePair a (.afterSnapshot l.header.s.base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) := by
    refine ⟨?_,?_,Projection.root_live u (Split.live_after liveV pathV.effect),variant.callers.trans pair.callers,?_,?_⟩
    · have models : PublicEqual (Public a) {c with state := clearModel a c.state i} {d with state := clearModel a d.state i} :=
        StoreLockstep.store_public_equal (show PublicEqual (Public a) c d from pair.memory) (levelBuffer a) (levelBuffer a) LevelField.attributes.field
          (levelByte a i 8) (.bool false) ⟨"lexer.lsr",275,13,[]⟩ ⟨"lexer.lsr",275,13,[]⟩
      intro addr member
      obtain ⟨bytes,bits⟩ := models addr member
      exact ⟨(congrFun relF.2.2.1 addr).trans (bytes.trans (congrFun relV.2.2.1 addr).symm),
        (congrFun relF.2.2.2.1 addr).trans (bits.trans (congrFun relV.2.2.2.1 addr).symm)⟩
    · intro name member; change t.frame.buffer name=u.frame.buffer name; rw [source.frame,variant.frame]; exact pair.buffers name member
    · intro name member
      change t.frame.read t.state name=(Projection.config S4Shape.V2.shapeRoot.locals.length u).frame.read u.state name
      rw [Projection.named_read S4Shape.V2.shapeRoot inlineRoot u root_original_locals (Split.live_after liveV pathV.effect).shape name
        (RootProjection.stage_names (.afterSnapshot l.header.s.base) name member)]
      have kept : name ∈ clearProtected := by
        simp only [Stages.readNames,Stages.coreNames,Stages.lineNames,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with (((rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl)|(rfl|rfl|rfl|rfl))|(rfl|rfl|rfl)) <;>
          simp [clearProtected,tabProtected,LexState.names]
      rw [source.frame,variant.frame]
      have keptF : c.frame.read t.state name = c.frame.read c.state name := by
        simpa only [source.frame,Frame.read] using relF.2.1.2.2.2.2.2 name kept
      have keptV : d.frame.read u.state name = d.frame.read d.state name := by
        simpa only [variant.frame,Frame.read] using relV.2.1.2.2.2.2.2 name kept
      exact keptF.trans ((RootPairRead.named pair liveV name member).trans keptV.symm)
    · change distinct (u.frame.buffers.map (·.name))=true; rw [variant.frame]; exact pair.bufferDistinct
  have afterRangeF : Inputs t (clearRangeCode.inputs (i+1) count) := by
    intro nv member
    simp only [clearRangeCode,RangeCode.inputs,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl|rfl
    · exact agreeF _ _ (by simp [clearAfterEnv,Symbolic.read,Option.toExcept])
    · have before : Inputs c [("$rangeStart248",u64 0)] := by
        intro nv h; have eq := List.mem_singleton.mp h; subst nv
        exact rangeF _ (by simp [clearRangeCode,RangeCode.inputs])
      exact store_inputs relF before (by simp [clearProtected]) _ (by simp)
    · have before : Inputs c [("$rangeEnd249",u64 count)] := by
        intro nv h; have eq := List.mem_singleton.mp h; subst nv
        exact rangeF _ (by simp [clearRangeCode,RangeCode.inputs])
      exact store_inputs relF before (by simp [clearProtected]) _ (by simp)
  have afterRangeV : Inputs u (JointRange.inputsV clearRangeCode (i+1) count) := by
    intro nv member
    simp only [clearRangeCode,JointRange.inputsV,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl
    · exact agreeV _ _ (by simp [afterV,Symbolic.read,Option.toExcept])
    · have before : Inputs d [("$rangeEnd249",u64 count)] := by
        intro nv h; have eq := List.mem_singleton.mp h; subst nv
        exact rangeV _ (by simp [clearRangeCode,JointRange.inputsV])
      exact store_inputs relV before (by simp [clearProtected]) _ (by simp)
  exact ⟨t,u,pathF,pathV,paired,afterCtx,afterStack,
    store_inputs relF held (by simp [indentHeld,clearProtected]),afterRangeF,afterRangeV,
    store_inputs relV codesV (by simp [clearProtected]),tailF,tailV⟩

#print axioms body_pair
end SInline.RootIndentation.Clear
