import S4Shape.V2.RootJoint.NormalRefusal

-- @ref LLP 0002.003#118-s4-the-route — compose real clear initialization, every paired clear iteration, then both refusal/scan suffixes.
namespace S4Shape.V2.RootJoint.Indentation.Normal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open RootMemory RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem clear_finish (calls : Scan.Calls) (scan : ScanRefines) (a : EntryInput) (c d : Config) (l : Line) (s : LexState) (count depth : Nat)
    (ctx : LineContext a c l s count depth) (stack : IndentStack a c a.scratch count l.pos)
    (held : Inputs c (indentHeld (l.pos-s.base))) (pair : Stages.StatePair a (.afterSnapshot l.header.s.base) c d)
    (codesV : Inputs d [("refusal@6753",u32 0),("bad_col@6782",u32 1)])
    (balance : Balances s l.header.count count l.pos)
    (todoF : c.todo = .stmt clearRange :: afterIndentTasks (marker l.header.s.base a.n))
    (todoV : d.todo = .stmt clearRangeV :: ChangeCode.afterIndentTasks (Stages.marker l.header.s.base a.n)) :
    ∃ t u, Nonempty (ByteLockstep.Chunk (rootWrites a) c d t u) ∧ JointStages.Aligned a (.recovery l.header.s.base) t u := by
  have countF : Inputs c [("count@5214",u64 count)] := by
    intro nv member; have eq := List.mem_singleton.mp member; subst nv
    exact ctx.current.2.2.2.2.1 _ (by simp)
  have countV : Inputs d [("count@5214",u64 count)] := by
    intro nv member; have eq := List.mem_singleton.mp member; subst nv
    rw [←pair.reads "count@5214" (by simp [Stages.readNames,Stages.coreNames])]
    exact countF ("count@5214",u64 count) (by simp)
  have paramsF : ∀ n ∈ LaserFragment.fn_935.params.flatMap paramNames, n ∈ rangeSetupProtected := by
    simp [LaserFragment.fn_935,paramNames,rangeSetupProtected,routeProtected,admitProtected,tabProtected]
  have paramsV : ∀ n ∈ shapeRoot.params.flatMap paramNames, n ∈ rangeSetupProtected := by
    have same : shapeRoot.params.flatMap paramNames = LaserFragment.fn_935.params.flatMap paramNames := rfl
    rw [same]; exact paramsF
  obtain ⟨p,pathF,pTodo,pFrame,pCallers,pRead,pAgree⟩ := focus_read_path a c clearSetupRoute clearRange
    (afterIndentTasks (marker l.header.s.base a.n)) ctx.current.2.1 todoF (agrees_of_inputs countF) paramsF
    (level_lengths_sound ctx.current.1) (by intro state name idx field i value check mem initialized evaluated fetched; contradiction)
    (clear_setup_exec count _)
  obtain ⟨q,pathV,qTodo,qFrame,qCallers,qRead,qAgree⟩ := variant_focus_read_path a d clearSetupRoute clearRangeV
    (ChangeCode.afterIndentTasks (Stages.marker l.header.s.base a.n)) pair.live todoV (agrees_of_inputs countV) paramsV
    (variant_level_lengths ctx.current.1 pair) (by intro state name idx field i value check mem initialized evaluated fetched; contradiction)
    (clear_setupV count _)
  have ctx1 := ctx.read_same pathF pRead (by simp [rangeSetupProtected,routeProtected,admitProtected,tabProtected,LexState.values])
    (by simp [carryNames,rangeSetupProtected,routeProtected,admitProtected,tabProtected])
  have stack1 := read_stack_move pRead stack
  have held1 := read_inputs pRead pFrame held (by simp [indentHeld,rangeSetupProtected,routeProtected,admitProtected,tabProtected])
  have pair1 := pair_of_reads pair pathF pathV pRead qRead (by
    intro name member
    simp only [Stages.readNames,Stages.coreNames,Stages.lineNames,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with (((rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl)|(rfl|rfl|rfl|rfl))|(rfl|rfl|rfl)) <;>
      simp [rangeSetupProtected,routeProtected,admitProtected,tabProtected])
  have codes1 := read_inputs qRead qFrame codesV (by simp [rangeSetupProtected,routeProtected,admitProtected,tabProtected])
  have rangeF : Inputs p (clearRangeCode.inputs 0 count) := by
    apply inputs_of_agrees pAgree
    simp [clearRangeCode,RangeCode.inputs,clearSetupEnv,Symbolic.read,Option.toExcept]
  have rangeV : Inputs q (JointRange.inputsV clearRangeCode 0 count) := by
    apply inputs_of_agrees qAgree
    simp [clearRangeCode,JointRange.inputsV,clearEnvV,Symbolic.read,Option.toExcept]
  obtain ⟨r,v,loopF,loopV,pair2,ctx2,stack2,held2,codes2,rTodo,vTodo⟩ := Clear.replay a p q l s count depth _ _
    ctx1 stack1 held1 pair1 rangeF rangeV codes1 pTodo qTodo
  obtain ⟨t,u,⟨last⟩,final⟩ := finish calls scan a r v l s count depth ctx2 stack2 held2 pair2 codes2 balance rTodo vTodo
  have prefixF := pathF.trans loopF
  have prefixV := pathV.trans loopV
  exact ⟨t,u,⟨⟨prefixF.count+last.count,by have := last.positive; omega,prefixF.steps.trans last.frozen,
    (⟨prefixV.count,prefixV.steps,CallLockstep.effect_bytes prefixV.effect⟩ : ByteLockstep.Prefix (rootWrites a) d v).trans last.variant⟩⟩,final⟩

#print axioms clear_finish
end S4Shape.V2.RootJoint.Indentation.Normal
