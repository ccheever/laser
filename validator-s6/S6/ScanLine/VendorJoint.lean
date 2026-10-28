import S6.ScanLine.VendorFinish

/-!
[inferred] The actual dash choice calls the assumed vendor joint; the other
choice copies the cursor. Generic rules join both at vendor/kind bindings.
-- @ref LLP 0002.003.001#8-the-s6-pilot — complete vendor prelude correspondence.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open ScanSplit.IdentPunct
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

private theorem vendor_avoids : Avoids extra vendorCode := by
  simp [Avoids,extra,vendorCode_shape,vendorPair_shape,vendorChoice_shape,vendorPrep_shape,vendorYes_shape,
    vendorArgs_shape,vendorCallTail_shape,vendorCall_shape,vendorResult_shape,vendorNo_shape,vendorCopy_shape,vendorAssign_shape]
private theorem prep_avoids : Avoids extra vendorPrep := by simp [Avoids,extra,vendorPrep_shape]
private theorem args_avoids : Avoids extra vendorArgs := by simp [Avoids,extra,vendorArgs_shape]
private theorem result_avoids : Avoids extra vendorResult := by simp [Avoids,extra,vendorResult_shape]

theorem vendor_prelude_joint (callees : Callees) (a : EntryInput) (c : Config) (s : Scope)
    (cursor finish : Nat) (byte : BitVec 8) (live : LiveFrame scanLineFn c) (src : Source a c)
    (inputs : Inputs c [("c@1484",.bits .w8 byte),("i@1393",u64 cursor),("end@1289",u64 finish)])
    (view : SourceView a s)
    (cursorRead : machineRead s.context s.loans "i" = .ok (Val.nat .size cursor))
    (limitRead : machineRead s.context s.loans "end" = .ok (Val.nat .size finish))
    (byteRead : machineRead s.context s.loans "c" = .ok (Val.nat .u8 byte.toNat))
    (shared : SharedStateAgree scanLineFn c.frame c.state s.context)
    (ordered : cursor ≤ finish) (bound : finish ≤ a.n) :
    ∃ (value : Nat) (t : Config),
      Checked lexerS3 a vendorCode c .normal [] t ∧ t.frame = c.frame ∧ t.callers = c.callers ∧
      AllocReadEffect vendorKeep c.frame c.state t.state ∧
      Prefix fullLayouts fullProgram vendorPrelude s .normal (vendorFinal s value) ∧
      SharedStateAgree scanLineFn c.frame t.state (vendorFinal s value).context ∧
      LiveFrame scanLineFn t ∧ Source a t ∧
      Inputs t [("vendor@1684",u64 value),("kind@1773",u32 0)] ∧ cursor ≤ value ∧ value ≤ finish := by
  let initial := {c with todo := .stmt vendorCode::c.todo}
  have test := nat_eq (layouts := fullLayouts) (p := fullProgram) (ExprPath.var byteRead)
    (ExprPath.num (k := .u8) (n := 45) (by decide)) byte.isLt (by decide)
  by_cases dash : byte = (45#8)
  · subst byte
    let pairStart := {c with todo := .stmt vendorPair::.stmt vendorAssign::c.todo}
    have splitCode : step lexerS3 initial = .next pairStart := rfl
    have prefixPath := AllocReadPath.todoStep lexerS3 a vendorKeep initial splitCode
    let choiceStart := {c with todo := .stmt vendorChoice::.stmt vendorCopy::.stmt vendorAssign::c.todo}
    have splitPair : step lexerS3 pairStart = .next choiceStart := rfl
    have prefixPath := prefixPath.trans (AllocReadPath.todoStep lexerS3 a vendorKeep pairStart splitPair)
    have prepInputs : Inputs choiceStart [("c@1484",u8 45)] := by
      intro nv member
      exact inputs nv (List.mem_append_left _ member)
    obtain ⟨env,run,choiceTest⟩ := vendor_prep_exec
    have protectedRun := (exec_protect extra Scan.scanKeep scanLineFn.locals CoreRules.Symbolic.noLengths vendorPrep prep_avoids _).trans run
    obtain ⟨m,selectPath,mLive,mTodo,mAgree⟩ := scalar_select_stage (c := choiceStart)
      (yes := vendorYes) (no := vendorNo) (tail := .stmt vendorCopy::.stmt vendorAssign::c.todo)
      (Split.live_todo live _) (by change Task.stmt vendorChoice::_ = _; rw [vendorChoice_shape]) prepInputs protectedRun choiceTest
    have prefixPath := prefixPath.trans (read_path_alloc selectPath (fun _ member => member))
    let argsStart := {m with todo := .stmt vendorArgs::.stmt vendorCallTail::.stmt vendorCopy::.stmt vendorAssign::c.todo}
    have splitYes : step lexerS3 m = .next argsStart := by rw [←Split.restore_todo mTodo]; rfl
    have prefixPath := prefixPath.trans (AllocReadPath.todoStep lexerS3 a vendorKeep m splitYes)
    have argsInputs : Inputs argsStart [("i@1393",u64 cursor),("end@1289",u64 finish)] := by
      have original : Inputs choiceStart [("i@1393",u64 cursor),("end@1289",u64 finish)] := by
        intro nv member
        exact inputs nv (List.mem_cons_of_mem _ member)
      have known := read_path_inputs (t := m) selectPath original (by
        intro nv member
        simp only [List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with rfl | rfl <;> simp [Scan.scanKeep,Scan.scanReadonly])
      exact known
    obtain ⟨argEnv,argRun,argHas⟩ := vendor_args_exec cursor finish
    have protectedArgs := (exec_protect extra Scan.scanKeep scanLineFn.locals CoreRules.Symbolic.noLengths vendorArgs args_avoids _).trans argRun
    obtain ⟨q,argsPath,qLive,qTodo,qAgree⟩ := finite_scalar_stage (c := argsStart) (Split.live_todo mLive _) rfl argsInputs protectedArgs
    have prefixPath := prefixPath.trans (read_path_alloc argsPath (fun _ member => member))
    let callStart := {q with todo := .stmt vendorCall::.stmt vendorResult::.stmt vendorCopy::.stmt vendorAssign::c.todo}
    have splitCall : step lexerS3 q = .next callStart := by rw [←Split.restore_todo qTodo]; rfl
    have prefixPath := prefixPath.trans (AllocReadPath.todoStep lexerS3 a vendorKeep q splitCall)
    have qSource := alloc_path_source prefixPath src
    have qShared : SharedStateAgree scanLineFn callStart.frame callStart.state s.context := by
      obtain ⟨_,_,_,_,frame,_,effect⟩ := prefixPath
      rw [frame]
      exact shared_alloc_read_effect shared (alloc_effect_protect effect (fun n member => effect.params n (vendor_keep_scan n member)))
    let callBase := {callStart with todo := .stmt vendorResult::.stmt vendorCopy::.stmt vendorAssign::c.todo}
    obtain ⟨value,k,call,callFrame,callers,callEffect,result,sourceCall,kShared,kLive,kSrc,guarantee,other⟩ :=
      endpoint_call_joint_view callees a callBase s .vendor cursor finish qSource (Split.live_todo qLive _)
        ordered bound (inputs_of_agrees qAgree argHas) view cursorRead limitRead qShared
    have stronger : AllocReadEffect vendorKeep callBase.frame callBase.state k.state :=
      alloc_effect_protect callEffect (fun name member => by
        simpa only [callFrame] using other name (by
          simp only [vendorKeep,Scan.scanKeep,Scan.scanReadonly,extra,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
          rcases member with ((rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) | rfl) | (rfl | rfl) <;> decide))
    have callPath : AllocReadPath lexerS3 a vendorKeep callStart k := Checked.allocReadPath call callFrame stronger
    have prefixPath := prefixPath.trans callPath
    have kTodo : k.todo = .stmt vendorResult::.stmt vendorCopy::.stmt vendorAssign::c.todo := by cases call.segment <;> assumption
    have resultInput : Inputs k [("$callResult40",u64 value)] := by intro nv member; cases List.mem_singleton.mp member; exact result
    obtain ⟨resultEnv,resultRun,resultHas⟩ := vendor_result_exec value
    have protectedResult := (exec_protect extra Scan.scanKeep scanLineFn.locals CoreRules.Symbolic.noLengths vendorResult result_avoids _).trans resultRun
    obtain ⟨d,resultPath,_,dTodo,dAgree⟩ := finite_scalar_stage kLive kTodo resultInput protectedResult
    have wholePrefix := prefixPath.trans (read_path_alloc resultPath (fun _ member => member))
    have valueSource : ExprPath fullLayouts fullProgram vendorValue s (Val.nat .size value) s := by
      apply ExprPath.conditional test
      simpa only [show ((45#8).toNat == 45) = true from rfl,ite_true,
        show (endpointSurface .vendor).name = "vendor_end" from rfl] using sourceCall
    obtain ⟨t,checked,frame,callers,effect,source,shared,live,src,reads⟩ :=
      vendor_finish_joint a c d s value live src shared wholePrefix dTodo (inputs_of_agrees dAgree resultHas) valueSource
    exact ⟨value,t,checked,frame,callers,effect,source,shared,live,src,reads,guarantee.1,guarantee.2.1⟩
  · have different : byte.toNat ≠ 45 := by
      intro same
      apply dash
      apply BitVec.eq_of_toNat_eq
      exact same
    obtain ⟨env,run,has⟩ := vendor_nondash_exec byte cursor dash
    have protectedRun := (exec_protect extra Scan.scanKeep scanLineFn.locals CoreRules.Symbolic.noLengths vendorCode vendor_avoids _).trans run
    have shortInput : Inputs initial [("c@1484",.bits .w8 byte),("i@1393",u64 cursor)] := by
      intro nv member
      exact inputs nv (List.mem_append_left [("end@1289",u64 finish)] member)
    obtain ⟨t,path,tLive,tTodo,agree⟩ := finite_scalar_stage (c := initial) (Split.live_todo live _) rfl shortInput protectedRun
    have path := read_path_alloc path (fun _ member => member)
    have data := path
    obtain ⟨_,_,_,_,frame,callers,effect⟩ := data
    have valueSource : ExprPath fullLayouts fullProgram vendorValue s (Val.nat .size cursor) s := by
      apply ExprPath.conditional test
      simpa only [show (byte.toNat == 45) = false from by simp [different],Bool.false_eq_true,ite_false] using (ExprPath.var (layouts := fullLayouts) (p := fullProgram) cursorRead)
    exact ⟨cursor,t,alloc_checked_normal path tTodo,frame,callers,effect,vendor_source valueSource,
      shared_alloc_read_effect (vendor_source_effect.shared_scan (by simp) (by simp) shared)
        (alloc_effect_protect effect (fun n member => effect.params n (vendor_keep_scan n member))),
      tLive,alloc_path_source path src,inputs_of_agrees agree has,Nat.le_refl _,ordered⟩

#print axioms vendor_prelude_joint
end S6.ScanLine
