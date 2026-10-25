import Validator.Showcase.LexerCore.ScanIdentPunct.Lookahead
import Validator.Showcase.LexerCore.ScanIdentPunct.PunctFinish

/-!
[inferred] Complete punctuation path, including the actual zero-kind return.
The nonzero path pays the one/two-byte charge and delegates only Candidate.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — punctuation refusal, depth and emission join.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem punctuation_path (a : EntryInput) (helpers : HelperSummaries a) (commit : CommitCorrect a)
    (c : Config) (initial current : LexState) (start finish cursor available : Nat) (byte : BitVec 8) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c) (inv : ScanInvariant a c initial current start finish cursor available)
    (flags : ScanFlags initial current) (bounds : initial.depth ≤ start ∧ initial.base ≤ start)
    (inside : cursor < finish) (carried : Inputs c (carry byte cursor finish (cursor-initial.base+1)))
    (todo : c.todo = .stmt punctuationBody::commitTasks (marker finish cursor rest)) :
    ∃ t, Path a initial start finish c t ∧
      (Failure a initial start finish available t ∨ Advanced a initial start finish cursor available rest t) := by
  let ending := commitTasks (marker finish cursor rest)
  have p0 := seq_path a c initial start finish punctFirst punctLast ending live
    (by change c.todo = .stmt punctSyntax::ending at todo; simpa only [punctSyntax_shape] using todo)
  let c0 := { c with todo := .stmt punctFirst::.stmt punctLast::ending }
  have p1 := seq_path a c0 initial start finish punctArguments punctCallAndCheck (.stmt punctLast::ending)
    (Split.live_todo live _) (by rw [←punctFirst_shape])
  let c1 := { c with todo := .stmt punctArguments::.stmt punctCallAndCheck::.stmt punctLast::ending }
  have p2 := seq_path a c1 initial start finish punctLeft punctLookPair (.stmt punctCallAndCheck::.stmt punctLast::ending)
    (Split.live_todo live _) (by rw [←punctArguments_shape])
  let c2 := { c with todo := .stmt punctLeft::.stmt punctLookPair::.stmt punctCallAndCheck::.stmt punctLast::ending }
  have byteInput : Inputs c2 [("c@1484",.bits .w8 byte)] := by
    intro nv hm; simp only [List.mem_singleton] at hm; subst nv; exact carried ("c@1484",.bits .w8 byte) (by simp [carry])
  obtain ⟨env,exec,has⟩ := punct_left_exec byte
  obtain ⟨p,pLeft,pLive,pInv,pCarry,pAgree,pTodo⟩ := route_scalar a c2 initial current start finish cursor available
    (cursor-initial.base+1) byte punctLeft (.stmt punctLookPair::.stmt punctCallAndCheck::.stmt punctLast::ending)
    _ env (Split.live_todo live _) inv carried byteInput rfl (by simp [Avoids,extra,punctLeft_shape]) exec
  have p3 := seq_path a p initial start finish punctLook punctRight (.stmt punctCallAndCheck::.stmt punctLast::ending) pLive
    (by simpa only [punctLookPair_shape] using pTodo)
  let p0c := { p with todo := .stmt punctLook::.stmt punctRight::.stmt punctCallAndCheck::.stmt punctLast::ending }
  let xs : Env := [("$callArgument366",.bits .w8 byte)]
  have withLeft := pCarry.join (inputs_of_agrees pAgree has)
  obtain ⟨q,right,pLook,qLive,qInv,qCarry,qRead,lookGuarantee,qTodo⟩ := lookahead_path a p0c initial current
    start finish cursor available (cursor-initial.base+1) byte byte (.stmt punctRight::.stmt punctCallAndCheck::.stmt punctLast::ending)
    (Split.live_todo pLive _) pInv inside withLeft rfl
  obtain ⟨env1,exec1,has1⟩ := punct_right_exec right
  obtain ⟨r,pRight,rLive,rInv,rCarry,rAgree,rTodo⟩ := scalar_carried a q initial current start finish cursor available
    (cursor-initial.base+1) byte xs punctRight (.stmt punctCallAndCheck::.stmt punctLast::ending)
    _ env1 qLive qInv qCarry qRead qTodo (by simp [Avoids,argsExtra,extra,xs,punctRight_shape]) exec1
  have args : Inputs r [(punctuationSite.leftArgument,.bits .w8 byte),(punctuationSite.rightArgument,.bits .w8 right)] := by
    have rightRead := inputs_of_agrees rAgree has1
    intro nv hm; simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl
    · exact rCarry ("$callArgument366",.bits .w8 byte) (by simp [xs,punctuationSite])
    · exact rightRead ("$callArgument376",.bits .w8 right) (by simp [punctuationSite])
  have p4 := seq_path a r initial start finish punctCallPair punctCheckPair (.stmt punctLast::ending) rLive
    (by simpa only [punctCallAndCheck_shape] using rTodo)
  let r0 := { r with todo := .stmt punctCallPair::.stmt punctCheckPair::.stmt punctLast::ending }
  have p5 := seq_path a r0 initial start finish punctCall punctResult (.stmt punctCheckPair::.stmt punctLast::ending)
    (Split.live_todo rLive _) (by rw [←punctCallPair_shape])
  let r1 := { r with todo := .stmt punctCall::.stmt punctResult::.stmt punctCheckPair::.stmt punctLast::ending }
  let callRest := .stmt punctResult::.stmt punctCheckPair::.stmt punctLast::ending
  let callBase := { r1 with todo := callRest }
  obtain ⟨k,called,kLive,kInv,kEffect,result,codeBound,twoByte,reads⟩ := punctuation_preserves_scan a helpers callBase initial current
    start finish cursor available byte right (Split.live_todo rLive _) rInv args
  have callEq : punctCall = punctuationStatement := rfl
  have pCall := checked_path a r1 k initial start finish punctuationStatement callRest (by rw [←callEq]) called kEffect
  have kTodo : k.todo = callRest := by cases called.segment <;> assumption
  have kCarry : Inputs k (carry byte cursor finish (cursor-initial.base+1)) := by
    apply rCarry.append.1.congr kEffect.1
    intro name value hm
    apply reads name
    simp [carry,punctuationSite] at hm ⊢
    rcases hm with ⟨rfl,_⟩ | ⟨rfl,_⟩ | ⟨rfl,_⟩ | ⟨rfl,_⟩ <;> decide
  let code := punctCode byte.toNat right.toNat
  have resultInput : Inputs k [("$callResult377",u32 code)] := by
    intro nv hm; simp only [List.mem_singleton] at hm; subst nv; exact result
  obtain ⟨env2,exec2,has2⟩ := punct_result_exec code
  obtain ⟨l,pResult,lLive,lInv,lCarry,lAgree,lTodo⟩ := route_scalar a k initial current start finish cursor available
    (cursor-initial.base+1) byte punctResult (.stmt punctCheckPair::.stmt punctLast::ending) _ env2 kLive kInv kCarry resultInput kTodo
    (by simp [Avoids,extra,punctResult_shape]) exec2
  have p6 := seq_path a l initial start finish punctKind punctCheck (.stmt punctLast::ending) lLive
    (by simpa only [punctCheckPair_shape] using lTodo)
  let l0 := { l with todo := .stmt punctKind::.stmt punctCheck::.stmt punctLast::ending }
  obtain ⟨env3,exec3,has3⟩ := punct_kind_exec code
  obtain ⟨m,pKind,mLive,mInv,mCarry,mAgree,mTodo⟩ := route_scalar a l0 initial current start finish cursor available
    (cursor-initial.base+1) byte punctKind (.stmt punctCheck::.stmt punctLast::ending) _ env3 (Split.live_todo lLive _) lInv lCarry
    (inputs_of_agrees lAgree has2) rfl (by simp [Avoids,extra,punctKind_shape]) exec3
  let ys : Env := [("kind@1773",u32 code)]
  have mKind := inputs_of_agrees mAgree has3
  obtain ⟨env4,exec4,test4⟩ := punct_check_exec code codeBound
  obtain ⟨v,pCheck,vLive,vInv,vCarry,vAgree,vTodo⟩ := select_carried a m initial current start finish cursor available
    (cursor-initial.base+1) byte ys punctCheckPrep
      (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft379") (.local "$equalityRight380")))
      punctRefuse punctOk (decide (code = 0)) (.stmt punctLast::ending) _ env4 mLive mInv (mCarry.join mKind) mKind
      (by simpa only [punctCheck_shape] using mTodo) (by simp [Avoids,argsExtra,extra,ys,punctCheckPrep_shape]) exec4 test4
  have prefixPath := p0.trans p1
  have prefixPath := prefixPath.trans p2
  have prefixPath := prefixPath.trans pLeft
  have prefixPath := prefixPath.trans p3
  have prefixPath := prefixPath.trans pLook
  have prefixPath := prefixPath.trans pRight
  have prefixPath := prefixPath.trans p4
  have prefixPath := prefixPath.trans p5
  have prefixPath := prefixPath.trans pCall
  have prefixPath := prefixPath.trans pResult
  have prefixPath := prefixPath.trans p6
  have prefixPath := prefixPath.trans pKind
  have prefixPath := prefixPath.trans pCheck
  by_cases zero : code = 0
  · refine ⟨v,prefixPath,Or.inl ⟨current,cursor,7,[.lit (.bits .w32 7)],.stmt punctLast::ending,vInv,flags,by decide,by decide,?_,rfl⟩⟩
    simpa only [zero,decide_true,ite_true,punctRefuse_shape] using vTodo
  · have noneInput : Inputs v [] := by intro nv hm; cases hm
    obtain ⟨w,pSkip,wLive,wInv,wCarry,wAgree,wTodo⟩ := scalar_carried a v initial current start finish cursor available
      (cursor-initial.base+1) byte ys .skip (.stmt punctLast::ending) [] [] vLive vInv vCarry noneInput
      (by simpa only [zero,decide_false,Bool.false_eq_true,ite_false,punctOk_shape] using vTodo) (by trivial) rfl
    have finishBound : finish ≤ a.n := inv.2.2.2.2.2.2.1
    have maxInput : a.n ≤ 16777214 := inv.1.1.1.1
    obtain ⟨advance,nextBound,safe⟩ := punctuation_cursor_progress a p0c.state.mem cursor finish byte right inside finishBound maxInput
      lookGuarantee zero twoByte
    obtain ⟨t,pFinish,advanced⟩ := punct_finish a commit w initial current start finish cursor available code byte rest
      wLive wInv flags bounds wCarry.append.1 wCarry.append.2 codeBound advance nextBound safe wTodo
    exact ⟨t,prefixPath.trans (pSkip.trans pFinish),Or.inr advanced⟩

#print axioms punctuation_path
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
