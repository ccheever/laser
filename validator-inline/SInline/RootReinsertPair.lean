import SInline.RootFocusStores
import SInline.TrackedRewrite
import SInline.RootPairRead
import SInline.RootPopRouting
import S4Shape.V2.RootJoint.ReinsertCode

-- @ref LLP 0002.003#118-s4-the-route — one replacement-charge proof supports the paired initialized reinsertion stores.
namespace SInline.RootIndentation.Pop
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Indentation S4Shape.V2.RootJoint.Indentation.Pop RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem reinsert_model_equal (same : PublicEqual (Public a) c d) (count indent : Nat) :
    PublicEqual (Public a) {c with state := reinsertModel a c.state count indent} {d with state := reinsertModel a d.state count indent} := by
  have first := StoreLockstep.store_public_equal same (levelBuffer a) (levelBuffer a) LevelField.indent.field
    (levelByte a count 0) (u64 indent) ⟨"lexer.lsr",267,11,[]⟩ ⟨"lexer.lsr",267,11,[]⟩
  exact StoreLockstep.store_public_equal first (levelBuffer a) (levelBuffer a) LevelField.attributes.field
    (levelByte a count 8) (.bool true) ⟨"lexer.lsr",268,11,[]⟩ ⟨"lexer.lsr",268,11,[]⟩

