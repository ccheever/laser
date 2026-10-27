import SInline.RootNormalRefusal
import SInline.RootClearLoop
import SInline.FocusAppend

-- @ref LLP 0002.003#118-s4-the-route — compose real clear initialization, every paired clear iteration, then both refusal/scan suffixes.
namespace SInline.RootIndentation.Normal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Indentation S4Shape.V2.RootJoint.Indentation.Normal RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem clear_finish (calls : RootScan.Calls) (scan : S4Shape.Callee.ScanRefines inlineProgram inlineScan) (a : EntryInput) (c d : Config) (l : Line) (s : LexState) (count depth : Nat)
    (ctx : LineContext a c l s count depth) (stack : IndentStack a c a.scratch count l.pos)
    (held : Inputs c (indentHeld (l.pos-s.base))) (pair : Stages.StatePair a (.afterSnapshot l.header.s.base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (codesV : Inputs d [("refusal@6753",u32 0),("bad_col@6782",u32 1)])
    (balance : Balances s l.header.count count l.pos)
    (todoF : c.todo = .stmt clearRange :: afterIndentTasks (marker l.header.s.base a.n))
    (todoV : d.todo = .stmt clearRangeV :: afterIndentTasksV (RootCode.marker l.header.s.base a.n)) :
    ∃ t u, Nonempty (RootCheckpoints.Chunk a c d t u) ∧ RootCheckpoints.Facts a (.recovery l.header.s.base) t u := by
  have countF : Inputs c [("count@5214",u64 count)] := by
    intro nv member; have eq := List.mem_singleton.mp member; subst nv
    exact ctx.current.2.2.2.2.1 _ (by simp)
  have countV : Inputs d [("count@5214",u64 count)] := by
    intro nv member; have eq := List.mem_singleton.mp member; subst nv
    rw [←RootPairRead.named pair liveV "count@5214" (by simp [Stages.readNames,Stages.coreNames])]
    exact countF ("count@5214",u64 count) (by simp)
  have paramsF : ∀ n ∈ LaserFragment.fn_935.params.flatMap paramNames, n ∈ rangeSetupProtected := by
    simp [LaserFragment.fn_935,paramNames,rangeSetupProtected,routeProtected,admitProtected,tabProtected]
  have paramsV : ∀ n ∈ inlineRoot.params.flatMap paramNames, n ∈ rangeSetupProtected := by
    have same : inlineRoot.params.flatMap paramNames = LaserFragment.fn_935.params.flatMap paramNames := rfl
    rw [same]; exact paramsF
  obtain ⟨p,pathF,pTodo,pFrame,pCallers,pRead,pAgree⟩ := focus_read_path a c clearSetupRoute clearRange
    (afterIndentTasks (marker l.header.s.base a.n)) ctx.current.2.1 todoF (agrees_of_inputs countF) paramsF
    (level_lengths_sound ctx.current.1) (by intro state name idx field i value check mem initialized evaluated fetched; contradiction)
    (clear_setup_exec count _)
  obtain ⟨q,pathV,qTodo,qFrame,qCallers,qRead,qAgree⟩ := variant_focus_read_path (fetch := fun _ _ _ => .error "no reads") a d clearSetupRoute clearRangeV
    (afterIndentTasksV (RootCode.marker l.header.s.base a.n)) liveV todoV (agrees_of_inputs countV) paramsV
    (variant_level_lengths ctx.current.1 pair) (by intro state name idx field i value check mem initialized evaluated fetched; contradiction)
    (by
      have unchanged : RootCode.rewrite S4Shape.V2.RootJoint.Indentation.Normal.clearRangeV=clearRangeV := rfl
      have loopEq : RootCode.rewrite S4Shape.V2.RootJoint.Indentation.Clear.loop=Clear.loop := rfl
      have refusalEq : RootCode.rewrite S4Shape.V2.RootJoint.Indentation.Normal.refusalV=refusalV := rfl
      have ran := FocusRewrite.execute RootCode.rewrite (CodeContext.inline_homomorphic _)
        (S4Shape.V2.RootJoint.Indentation.focusReadRunV rangeSetupProtected levelLengths (fun _ _ _ => .error "no reads"))
        (focusReadRunV rangeSetupProtected levelLengths (fun _ _ _ => .error "no reads")) (by
          intro env stmt env' run
          obtain ⟨⟨after,out⟩,ran,result⟩ := Hoare.Symbolic.bind_ok.mp run
          cases result
          unfold focusReadRunV
          rw [CoreReadRewrite.execute RootCode.rewrite (CodeContext.inline_homomorphic _) S4Shape.V2.shapeRoot.locals inlineRoot.locals
            CallerDeclarations.root _ _ _ _ _ _ _ ran]
          rfl) levelLengths clearSetupRoute S4Shape.V2.RootJoint.Indentation.Normal.clearRangeV [] _ _ _ (clear_setupV count [])
      have appended := FocusAppend.execute (focusReadRunV rangeSetupProtected levelLengths (fun _ _ _ => .error "no reads"))
        levelLengths clearSetupRoute _ [] (afterIndentTasksV (RootCode.marker l.header.s.base a.n)) _ _ _ ran
      simpa only [unchanged,loopEq,refusalEq,List.map_nil,List.map_cons,CodeContext.task,List.nil_append,List.cons_append] using appended)
  have ctx1 := ctx.read_same pathF pRead (by simp [rangeSetupProtected,routeProtected,admitProtected,tabProtected,LexState.values])
    (by simp [carryNames,rangeSetupProtected,routeProtected,admitProtected,tabProtected])
  have stack1 := read_stack_move pRead stack
  have held1 := read_inputs pRead pFrame held (by simp [indentHeld,rangeSetupProtected,routeProtected,admitProtected,tabProtected])
  have pair1 := pair_of_reads pair liveV pathF pathV pRead qRead (by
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
    simp [clearRangeCode,JointRange.inputsV,S4Shape.V2.RootJoint.Indentation.JointRange.inputsV,clearEnvV,Symbolic.read,Option.toExcept]
  obtain ⟨r,v,loopF,loopV,pair2,ctx2,stack2,held2,codes2,rTodo,vTodo⟩ := Clear.replay a p q l s count depth _ _
    ctx1 stack1 held1 pair1 (Split.live_after liveV pathV.effect) rangeF rangeV codes1 pTodo qTodo
  obtain ⟨t,u,⟨last⟩,final⟩ := finish calls scan a r v l s count depth ctx2 stack2 held2 pair2 (Split.live_after (Split.live_after liveV pathV.effect) loopV.effect) codes2 balance rTodo vTodo
  have prefixF := pathF.trans loopF
  have prefixV := pathV.trans loopV
  exact ⟨t,u,⟨⟨prefixF.count+last.count,by have := last.positive; omega,prefixF.steps.trans last.frozen,
    (⟨prefixV.count,prefixV.steps,CallLockstep.effect_bytes prefixV.effect⟩ : RootPath.Prefix (rootWrites a) d v).trans last.variant⟩⟩,final⟩

#print axioms clear_finish
end SInline.RootIndentation.Normal
