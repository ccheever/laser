import SInline.RootDedentLoop
import SInline.RootNormalClear
import SInline.RootPopTail

-- @ref LLP 0002.003#118-s4-the-route — close ordinary dedents by one shared emission loop, clear loop and final scan/refusal simulation.
namespace SInline.RootIndentation.Normal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Indentation RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem replay (calls : RootScan.Calls) (scan : S4Shape.Callee.ScanRefines inlineProgram inlineScan) : Pop.NormalReplay := by
  intro a c d l s count depth popped ctx stack held pair liveV poppedF poppedV codesV credit limit balance todoF todoV
  have paramsF : ∀ n ∈ LaserFragment.fn_935.params.flatMap paramNames, n ∈ rangeSetupProtected := by
    simp [LaserFragment.fn_935,paramNames,rangeSetupProtected,routeProtected,admitProtected,tabProtected]
  have paramsV : ∀ n ∈ inlineRoot.params.flatMap paramNames, n ∈ rangeSetupProtected := by
    have same : inlineRoot.params.flatMap paramNames = LaserFragment.fn_935.params.flatMap paramNames := rfl
    rw [same]; exact paramsF
  obtain ⟨p,pathF,pTodo,pFrame,pCallers,pRead,pAgree⟩ := focus_read_path a c dedentSetupRoute dedentBranch
    (afterIndentTasks (marker l.header.s.base a.n)) ctx.current.2.1 todoF (agrees_of_inputs poppedF) paramsF
    (level_lengths_sound ctx.current.1) (by intro state name idx field i value check mem initialized evaluated fetched; contradiction)
    (dedent_setup_exec popped _)
  obtain ⟨q,pathV,qTodo,qFrame,qCallers,qRead,qAgree⟩ := variant_focus_read_path (fetch := fun _ _ _ => .error "no reads") a d dedentSetupRoute Pop.dedentV
    (afterIndentTasksV (RootCode.marker l.header.s.base a.n)) liveV todoV (agrees_of_inputs poppedV) paramsV
    (variant_level_lengths ctx.current.1 pair) (by intro state name idx field i value check mem initialized evaluated fetched; contradiction)
    (by
      have ran := FocusRewrite.execute RootCode.rewrite (CodeContext.inline_homomorphic _)
        (S4Shape.V2.RootJoint.Indentation.focusReadRunV rangeSetupProtected levelLengths (fun _ _ _ => .error "no reads"))
        (focusReadRunV rangeSetupProtected levelLengths (fun _ _ _ => .error "no reads")) (by
          intro env stmt env' run
          obtain ⟨⟨after,out⟩,ran,result⟩ := Hoare.Symbolic.bind_ok.mp run
          cases result
          unfold focusReadRunV
          rw [CoreReadRewrite.execute RootCode.rewrite (CodeContext.inline_homomorphic _) S4Shape.V2.shapeRoot.locals inlineRoot.locals
            CallerDeclarations.root _ _ _ _ _ _ _ ran]
          rfl) levelLengths dedentSetupRoute S4Shape.V2.RootJoint.Indentation.Pop.dedentV [] _ _ _
        (S4Shape.V2.RootJoint.Indentation.Dedent.setup_execV popped [])
      have appended := FocusAppend.execute (focusReadRunV rangeSetupProtected levelLengths (fun _ _ _ => .error "no reads"))
        levelLengths dedentSetupRoute _ [] (afterIndentTasksV (RootCode.marker l.header.s.base a.n)) _ _ _ ran
      simpa only [Pop.dedentV,List.map_nil,List.map_cons,CodeContext.task,List.nil_append,List.cons_append] using appended)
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
  have rangeF : Inputs p (dedentRangeCode.inputs 0 popped) := by
    apply inputs_of_agrees pAgree
    simp [dedentRangeCode,RangeCode.inputs,dedentSetupEnv,Symbolic.read,Option.toExcept]
  have rangeV : Inputs q (JointRange.inputsV dedentRangeCode 0 popped) := by
    apply inputs_of_agrees qAgree
    simp [dedentRangeCode,JointRange.inputsV,S4Shape.V2.RootJoint.Indentation.JointRange.inputsV,Dedent.setupEnvV,Symbolic.read,Option.toExcept]
  obtain ⟨r,v,loopF,loopV,pair2,ctx2,stack2,held2,codes2,rTodo,vTodo⟩ := Dedent.replay a p q l s count depth popped _ _
    ctx1 stack1 held1 pair1 (Split.live_after liveV pathV.effect) rangeF rangeV codes1 credit limit pTodo qTodo
  obtain ⟨t,u,⟨last⟩,final⟩ := clear_finish calls scan a r v l (emittedBy s popped) count depth ctx2 stack2 held2 pair2 (Split.live_after (Split.live_after liveV pathV.effect) loopV.effect) codes2 balance rTodo vTodo
  have prefixF := pathF.trans loopF
  have prefixV := pathV.trans loopV
  exact ⟨t,u,⟨⟨prefixF.count+last.count,by have := last.positive; omega,prefixF.steps.trans last.frozen,
    (⟨prefixV.count,prefixV.steps,CallLockstep.effect_bytes prefixV.effect⟩ : RootPath.Prefix (rootWrites a) d v).trans last.variant⟩⟩,final⟩

#print axioms replay
end SInline.RootIndentation.Normal
