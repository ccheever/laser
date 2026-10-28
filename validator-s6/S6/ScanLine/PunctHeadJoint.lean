import S6.ScanLine.PunctHeadSource
import S6.ScanLine.AllocIR

/-!
[inferred] The punctuation ingress checks argument reads, its assumed call,
kind assignment and refusal selector at their real IR continuations.
-- @ref LLP 0002.003.001#8-the-s6-pilot — punctuation ingress without branch histories.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open ScanSplit.IdentPunct
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

private theorem result_avoids : Avoids extra punctResult := by simp [Avoids,extra,punctResult_shape]
private theorem kind_avoids : Avoids extra punctKind := by simp [Avoids,extra,punctKind_shape]
private theorem check_avoids : Avoids extra punctCheckPrep := by simp [Avoids,extra,punctCheckPrep_shape]

theorem punct_head_joint (callees : Callees) (a : EntryInput) (c : Config) (s : Scope)
    (cursor finish : Nat) (byte : BitVec 8) (live : LiveFrame scanLineFn c) (src : Source a c)
    (inputs : Inputs c [("c@1484",.bits .w8 byte),("i@1393",u64 cursor),("end@1289",u64 finish)])
    (header : CursorScope a s cursor finish)
    (byteRead : machineRead s.context s.loans "c" = .ok (Val.nat .u8 byte.toNat))
    (shared : SharedStateAgree scanLineFn c.frame c.state s.context)
    (ordered : cursor ≤ finish) (bound : finish ≤ a.n) :
    let right := punctNext a c.state.mem cursor finish
    let code := punctCode byte.toNat right.toNat
    ∃ t, AllocReadPath lexerS3 a vendorKeep {c with todo := .stmt punctSyntax::c.todo} t ∧
      t.todo = .stmt (if code = 0 then punctRefuse else punctOk)::.stmt punctLast::c.todo ∧
      Prefix fullLayouts fullProgram punctHeadSource s (punctHeadFlow code) (punctKindScope s code) ∧
      SharedStateAgree scanLineFn c.frame t.state (punctKindScope s code).context ∧
      LiveFrame scanLineFn t ∧ Source a t ∧
      t.frame.read t.state "kind@1773" = .ok (u32 code) ∧
      code ≤ 41 ∧ (0 < code → code ≤ 22 → right ≠ 0) := by
  dsimp only
  let right := punctNext a c.state.mem cursor finish
  let code := punctCode byte.toNat right.toNat
  let initial := {c with todo := .stmt punctSyntax::c.todo}
  let firstStart := {c with todo := .stmt punctFirst::.stmt punctLast::c.todo}
  have firstStep : step lexerS3 initial = .next firstStart := rfl
  have prefixPath := AllocReadPath.todoStep lexerS3 a vendorKeep initial firstStep
  let argsStart := {c with todo := .stmt punctArguments::.stmt punctCallAndCheck::.stmt punctLast::c.todo}
  have argsStep : step lexerS3 firstStart = .next argsStart := rfl
  have prefixPath := prefixPath.trans (AllocReadPath.todoStep lexerS3 a vendorKeep firstStart argsStep)
  obtain ⟨argEnv,argRun,leftKnown,rightKnown⟩ := punct_arguments_certificate a c.state.mem cursor finish byte src.1.1.1 ordered bound
  obtain ⟨m,argsPath,mLive,mSrc,mTodo,mAgree⟩ := finite_read_stage (c := argsStart) (Split.live_todo live _) src rfl inputs argRun
  have prefixPath := prefixPath.trans (read_path_alloc argsPath (fun _ member => member))
  let pairStart := {m with todo := .stmt punctCallPair::.stmt punctCheckPair::.stmt punctLast::c.todo}
  have pairStep : step lexerS3 m = .next pairStart := by rw [←Split.restore_todo mTodo]; rfl
  have prefixPath := prefixPath.trans (AllocReadPath.todoStep lexerS3 a vendorKeep m pairStep)
  let callStart := {m with todo := .stmt punctCall::.stmt punctResult::.stmt punctCheckPair::.stmt punctLast::c.todo}
  have callStep : step lexerS3 pairStart = .next callStart := rfl
  have prefixPath := prefixPath.trans (AllocReadPath.todoStep lexerS3 a vendorKeep pairStart callStep)
  have callShared : SharedStateAgree scanLineFn callStart.frame callStart.state s.context := by
    obtain ⟨_,_,_,_,frame,_,effect⟩ := prefixPath
    rw [frame]
    exact shared_alloc_read_effect shared (alloc_effect_protect effect (fun n member => effect.params n (vendor_keep_scan n member)))
  let callBase := {callStart with todo := .stmt punctResult::.stmt punctCheckPair::.stmt punctLast::c.todo}
  have callInputs : Inputs callBase [(Scan.punctuationSite.leftArgument,.bits .w8 byte),(Scan.punctuationSite.rightArgument,.bits .w8 right)] := by
    intro nv member
    rcases List.mem_cons.mp member with rfl | member
    · exact mAgree _ _ leftKnown
    · cases List.mem_singleton.mp member
      exact mAgree _ _ rightKnown
  have rightSource : ExprPath fullLayouts fullProgram punctLookExpr s (Val.nat .u8 right.toNat) s := by
    simpa only [right,shared.1] using punct_look_source header ordered bound
  obtain ⟨k,call,callFrame,callers,callEffect,result,sourceCall,kShared,kLive,codeBound,twoByte,other⟩ :=
    punct_call_joint callees a callBase s byte right (Split.live_todo mLive _) callInputs (ExprPath.var byteRead) rightSource callShared
  have stronger : AllocReadEffect vendorKeep callBase.frame callBase.state k.state :=
    alloc_effect_protect callEffect (fun name member => by
      simpa only [callFrame] using other name (by
        simp only [vendorKeep,Scan.scanKeep,Scan.scanReadonly,extra,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with ((rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) | rfl) | (rfl | rfl) <;> decide))
  have callPath : AllocReadPath lexerS3 a vendorKeep callStart k := Checked.allocReadPath call callFrame stronger
  have prefixPath := prefixPath.trans callPath
  have kTodo : k.todo = .stmt punctResult::.stmt punctCheckPair::.stmt punctLast::c.todo := by cases call.segment <;> assumption
  have resultInput : Inputs k [("$callResult377",u32 code)] := by intro nv member; cases List.mem_singleton.mp member; exact result
  obtain ⟨resultEnv,resultRun,resultHas⟩ := punct_result_exec code
  have protectedResult := (exec_protect extra Scan.scanKeep scanLineFn.locals CoreRules.Symbolic.noLengths punctResult result_avoids _).trans resultRun
  obtain ⟨l,resultPath,lLive,lTodo,lAgree⟩ := finite_scalar_stage kLive kTodo resultInput protectedResult
  have prefixPath := prefixPath.trans (read_path_alloc resultPath (fun _ member => member))
  let kindStart := {l with todo := .stmt punctKind::.stmt punctCheck::.stmt punctLast::c.todo}
  have kindStep : step lexerS3 l = .next kindStart := by rw [←Split.restore_todo lTodo]; rfl
  have prefixPath := prefixPath.trans (AllocReadPath.todoStep lexerS3 a vendorKeep l kindStep)
  obtain ⟨kindEnv,kindRun,kindHas⟩ := punct_kind_exec code
  have protectedKind := (exec_protect extra Scan.scanKeep scanLineFn.locals CoreRules.Symbolic.noLengths punctKind kind_avoids _).trans kindRun
  obtain ⟨n,kindPath,nLive,nTodo,nAgree⟩ := finite_scalar_stage (c := kindStart) (Split.live_todo lLive _) rfl (inputs_of_agrees lAgree resultHas) protectedKind
  have prefixPath := prefixPath.trans (read_path_alloc kindPath (fun _ member => member))
  obtain ⟨checkEnv,checkRun,checkTest⟩ := punct_check_exec code codeBound
  have protectedCheck := (exec_protect (extra++["kind@1773"]) Scan.scanKeep scanLineFn.locals CoreRules.Symbolic.noLengths punctCheckPrep
    (by simp [Avoids,extra,punctCheckPrep_shape]) _).trans checkRun
  obtain ⟨t,checkPath,tLive,tTodo,tAgree⟩ := scalar_select_stage (c := n) (yes := punctRefuse) (no := punctOk)
    (tail := .stmt punctLast::c.todo) nLive (by simpa only [punctCheck_shape] using nTodo)
    (inputs_of_agrees nAgree kindHas) protectedCheck checkTest
  have whole := prefixPath.trans (read_path_alloc checkPath (fun _ member => List.mem_append_left ["kind@1773"] member))
  have data := whole
  obtain ⟨_,_,_,_,frame,_,effect⟩ := data
  have sourcePrefix := punct_head_source header codeBound sourceCall
  have afterKind : Inputs t [("kind@1773",u32 code)] := read_path_inputs checkPath (inputs_of_agrees nAgree kindHas)
    (by intro nv member; cases List.mem_singleton.mp member; simp [extra])
  refine ⟨t,whole,?_,sourcePrefix,?_,tLive,alloc_path_source whole src,afterKind ("kind@1773",u32 code) (by simp),codeBound,twoByte⟩
  · simpa only [decide_eq_true_eq] using tTodo
  · exact shared_alloc_read_effect (punct_kind_effect.shared_scan (by simp) (by simp) shared)
      (alloc_effect_protect effect (fun n member => effect.params n (vendor_keep_scan n member)))

#print axioms punct_head_joint
end S6.ScanLine
