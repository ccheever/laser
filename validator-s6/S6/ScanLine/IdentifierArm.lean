import S6.ScanLine.IdentifierFinish

/-!
[inferred] The selected identifier arm composes the generic conditional rule,
the assumed endpoint joint when needed, and one common assignment join.
-- @ref LLP 0002.003.001#8-the-s6-pilot — identifier and vendor-choice arm correspondence.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open ScanSplit.IdentPunct
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

private theorem identifier_avoids : Avoids extra identifierPair := by
  simp [Avoids,extra,identifierPair_shape,identifierChoice_shape,identifierChoicePrep_shape,
    identifierVendor_shape,identifierYes_shape,identifierArgs_shape,identifierCallTail_shape,
    identifierCall_shape,identifierResult_shape,identifierCopy_shape]

private theorem identifier_args_avoids : Avoids extra identifierArgs := by simp [Avoids,extra,identifierArgs_shape]
private theorem identifier_choice_avoids : Avoids extra identifierChoicePrep := by simp [Avoids,extra,identifierChoicePrep_shape]
private theorem identifier_result_avoids : Avoids extra identifierResult := by simp [Avoids,extra,identifierResult_shape]
private theorem identifier_copy_avoids : Avoids extra identifierCopy := by simp [Avoids,extra,identifierCopy_shape]

