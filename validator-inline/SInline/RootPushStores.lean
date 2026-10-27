import SInline.RootChangedAdmission
import SInline.RootFocusStores
import SInline.TrackedRewrite
import S4Shape.V2.RootJoint.PushCode

-- @ref LLP 0002.003#118-s4-the-route — pair the actual charged push stores and preserve the single line and stack resources.
namespace SInline.RootIndentation
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Indentation RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem push_model_equal (same : PublicEqual (Public a) c d) (count indent : Nat) :
    PublicEqual (Public a) {c with state := pushModel a c.state count indent} {d with state := pushModel a d.state count indent} := by
  have first := StoreLockstep.store_public_equal same (levelBuffer a) (levelBuffer a) LevelField.indent.field
    (levelByte a count 0) (u64 indent) ⟨"lexer.lsr",254,9,[]⟩ ⟨"lexer.lsr",254,9,[]⟩
  exact StoreLockstep.store_public_equal first (levelBuffer a) (levelBuffer a) LevelField.attributes.field
    (levelByte a count 8) (.bool true) ⟨"lexer.lsr",255,9,[]⟩ ⟨"lexer.lsr",255,9,[]⟩

theorem push_stores_pair (a : EntryInput) (c d : Config) (l : Line) (s : LexState) (count depth top : Nat)
    (ctx : LineContext a c l s count depth) (stack : IndentStack a c a.scratch count s.base)
    (pair : Stages.StatePair a (.afterSnapshot l.header.s.base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (sourceAgree : Agrees c.frame c.state (pushAdmittedEnv s count (l.pos-s.base) top l.finish l.pos))
    (variantAgree : Agrees d.frame d.state (ChangeCode.pushEnv s count (l.pos-s.base) top l.finish l.pos))
    (todoF : c.todo = .stmt pushBranch :: afterIndentTasks (marker l.header.s.base a.n))
    (todoV : d.todo = .stmt (RootCode.rewrite ChangeCode.pushBranch) :: afterIndentTasksV (RootCode.marker l.header.s.base a.n))
    (larger : levelIndent c a.scratch (count-1) < l.pos-s.base) :
    ∃ t u, Path a c t ∧ RootTrace a inlineRoot (rootWrites a) [] d u ∧
      Stages.StatePair a (.afterSnapshot l.header.s.base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧
      LineContext a t l s (count+1) depth ∧ IndentStack a t a.scratch (count+1) l.pos ∧
      Inputs t [("$callArgument196",u32 7),("$callArgument197",u64 s.base),("$callArgument198",u64 s.base),("$callArgument199",u64 1)] ∧
      Inputs t [("refusal@6753",u32 0),("bad_col@6782",u32 1)] ∧
      Inputs u [("refusal@6753",u32 0),("bad_col@6782",u32 1)] ∧
      t.todo = .stmt pushCall :: afterIndentTasks (marker l.header.s.base a.n) ∧
      u.todo = .stmt Sites.emit02.expanded :: afterIndentTasksV (RootCode.marker l.header.s.base a.n) := by
  have maximum : a.n ≤ 16777214 := ctx.current.1.1.1.1
  have basePos : s.base ≤ l.pos := by rw [ctx.base]; exact ctx.facts.2.2.1
  have posBound : l.pos ≤ a.n := by
    have := ctx.facts.2.2.2.1; have := ctx.facts.2.2.2.2.1; have := ctx.facts.2.2.2.2.2.1; omega
  have inside := push_slot_bound a c a.scratch count s.base l.pos stack maximum basePos posBound larger
  obtain ⟨t,source,tailF,relF,agreeF⟩ := focus_stores_prefix a c emitRoute pushBranch
    (afterIndentTasks (marker l.header.s.base a.n)) ctx.current.2.1 ctx.current.1 todoF sourceAgree
    (push_stores_exec a c.state s count (l.pos-s.base) top l.finish l.pos _ inside)
  obtain ⟨u,variant,tailV,relV,agreeV⟩ := variant_focus_stores_prefix a d emitRoute (RootCode.rewrite ChangeCode.pushBranch)
    (afterIndentTasksV (RootCode.marker l.header.s.base a.n)) liveV ctx.current.1 pair todoV variantAgree
    (by
      have ran := FocusRewrite.execute RootCode.rewrite (CodeContext.inline_homomorphic _)
        (S4Shape.V2.RootJoint.Indentation.focusStoresRunV a pushProtected) (focusStoresRunV a pushProtected) (by
          intro env stmt env' run
          exact TrackedRewrite.stores RootCode.rewrite (CodeContext.inline_homomorphic _)
            S4Shape.V2.shapeRoot.locals inlineRoot.locals CallerDeclarations.root _ _ _ _ _ _ _ run)
        levelLengths emitRoute ChangeCode.pushBranch (ChangeCode.afterIndentTasks (Stages.marker l.header.s.base a.n))
        _ _ _ (ChangeCode.push_stores_execV a d.state s count (l.pos-s.base) top l.finish l.pos _ inside)
      simpa only [afterIndentTasksV,ChangeCode.afterIndentTasks,RootCode.marker,List.map_cons,CodeContext.task] using ran)
  have params : ∀ name ∈ LaserFragment.fn_935.params.flatMap paramNames, name ∈ pushProtected := by
    simp [LaserFragment.fn_935,paramNames,pushProtected,admitProtected,tabProtected]
  have paramsV : ∀ name ∈ inlineRoot.params.flatMap paramNames, name ∈ pushProtected := by
    have code : inlineRoot.params.flatMap paramNames = LaserFragment.fn_935.params.flatMap paramNames := rfl
    rw [code]; exact params
  have effectF := store_effect a c t _ ctx.current.2.1 source.callers relF params
    (push_model_bytes a c.state count (l.pos-s.base) (levels_region_properties ctx.current.1).1 inside)
  have effectV := variant_store_effect a d u _ liveV variant.callers relV paramsV
    (push_model_bytes a d.state count (l.pos-s.base) (levels_region_properties ctx.current.1).1 inside)
  have pathF := source.path (effectF.weaken (level_range_root a count inside))
  have pathV := variant.path (effectV.weaken (level_range_root a count inside))
  have inputs : Inputs t (s.values "s@5117" ++ [("count@5214",u64 (count+1))]) := by
    apply inputs_of_agrees agreeF
    simp [pushStoredEnv,pushAdmittedEnv,equalEnv,nestedEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept]
  have afterCtx := ctx.level_move pathF effectF (level_range_contains inside) inputs
    (carry_store_relation relF (by simp [carryNames,pushProtected,admitProtected,tabProtected]))
  have modelStack := put_level_stack a c count s.base l.pos ⟨"lexer.lsr",254,9,[]⟩ stack maximum basePos posBound larger
    (levels_region_properties ctx.current.1).1
  have memory : t.state.mem = (putLevel a c.state count (l.pos-s.base) true ⟨"lexer.lsr",254,9,[]⟩).mem := relF.2.2.1
  have initialized : t.state.initialized = (putLevel a c.state count (l.pos-s.base) true ⟨"lexer.lsr",254,9,[]⟩).initialized := relF.2.2.2.1
  have afterStack := stack_same_bytes memory initialized modelStack
  have paired : Stages.StatePair a (.afterSnapshot l.header.s.base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) := by
    refine ⟨?_,?_,Projection.root_live u (Split.live_after liveV (effectV.weaken (level_range_root a count inside))),variant.callers.trans pair.callers,?_,?_⟩
    · have models := push_model_equal (show PublicEqual (Public a) c d from pair.memory) count (l.pos-s.base)
      intro addr member
      obtain ⟨bytes,bits⟩ := models addr member
      exact ⟨(congrFun relF.2.2.1 addr).trans (bytes.trans (congrFun relV.2.2.1 addr).symm),
        (congrFun relF.2.2.2.1 addr).trans (bits.trans (congrFun relV.2.2.2.1 addr).symm)⟩
    · intro name member; change t.frame.buffer name = u.frame.buffer name; rw [source.frame,variant.frame]; exact pair.buffers name member
    · intro name member
      change t.frame.read t.state name = (Projection.config S4Shape.V2.shapeRoot.locals.length u).frame.read u.state name
      rw [Projection.named_read S4Shape.V2.shapeRoot inlineRoot u root_original_locals
        (Split.live_after liveV (effectV.weaken (level_range_root a count inside))).shape name
        (RootProjection.stage_names (.afterSnapshot l.header.s.base) name member)]
      by_cases countName : name = "count@5214"
      · subst name
        exact (agreeF _ (u64 (count+1)) (by simp [pushStoredEnv,Hoare.CoreRules.Symbolic.read,Option.toExcept])).trans
          (agreeV _ (u64 (count+1)) (by simp [ChangeCode.storedEnv,Hoare.CoreRules.Symbolic.read,Option.toExcept])).symm
      · have kept : name ∈ pushProtected := by
          simp only [Stages.readNames,Stages.coreNames,Stages.lineNames,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
          rcases member with (((rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl)|(rfl|rfl|rfl|rfl))|(rfl|rfl|rfl)) <;>
            simp_all [pushProtected,admitProtected,tabProtected]
        rw [source.frame,variant.frame]
        have k : c.frame.read t.state name = c.frame.read c.state name := by simpa only [source.frame,Frame.read] using relF.2.1.2.2.2.2.2 name kept
        have j : d.frame.read u.state name = d.frame.read d.state name := by simpa only [variant.frame,Frame.read] using relV.2.1.2.2.2.2.2 name kept
        exact k.trans ((pair.reads name member).trans
          ((Projection.named_read S4Shape.V2.shapeRoot inlineRoot d root_original_locals liveV.shape name
            (RootProjection.stage_names (.afterSnapshot l.header.s.base) name member)).trans j.symm))
    · change distinct (u.frame.buffers.map (·.name)) = true; rw [variant.frame]; exact pair.bufferDistinct
  refine ⟨t,u,pathF,pathV,paired,afterCtx,afterStack,?_,?_,?_,tailF,tailV⟩
  · apply inputs_of_agrees agreeF
    simp [pushStoredEnv,Hoare.CoreRules.Symbolic.read,Option.toExcept]
  · apply inputs_of_agrees agreeF
    simp [pushStoredEnv,pushAdmittedEnv,equalEnv,nestedEnv,Hoare.CoreRules.Symbolic.read,Option.toExcept]
  · apply inputs_of_agrees agreeV
    simp [ChangeCode.storedEnv,ChangeCode.pushEnv,equalEnv,nestedEnv,Hoare.CoreRules.Symbolic.read,Option.toExcept]

#print axioms push_stores_pair
end SInline.RootIndentation