theorem reinsert_pair (a : EntryInput) (c d : Config) (l : Line) (s : LexState) (count depth : Nat)
    (ctx : LineContext a c l s count depth) (oldStack : IndentStack a c a.scratch (count+1) s.base)
    (positive : 1 ≤ count) (larger : levelIndent c a.scratch (count-1) < l.pos-s.base)
    (smaller : l.pos-s.base < levelIndent c a.scratch count)
    (held : Inputs c (indentHeld (l.pos-s.base)))
    (pair : Stages.StatePair a (.afterSnapshot l.header.s.base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (codesV : Inputs d [("refusal@6753",u32 0),("bad_col@6782",u32 1)])
    (todoF : c.todo = .stmt reinsertBranch :: afterIndentTasks (marker l.header.s.base a.n))
    (todoV : d.todo = .stmt reinsertV :: afterIndentTasksV (RootCode.marker l.header.s.base a.n)) :
    ∃ t u, Path a c t ∧ RootTrace a inlineRoot (rootWrites a) [] d u ∧
      Stages.StatePair a (.afterSnapshot l.header.s.base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ LineContext a t l s (count+1) depth ∧
      IndentStack a t a.scratch (count+1) l.pos ∧ Inputs t (indentHeld (l.pos-s.base)) ∧
      Inputs u [("refusal@6753",u32 0),("bad_col@6782",u32 1)] ∧
      t.todo = afterIndentTasks (marker l.header.s.base a.n) ∧
      u.todo = afterIndentTasksV (RootCode.marker l.header.s.base a.n) := by
  have envInputs : Inputs c (reinsertEnv count (l.pos-s.base)) := by
    intro nv member
    simp only [reinsertEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl
    · exact ctx.current.2.2.2.2.1 _ (by simp)
    · exact held _ (by simp [indentHeld])
  have targetInputs : Inputs d (reinsertEnv count (l.pos-s.base)) := by
    intro nv member
    have name : nv.1 ∈ Stages.readNames (.afterSnapshot l.header.s.base) := by
      simp only [reinsertEnv,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl|rfl <;> simp [Stages.readNames,Stages.coreNames]
    rw [←RootPairRead.named pair liveV nv.1 name]; exact envInputs nv member
  have inside : count < 5793 := by have := oldStack.2.1; omega
  obtain ⟨t,source,tailF,relF,agreeF⟩ := stores_prefix a c reinsertBranch
    (afterIndentTasks (marker l.header.s.base a.n)) ctx.current.2.1 ctx.current.1 todoF (agrees_of_inputs envInputs)
    (reinsert_stores_exec a c.state count (l.pos-s.base) inside)
  obtain ⟨u,variant,tailV,relV,agreeV⟩ := variant_stores_prefix a d reinsertV
    (afterIndentTasksV (RootCode.marker l.header.s.base a.n)) liveV ctx.current.1 pair todoV (agrees_of_inputs targetInputs)
    (TrackedRewrite.stores RootCode.rewrite (CodeContext.inline_homomorphic _) S4Shape.V2.shapeRoot.locals inlineRoot.locals CallerDeclarations.root _ _ _ _ _ _ _ (reinsert_execV a d.state count (l.pos-s.base) inside))
  have params : ∀ name ∈ LaserFragment.fn_935.params.flatMap paramNames, name ∈ reinsertProtected := by
    simp [LaserFragment.fn_935,paramNames,reinsertProtected,routeProtected,admitProtected,tabProtected]
  have paramsV : ∀ name ∈ inlineRoot.params.flatMap paramNames, name ∈ reinsertProtected := by
    have same : inlineRoot.params.flatMap paramNames = LaserFragment.fn_935.params.flatMap paramNames := rfl
    rw [same]; exact params
  have effectF := store_effect a c t _ ctx.current.2.1 source.callers relF params
    (reinsert_model_bytes a c.state count (l.pos-s.base) (levels_region_properties ctx.current.1).1 inside)
  have effectV := variant_store_effect a d u _ liveV variant.callers relV paramsV
    (reinsert_model_bytes a d.state count (l.pos-s.base) (levels_region_properties ctx.current.1).1 inside)
  have pathF := source.path (effectF.weaken (level_range_root a count inside))
  have pathV := variant.path (effectV.weaken (level_range_root a count inside))
  have stateInputs := store_inputs relF ctx.current.2.2.2.2.1.append.1
    (by simp [LexState.values,reinsertProtected,routeProtected,admitProtected,tabProtected])
  have countInput : Inputs t [("count@5214",u64 (count+1))] := by
    apply inputs_of_agrees agreeF
    simp [reinsertAfterEnv,Symbolic.read,Option.toExcept]
  have afterCtx := ctx.level_move pathF effectF (level_range_contains inside) (stateInputs.join countInput)
    (carry_store_relation relF (by simp [carryNames,reinsertProtected,routeProtected,admitProtected,tabProtected]))
  have basePos : s.base ≤ l.pos := by rw [ctx.base]; exact ctx.facts.2.2.1
  have posBound : l.pos ≤ a.n := by
    have := ctx.facts.2.2.2.1; have := ctx.facts.2.2.2.2.1; have := ctx.facts.2.2.2.2.2.1; omega
  have maxInput : a.n ≤ 16777214 := ctx.current.1.1.1.1
  have indexEq : count+1-2=count-1 := by omega
  have modelStack := put_level_reinsert a c (count+1) s.base l.pos ⟨"lexer.lsr",267,11,[]⟩ oldStack (by omega) basePos posBound
    (by rw [indexEq]; exact larger) (by simpa only [Nat.add_sub_cancel] using smaller)
    (levels_region_properties ctx.current.1).1 maxInput
  have memory : t.state.mem=(putLevel a c.state count (l.pos-s.base) true ⟨"lexer.lsr",267,11,[]⟩).mem := relF.2.2.1
  have initialized : t.state.initialized=(putLevel a c.state count (l.pos-s.base) true ⟨"lexer.lsr",267,11,[]⟩).initialized := relF.2.2.2.1
  have afterStack : IndentStack a t a.scratch (count+1) l.pos :=
    stack_same_bytes memory initialized (by simpa only [Nat.add_sub_cancel] using modelStack)
  have paired : Stages.StatePair a (.afterSnapshot l.header.s.base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) := by
    refine ⟨?_,?_,Projection.root_live u (Split.live_after liveV (effectV.weaken (level_range_root a count inside))),variant.callers.trans pair.callers,?_,?_⟩
    · have models := reinsert_model_equal (show PublicEqual (Public a) c d from pair.memory) count (l.pos-s.base)
      intro addr member
      obtain ⟨bytes,bits⟩ := models addr member
      exact ⟨(congrFun relF.2.2.1 addr).trans (bytes.trans (congrFun relV.2.2.1 addr).symm),
        (congrFun relF.2.2.2.1 addr).trans (bits.trans (congrFun relV.2.2.2.1 addr).symm)⟩
    · intro name member; change t.frame.buffer name=u.frame.buffer name; rw [source.frame,variant.frame]; exact pair.buffers name member
    · intro name member
      change t.frame.read t.state name=(Projection.config S4Shape.V2.shapeRoot.locals.length u).frame.read u.state name
      rw [Projection.named_read S4Shape.V2.shapeRoot inlineRoot u root_original_locals (Split.live_after liveV pathV.effect).shape name
        (RootProjection.stage_names (.afterSnapshot l.header.s.base) name member)]
      by_cases countName : name = "count@5214"
      · subst name
        exact (agreeF _ (u64 (count+1)) (by simp [reinsertAfterEnv,Hoare.CoreRules.Symbolic.read,Option.toExcept])).trans
          (agreeV _ (u64 (count+1)) (by simp [reinsertEnvV,Hoare.CoreRules.Symbolic.read,Option.toExcept])).symm
      · have kept : name ∈ reinsertProtected := by
          simp only [Stages.readNames,Stages.coreNames,Stages.lineNames,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
          rcases member with (((rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl)|(rfl|rfl|rfl|rfl))|(rfl|rfl|rfl)) <;>
            simp_all [reinsertProtected,routeProtected,admitProtected,tabProtected]
        rw [source.frame,variant.frame]
        have k : c.frame.read t.state name = c.frame.read c.state name := by simpa only [source.frame,Frame.read] using relF.2.1.2.2.2.2.2 name kept
        have j : d.frame.read u.state name = d.frame.read d.state name := by simpa only [variant.frame,Frame.read] using relV.2.1.2.2.2.2.2 name kept
        exact k.trans ((RootPairRead.named pair liveV name member).trans j.symm)
    · change distinct (u.frame.buffers.map (·.name))=true; rw [variant.frame]; exact pair.bufferDistinct
  exact ⟨t,u,pathF,pathV,paired,afterCtx,afterStack,
    store_inputs relF held (by simp [indentHeld,reinsertProtected,routeProtected,admitProtected,tabProtected]),
    store_inputs relV codesV (by simp [reinsertProtected,routeProtected,admitProtected,tabProtected]),tailF,tailV⟩

#print axioms reinsert_pair
end SInline.RootIndentation.Pop
