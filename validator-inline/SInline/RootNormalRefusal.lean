import SInline.RootScanPrefix
import SInline.RootRefusedFinishPair
import SInline.RootCleanFinishPair
import SInline.RootLocalPair
import S4Shape.V2.RootJoint.NormalCode

-- @ref LLP 0002.003#118-s4-the-route — close both normal-dedent suffixes: remaining-top equality scans, and refusal two skips.
namespace SInline.RootIndentation.Normal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Indentation S4Shape.V2.RootJoint.Indentation.Normal RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

abbrev clearRangeV := S4Shape.V2.RootJoint.Indentation.Normal.clearRangeV
abbrev refusalV := S4Shape.V2.RootJoint.Indentation.Normal.refusalV

theorem finish (calls : RootScan.Calls) (scan : S4Shape.Callee.ScanRefines inlineProgram inlineScan) (a : EntryInput) (c d : Config) (l : Line) (s : LexState) (count depth : Nat)
    (ctx : LineContext a c l s count depth) (stack : IndentStack a c a.scratch count l.pos)
    (held : Inputs c (indentHeld (l.pos-s.base))) (pair : Stages.StatePair a (.afterSnapshot l.header.s.base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (codesV : Inputs d [("refusal@6753",u32 0),("bad_col@6782",u32 1)])
    (balance : Balances s l.header.count count l.pos)
    (todoF : c.todo = .stmt refusalConditional :: afterIndentTasks (marker l.header.s.base a.n))
    (todoV : d.todo = .stmt refusalV :: afterIndentTasksV (RootCode.marker l.header.s.base a.n)) :
    ∃ t u, Nonempty (RootCheckpoints.Chunk a c d t u) ∧ RootCheckpoints.Facts a (.recovery l.header.s.base) t u := by
  have envF : Inputs c (refusalEnv count (l.pos-s.base)) := by
    intro nv member
    simp only [refusalEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl|rfl
    · exact ctx.current.2.2.2.2.1 _ (by simp)
    · exact held _ (by simp [indentHeld])
    · exact held _ (by simp [indentHeld])
  have envV : Inputs d (refusalEnv count (l.pos-s.base)) := by
    intro nv member
    by_cases refusal : nv.1="refusal@6753"
    · have eq : nv=("refusal@6753",u32 0) := by
        simp only [refusalEnv,List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with rfl|rfl|rfl <;> simp_all
      subst nv; exact codesV _ (by simp)
    · have named : nv.1 ∈ Stages.readNames (.afterSnapshot l.header.s.base) := by
        simp only [refusalEnv,List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with rfl|rfl|rfl <;> simp_all [Stages.readNames,Stages.coreNames]
      rw [←RootPairRead.named pair liveV nv.1 named]; exact envF nv member
  have indent64 : l.pos-s.base<2^64 := by
    have maximum : a.n≤16777214 := ctx.current.1.1.1.1
    have := ctx.facts.2.2.2.1; have := ctx.facts.2.2.2.2.1; have := ctx.facts.2.2.2.2.2.1; omega
  let top := levelIndent c a.scratch (count-1)
  have paramsF : ∀ n ∈ LaserFragment.fn_935.params.flatMap paramNames, n ∈ refusalProtected := by
    simp [LaserFragment.fn_935,paramNames,refusalProtected,routeProtected,admitProtected,tabProtected]
  have paramsV : ∀ n ∈ inlineRoot.params.flatMap paramNames, n ∈ refusalProtected := by
    have same : inlineRoot.params.flatMap paramNames = LaserFragment.fn_935.params.flatMap paramNames := rfl
    rw [same]; exact paramsF
  obtain ⟨p,pathF,pTodo,pFrame,pCallers,pRead,pAgree⟩ := read_path a c refusalConditional
    (afterIndentTasks (marker l.header.s.base a.n)) ctx.current.2.1 todoF (agrees_of_inputs envF) paramsF
    (level_lengths_sound ctx.current.1) (top_fetch_sound a c count l.pos top ctx.current.1 stack rfl)
    (refusal_route_exec count (l.pos-s.base) top stack.1 stack.2.1 indent64 (BitVec.isLt _))
  obtain ⟨q,pathV,qTodo,qFrame,qCallers,qRead,qAgree⟩ := variant_read_path a d refusalV
    (afterIndentTasksV (RootCode.marker l.header.s.base a.n)) liveV todoV (agrees_of_inputs envV) paramsV
    (variant_level_lengths ctx.current.1 pair) (variant_top_fetch ctx.current.1 pair stack rfl)
    (CoreReadRewrite.extend S4Shape.V2.shapeRoot.locals inlineRoot.locals CallerDeclarations.root _ _ _ _ _ _ _ (refusal_execV count (l.pos-s.base) top stack.1 stack.2.1 indent64 (BitVec.isLt _)))
  have afterCtx := ctx.read_same pathF pRead (by simp [refusalProtected,routeProtected,admitProtected,tabProtected,LexState.values])
    (by simp [carryNames,refusalProtected,routeProtected,admitProtected,tabProtected])
  have afterStack := read_stack_move pRead stack
  have paired := pair_of_reads pair liveV pathF pathV pRead qRead (by
    intro name member
    simp only [Stages.readNames,Stages.coreNames,Stages.lineNames,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with (((rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl)|(rfl|rfl|rfl|rfl))|(rfl|rfl|rfl)) <;>
      simp [refusalProtected,routeProtected,admitProtected,tabProtected])
  have badF : Inputs p [("bad_col@6782",u32 1)] :=
    read_inputs pRead pFrame (fun nv member => held nv (by simp only [List.mem_singleton] at member; subst nv; simp [indentHeld]))
      (by simp [refusalProtected,routeProtected,admitProtected,tabProtected])
  have badV : Inputs q [("bad_col@6782",u32 1)] :=
    read_inputs qRead qFrame (fun nv member => codesV nv (by simp only [List.mem_singleton] at member; subst nv; simp))
      (by simp [refusalProtected,routeProtected,admitProtected,tabProtected])
  by_cases equal : l.pos-s.base=top
  · have refusalF : Inputs p [("refusal@6753",u32 0)] := by
      apply inputs_of_agrees pAgree
      simp [refusalAfterEnv,refusalPreparedEnv,refusalEnv,equal,Symbolic.read,Option.toExcept]
    have refusalV : Inputs q [("refusal@6753",u32 0)] := by
      apply inputs_of_agrees qAgree
      simp [refusalAfterV,refusalEnvV,refusalEnv,equal,Symbolic.read,Option.toExcept]
    obtain ⟨t,u,⟨last⟩,final⟩ := clean_finish_pair calls scan a p q l s depth count afterCtx afterStack balance paired (Split.live_after liveV pathV.effect)
      (by simpa only [List.cons_append,List.nil_append] using refusalF.join badF)
      (by simpa only [List.cons_append,List.nil_append] using refusalV.join badV) pTodo qTodo
    exact ⟨t,u,⟨⟨pathF.count+last.count,by have := last.positive; omega,pathF.steps.trans last.frozen,
      (⟨pathV.count,pathV.steps,CallLockstep.effect_bytes pathV.effect⟩ : RootPath.Prefix (rootWrites a) d q).trans last.variant⟩⟩,final⟩
  · have refusalF : Inputs p [("refusal@6753",u32 2)] := by
      apply inputs_of_agrees pAgree
      simp [refusalAfterEnv,refusalPreparedEnv,refusalEnv,equal,Symbolic.read,Option.toExcept]
    have refusalV : Inputs q [("refusal@6753",u32 2)] := by
      apply inputs_of_agrees qAgree
      simp [refusalAfterV,refusalEnvV,refusalEnv,equal,Symbolic.read,Option.toExcept]
    obtain ⟨t,u,⟨last⟩,final⟩ := refused_finish_pair a p q l s depth count afterCtx afterStack balance paired (Split.live_after liveV pathV.effect)
      (by simpa only [List.cons_append,List.nil_append] using refusalF.join badF)
      (by simpa only [List.cons_append,List.nil_append] using refusalV.join badV) pTodo qTodo
    exact ⟨t,u,⟨⟨pathF.count+last.count,by have := last.positive; omega,pathF.steps.trans last.frozen,
      (⟨pathV.count,pathV.steps,CallLockstep.effect_bytes pathV.effect⟩ : RootPath.Prefix (rootWrites a) d q).trans last.variant⟩⟩,final⟩

#print axioms finish
end SInline.RootIndentation.Normal