theorem identifier_arm_joint (callees : Callees) (a : EntryInput) (c : Config) (s : Scope)
    (cursor finish vendor : Nat) (live : LiveFrame scanLineFn c) (src : Source a c)
    (inputs : Inputs c [("vendor@1684",u64 vendor),("i@1393",u64 cursor),("end@1289",u64 finish)])
    (header : CursorScope a s cursor finish)
    (vendorRead : machineRead s.context s.loans "vendor" = .ok (Val.nat .size vendor))
    (shared : SharedStateAgree scanLineFn c.frame c.state s.context)
    (inside : cursor < finish) (bound : finish ≤ a.n) (vendorBound : vendor ≤ finish)
    (selected : vendor > cursor ∨ wordByte (byteAt a c.state.mem cursor) = true) :
    ∃ (next : Nat) (t : Config),
      Checked lexerS3 a identifierBody c .normal [] t ∧ t.frame = c.frame ∧ t.callers = c.callers ∧
      AllocReadEffect identifierKeep c.frame c.state t.state ∧
      Prefix fullLayouts fullProgram identifier s .normal (identifierFinal s next) ∧
      SharedStateAgree scanLineFn c.frame t.state (identifierFinal s next).context ∧
      CursorScope a (identifierFinal s next) next finish ∧ LiveFrame scanLineFn t ∧ Source a t ∧
      Inputs t [("i@1393",u64 next),("kind@1773",u32 1)] ∧ cursor < next ∧ next ≤ finish := by
  let initial := {c with todo := .stmt identifierBody::c.todo}
  let pairStart := {c with todo := .stmt identifierPair::.stmt identifierAssign::c.todo}
  have first : step lexerS3 initial = .next pairStart := rfl
  have firstPath := AllocReadPath.todoStep lexerS3 a identifierKeep initial first
  have hn := header.view.maxInput
  have cursorSmall : cursor < 2^64 := by omega
  have vendorSmall : vendor < 2^64 := by omega
  have pairInputs : Inputs pairStart [("vendor@1684",u64 vendor),("i@1393",u64 cursor)] := by
    intro nv member
    exact inputs nv (List.mem_append_left [("end@1289",u64 finish)] member)
  have finishResult (next : Nat) (d : Config)
      (path : AllocReadPath lexerS3 a identifierKeep initial d)
      (pending : d.todo = .stmt identifierAssign::c.todo)
      (input : Inputs d [("$assignmentRhs72",u64 next)])
      (sourceValue : ExprPath fullLayouts fullProgram identifierValue s (Val.nat .size next) s)
      (progress : cursor < next) (upper : next ≤ finish) :
      ∃ (next : Nat) (t : Config),
        Checked lexerS3 a identifierBody c .normal [] t ∧ t.frame = c.frame ∧ t.callers = c.callers ∧
        AllocReadEffect identifierKeep c.frame c.state t.state ∧
        Prefix fullLayouts fullProgram identifier s .normal (identifierFinal s next) ∧
        SharedStateAgree scanLineFn c.frame t.state (identifierFinal s next).context ∧
        CursorScope a (identifierFinal s next) next finish ∧ LiveFrame scanLineFn t ∧ Source a t ∧
        Inputs t [("i@1393",u64 next),("kind@1773",u32 1)] ∧ cursor < next ∧ next ≤ finish := by
    obtain ⟨t,checked,frame,callers,effect,source,shared,header,live,src,reads⟩ :=
      identifier_finish_joint a c d s cursor finish next live src header shared path pending input sourceValue
    exact ⟨next,t,checked,frame,callers,effect,source,shared,header,live,src,reads,progress,upper⟩
  by_cases gt : vendor > cursor
  · obtain ⟨env,run,has⟩ := identifier_vendor_exec vendor cursor vendorSmall cursorSmall gt
    have protectedRun := (exec_protect extra Scan.scanKeep scanLineFn.locals CoreRules.Symbolic.noLengths identifierPair identifier_avoids _).trans run
    obtain ⟨d,path,dLive,dTodo,agree⟩ := finite_scalar_stage (Split.live_todo live pairStart.todo) rfl pairInputs protectedRun
    have prefixPath := firstPath.trans (read_path_alloc path identifier_keep_prefix)
    have value : ExprPath fullLayouts fullProgram identifierValue s (Val.nat .size vendor) s := by
      apply ExprPath.conditional (identifier_gt header vendorRead cursorSmall vendorSmall)
      simpa only [gt,decide_true,ite_true] using (ExprPath.var (layouts := fullLayouts) (p := fullProgram) vendorRead)
    exact finishResult vendor d prefixPath dTodo (inputs_of_agrees agree has) value gt vendorBound
  · have le : vendor ≤ cursor := by omega
    let choiceStart := {c with todo := .stmt identifierChoice::.stmt identifierCopy::.stmt identifierAssign::c.todo}
    have splitPair : step lexerS3 pairStart = .next choiceStart := rfl
    have pairPath := firstPath.trans (AllocReadPath.todoStep lexerS3 a identifierKeep pairStart splitPair)
    obtain ⟨env,run,test⟩ := identifier_choice_exec vendor cursor vendorSmall cursorSmall le
    have protectedRun := (exec_protect extra Scan.scanKeep scanLineFn.locals CoreRules.Symbolic.noLengths identifierChoicePrep identifier_choice_avoids _).trans run
    obtain ⟨m,selectPath,mLive,mTodo,mAgree⟩ := scalar_select_stage
      (c := choiceStart) (yes := identifierVendor) (no := identifierYes)
      (tail := .stmt identifierCopy::.stmt identifierAssign::c.todo) (Split.live_todo live _)
      (by change Task.stmt identifierChoice::_ = _; rw [identifierChoice_shape]) pairInputs protectedRun test
    have prefixPath := pairPath.trans (read_path_alloc selectPath identifier_keep_prefix)
    let argsStart := {m with todo := .stmt identifierArgs::.stmt identifierCallTail::.stmt identifierCopy::.stmt identifierAssign::c.todo}
    have splitYes : step lexerS3 m = .next argsStart := by
      rw [←Split.restore_todo mTodo]
      rfl
    have prefixPath := prefixPath.trans (AllocReadPath.todoStep lexerS3 a identifierKeep m splitYes)
    have argsInputs : Inputs argsStart [("i@1393",u64 cursor),("end@1289",u64 finish)] := by
      have original : Inputs choiceStart [("i@1393",u64 cursor),("end@1289",u64 finish)] := by
        intro nv member
        exact inputs nv (List.mem_cons_of_mem _ member)
      have known := read_path_inputs (t := m) selectPath original (by
        intro nv member
        simp only [List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with rfl | rfl <;> simp [Scan.scanKeep,Scan.scanReadonly])
      exact known
    obtain ⟨argEnv,argRun,argHas⟩ := identifier_args_exec cursor finish
    have protectedArgs := (exec_protect extra Scan.scanKeep scanLineFn.locals CoreRules.Symbolic.noLengths identifierArgs identifier_args_avoids _).trans argRun
    obtain ⟨q,argsPath,qLive,qTodo,qAgree⟩ := finite_scalar_stage (c := argsStart) (Split.live_todo mLive _) rfl argsInputs protectedArgs
    have prefixPath := prefixPath.trans (read_path_alloc argsPath identifier_keep_prefix)
    let callStart := {q with todo := .stmt identifierCall::.stmt identifierResult::.stmt identifierCopy::.stmt identifierAssign::c.todo}
    have splitCall : step lexerS3 q = .next callStart := by rw [←Split.restore_todo qTodo]; rfl
    have prefixPath := prefixPath.trans (AllocReadPath.todoStep lexerS3 a identifierKeep q splitCall)
    have qSource := alloc_path_source prefixPath src
    have qShared : SharedStateAgree scanLineFn callStart.frame callStart.state s.context := by
      obtain ⟨_,_,_,_,frame,_,effect⟩ := prefixPath
      rw [frame]
      exact shared_alloc_read_effect shared (alloc_effect_protect effect (fun n member => effect.params n (identifier_keep_scan n member)))
    let callBase := {callStart with todo := .stmt identifierResult::.stmt identifierCopy::.stmt identifierAssign::c.todo}
    obtain ⟨next,k,call,callFrame,callers,callEffect,result,sourceCall,kShared,kLive,kSrc,guarantee,other⟩ :=
      endpoint_call_joint callees a callBase s .ident cursor finish qSource (Split.live_todo qLive _)
        (by omega) bound (inputs_of_agrees qAgree argHas) header qShared
    have stronger : AllocReadEffect identifierKeep callBase.frame callBase.state k.state :=
      alloc_effect_protect callEffect (fun name member => by
        simpa only [callFrame] using other name (by
          simp only [identifierKeep,Scan.scanReadonly,extra,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
          rcases member with (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) | (rfl | rfl) <;> decide))
    have callPath : AllocReadPath lexerS3 a identifierKeep callStart k := by
      have path := Checked.allocReadPath call callFrame stronger
      exact path
    have prefixPath := prefixPath.trans callPath
    have kTodo : k.todo = .stmt identifierResult::.stmt identifierCopy::.stmt identifierAssign::c.todo := by cases call.segment <;> assumption
    have resultInput : Inputs k [("$callResult71",u64 next)] := by intro nv member; cases List.mem_singleton.mp member; exact result
    obtain ⟨resultEnv,resultRun,resultHas⟩ := identifier_result_exec next
    have protectedResult := (exec_protect extra Scan.scanKeep scanLineFn.locals CoreRules.Symbolic.noLengths identifierResult identifier_result_avoids _).trans resultRun
    obtain ⟨l,resultPath,lLive,lTodo,lAgree⟩ := finite_scalar_stage kLive kTodo resultInput protectedResult
    have prefixPath := prefixPath.trans (read_path_alloc resultPath identifier_keep_prefix)
    obtain ⟨copyEnv,copyRun,copyHas⟩ := identifier_copy_exec next
    have protectedCopy := (exec_protect extra Scan.scanKeep scanLineFn.locals CoreRules.Symbolic.noLengths identifierCopy identifier_copy_avoids _).trans copyRun
    obtain ⟨d,copyPath,_,dTodo,dAgree⟩ := finite_scalar_stage lLive lTodo (inputs_of_agrees lAgree resultHas) protectedCopy
    have wholePrefix := prefixPath.trans (read_path_alloc copyPath identifier_keep_prefix)
    have value : ExprPath fullLayouts fullProgram identifierValue s (Val.nat .size next) s := by
      apply ExprPath.conditional (identifier_gt header vendorRead cursorSmall vendorSmall)
      simpa only [gt,decide_false,Bool.false_eq_true,ite_false,
        show (endpointSurface .ident).name = "ident_end" from rfl] using sourceCall
    have progress : cursor < next := by
      apply guarantee.2.2 inside
      obtain ⟨_,_,_,_,_,_,effect⟩ := prefixPath
      rcases selected with impossible | word
      · omega
      · have mem : callBase.state.mem = c.state.mem := by
          have data := argsPath
          obtain ⟨_,_,_,_,_,_,argsEffect⟩ := data
          have selectedData := selectPath
          obtain ⟨_,_,_,_,_,_,selectEffect⟩ := selectedData
          exact argsEffect.1.2.1.trans selectEffect.1.2.1
        simpa only [mem] using word
    exact finishResult next d wholePrefix dTodo (inputs_of_agrees dAgree copyHas) value progress guarantee.2.1

#print axioms identifier_arm_joint
end S6.ScanLine
