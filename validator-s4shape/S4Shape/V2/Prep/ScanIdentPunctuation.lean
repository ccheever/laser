import S4Shape.V2.Prep.ScanIdentEndpoints

-- @ref LLP 0002.003#118-s4-the-route — retain call coverage through the frozen identifier and punctuation route without changing S3's executions or contracts.
namespace S4Shape.Callee.ScanCoverage.Ident
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules Scan ScanSplit ScanSplit.IdentPunct
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false
variable {accept : Config → Prop}
variable (ordinary : ∀ point, ¬ Relevant point → accept point)
include ordinary

theorem punct_finish (a : EntryInput)  (c : Config) (initial current : LexState)
    (start finish cursor available code : Nat) (byte : BitVec 8) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c) (inv : ScanInvariant a c initial current start finish cursor available)
    (flags : ScanFlags initial current) (bounds : initial.depth ≤ start ∧ initial.base ≤ start)
    (carried : Inputs c (carry byte cursor finish (cursor-initial.base+1)))
    (kindInput : Inputs c [("kind@1773",u32 code)]) (kindBound : code ≤ 41)
    (advance : cursor < cursor+punctStep code) (nextBound : cursor+punctStep code ≤ finish)
    (safe : safeResult .add .unsigned (u64 cursor) (u64 (punctStep code)) 0 9007199254740991 = .ok true)
    (todo : c.todo = .stmt punctuationLast::commitTasks (marker finish cursor rest))
    (commit : Commit.CommitCovered accept a initial start finish available) :
    ∃ t, Path accept a initial start finish c t ∧ Advanced a initial start finish cursor available rest t := by
  have maxInput : a.n ≤ 16777214 := inv.1.1.1.1
  have arithmetic := inv
  obtain ⟨_,_,_,_,ordered,_,finishBound,_,_,_,_,depthCharge,_⟩ := arithmetic
  have depthRoom : current.depth+1 ≤ 16777214 := by have := bounds.1; omega
  let xs : CoreRules.Symbolic.Env := [("kind@1773",u32 code)]
  change c.todo = .stmt punctLast::commitTasks (marker finish cursor rest) at todo
  have p0 := seq_path (ordinary := ordinary) a c initial start finish punctAdvancePrep punctAdvanceTail
    (commitTasks (marker finish cursor rest)) live (by simpa only [punctLast_shape] using todo)
  let c0 := { c with todo := .stmt punctAdvancePrep::.stmt punctAdvanceTail::commitTasks (marker finish cursor rest) }
  have input : Inputs c0 [("i@1393",u64 cursor),("kind@1773",u32 code)] := by
    intro nv hm; simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl
    · exact inv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 _ (by simp)
    · exact kindInput ("kind@1773",u32 code) (by simp)
  obtain ⟨env,exec,has⟩ := punct_advance_prep_exec cursor code kindBound
  obtain ⟨q,pPrep,qLive,qInv,qCarry,qAgree,qTodo⟩ := scalar_carried (ordinary := ordinary) a c0 initial current start finish cursor available
    (cursor-initial.base+1) byte xs punctAdvancePrep (.stmt punctAdvanceTail::commitTasks (marker finish cursor rest)) _ env
    (Split.live_todo live _) inv (carried.join kindInput) input rfl
    (by simp [Avoids,argsExtra,extra,xs,punctAdvancePrep_shape]) exec
  have prepInputs := inputs_of_agrees qAgree has
  have p1 := seq_path (ordinary := ordinary) a q initial start finish punctAdd punctDepth (commitTasks (marker finish cursor rest)) qLive
    (by simpa only [punctAdvanceTail_shape] using qTodo)
  let q0 := { q with todo := .stmt punctAdd::.stmt punctDepth::commitTasks (marker finish cursor rest) }
  have addInput : Inputs q0 [("$compoundPlace381",u64 cursor),("$assignmentRhs385",u64 (punctStep code))] := by
    intro nv hm; simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl
    · exact prepInputs ("$compoundPlace381",u64 cursor) (by simp)
    · exact prepInputs ("$assignmentRhs385",u64 (punctStep code)) (by simp)
  obtain ⟨addEnv,addExec,addHas⟩ := punct_add_exec cursor (punctStep code) safe
  obtain ⟨r,pAdd,rLive,rFrame,rEff,rAgree,rTodo⟩ := pure_path (ordinary := ordinary) a (postRO++["s@1319.depth","kind@1773"])
    (by intro n hn; exact List.mem_append_left _ (protects_post n hn)) q0 initial start finish punctAdd
    (.stmt punctDepth::commitTasks (marker finish cursor rest)) _ addEnv (Split.live_todo qLive _) (agrees_of_inputs addInput) rfl addExec
  have qFixed : Inputs q0 [("c@1484",.bits .w8 byte),("s@1319.depth",u64 current.depth),("kind@1773",u32 code)] := by
    intro nv hm; simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl | rfl
    · exact qCarry ("c@1484",.bits .w8 byte) (by simp [carry])
    · exact qInv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 _ (by simp [LexState.values])
    · exact prepInputs ("kind@1773",u32 code) (by simp)
  have rFixed := inputs_local qFixed rFrame rEff (by
    intro nv hm; simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl | rfl <;> simp [postRO,extra,scanReadonly])
  have rAdvance : Inputs r [("i@1393",u64 (cursor+punctStep code)),("kind@1773",u32 code)] := by
    have assigned := inputs_of_agrees rAgree addHas
    intro nv hm; simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl
    · exact assigned ("i@1393",u64 (cursor+punctStep code)) (by simp)
    · exact rFixed ("kind@1773",u32 code) (by simp)
  have p2 := seq_path (ordinary := ordinary) a r initial start finish punctOpen punctClose (commitTasks (marker finish cursor rest)) rLive
    (by simpa only [punctDepth_shape] using rTodo)
  let r0 := { r with todo := .stmt punctOpen::.stmt punctClose::commitTasks (marker finish cursor rest) }
  let depthRO := postRO++["i@1393","kind@1773"]
  have openInput : Inputs r0 [("c@1484",.bits .w8 byte),("s@1319.depth",u64 current.depth)] := by
    intro nv hm; simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl
    · exact rFixed ("c@1484",.bits .w8 byte) (by simp)
    · exact rFixed ("s@1319.depth",u64 current.depth) (by simp)
  obtain ⟨openEnv,openExec,openHas⟩ := open_exec byte current.depth depthRoom
  have openRun := (exec_protect ["i@1393","kind@1773"] postRO LaserFragment.fn_934.locals CoreRules.Symbolic.noLengths punctOpen
    (by simp [Avoids,punctOpen_shape,punctOpenPrep_shape,punctOpenYes_shape,punctOk_shape]) _).trans openExec
  obtain ⟨s,pOpen,sLive,sFrame,sEff,sAgree,sTodo⟩ := pure_path (ordinary := ordinary) a depthRO
    (by intro n hn; exact List.mem_append_left _ (protects_post n hn)) r0 initial start finish punctOpen
    (.stmt punctClose::commitTasks (marker finish cursor rest)) _ openEnv (Split.live_todo rLive _) (agrees_of_inputs openInput) rfl openRun
  have sAdvance := inputs_local rAdvance sFrame sEff (by
    intro nv hm; simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl <;> simp [depthRO])
  have closeInput : Inputs s [("c@1484",.bits .w8 byte),("s@1319.depth",u64 (opened byte current.depth))] := by
    have d := inputs_of_agrees sAgree openHas
    intro nv hm; simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl
    · have x := inputs_local (xs := [("c@1484",.bits .w8 byte)])
        (by intro nv hm; simp only [List.mem_singleton] at hm; subst nv; exact rFixed ("c@1484",.bits .w8 byte) (by simp))
        sFrame sEff (by simp [depthRO,postRO,extra])
      exact x ("c@1484",.bits .w8 byte) (by simp)
    · exact d ("s@1319.depth",u64 (opened byte current.depth)) (by simp)
  obtain ⟨closeEnv,closeExec,closeHas⟩ := close_exec byte (opened byte current.depth)
    (by have h := (depth_bounds byte current.depth).1; omega)
  have closeRun := (exec_protect ["i@1393","kind@1773"] postRO LaserFragment.fn_934.locals CoreRules.Symbolic.noLengths punctClose
    (by simp [Avoids,punctClose_shape,punctClosePrep_shape,punctCloseYes_shape,punctOk_shape]) _).trans closeExec
  obtain ⟨t,pClose,tLive,tFrame,tEff,tAgree,tTodo⟩ := pure_path (ordinary := ordinary) a depthRO
    (by intro n hn; exact List.mem_append_left _ (protects_post n hn)) s initial start finish punctClose
    (commitTasks (marker finish cursor rest)) _ closeEnv sLive (agrees_of_inputs closeInput) sTodo closeRun
  have tAdvance := inputs_local sAdvance tFrame tEff (by
    intro nv hm; simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl <;> simp [depthRO])
  have tDepth := inputs_of_agrees tAgree closeHas
  have rEff' : CoreRules.LocalEffect q.frame postRO q.state r.state := rEff.restrict (by intro n hn; exact List.mem_append_left _ hn)
  have sEff' : CoreRules.LocalEffect q.frame postRO r.state s.state := by
    simpa only [r0,rFrame,q0] using sEff.restrict (smaller := postRO) (by intro n hn; exact List.mem_append_left _ hn)
  have tEff' : CoreRules.LocalEffect q.frame postRO s.state t.state := by
    simpa only [sFrame,r0,rFrame,q0] using tEff.restrict (smaller := postRO) (by intro n hn; exact List.mem_append_left _ hn)
  have frame : t.frame = q.frame := tFrame.trans (sFrame.trans rFrame)
  have newReads : Inputs t [("i@1393",u64 (cursor+punctStep code)),("kind@1773",u32 code),
      ("s@1319.depth",u64 (closed byte (opened byte current.depth)))] := by
    intro nv hm; simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl | rfl
    · exact tAdvance ("i@1393",u64 (cursor+punctStep code)) (by simp)
    · exact tAdvance ("kind@1773",u32 code) (by simp)
    · exact tDepth ("s@1319.depth",u64 (closed byte (opened byte current.depth))) (by simp)
  have candidate := candidate_local a q t initial current start finish cursor (cursor+punctStep code) available code
    (closed byte (opened byte current.depth)) byte qInv flags bounds tLive frame (rEff'.trans (sEff'.trans tEff'))
      qCarry.append.1 newReads advance nextBound kindBound (depth_bounds byte current.depth).2
  obtain ⟨u,pCommit,uInv,uFlags,uEnd,uTodo⟩ := commit q t current cursor (cursor+punctStep code) code
    (closed byte (opened byte current.depth)) rest candidate tTodo
  have path := p0.trans pPrep
  have path := path.trans p1
  have path := path.trans pAdd
  have path := path.trans p2
  have path := path.trans pOpen
  have path := path.trans pClose
  exact ⟨u,path.trans pCommit,completedToken current code (closed byte (opened byte current.depth)),cursor+punctStep code,
    uInv,uFlags,uEnd,uTodo,advance⟩


theorem punctuation_path (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (initial current : LexState) (start finish cursor available : Nat) (byte : BitVec 8) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c) (inv : ScanInvariant a c initial current start finish cursor available)
    (flags : ScanFlags initial current) (bounds : initial.depth ≤ start ∧ initial.base ≤ start)
    (inside : cursor < finish) (carried : Inputs c (carry byte cursor finish (cursor-initial.base+1)))
    (todo : c.todo = .stmt punctuationBody::commitTasks (marker finish cursor rest))
    (commit : Commit.CommitCovered accept a initial start finish available) :
    ∃ t, Path accept a initial start finish c t ∧
      (Failure a initial start finish available t ∨ Advanced a initial start finish cursor available rest t) := by
  let ending := commitTasks (marker finish cursor rest)
  have p0 := seq_path (ordinary := ordinary) a c initial start finish punctFirst punctLast ending live
    (by change c.todo = .stmt punctSyntax::ending at todo; simpa only [punctSyntax_shape] using todo)
  let c0 := { c with todo := .stmt punctFirst::.stmt punctLast::ending }
  have p1 := seq_path (ordinary := ordinary) a c0 initial start finish punctArguments punctCallAndCheck (.stmt punctLast::ending)
    (Split.live_todo live _) (by rw [←punctFirst_shape])
  let c1 := { c with todo := .stmt punctArguments::.stmt punctCallAndCheck::.stmt punctLast::ending }
  have p2 := seq_path (ordinary := ordinary) a c1 initial start finish punctLeft punctLookPair (.stmt punctCallAndCheck::.stmt punctLast::ending)
    (Split.live_todo live _) (by rw [←punctArguments_shape])
  let c2 := { c with todo := .stmt punctLeft::.stmt punctLookPair::.stmt punctCallAndCheck::.stmt punctLast::ending }
  have byteInput : Inputs c2 [("c@1484",.bits .w8 byte)] := by
    intro nv hm; simp only [List.mem_singleton] at hm; subst nv; exact carried ("c@1484",.bits .w8 byte) (by simp [carry])
  obtain ⟨env,exec,has⟩ := punct_left_exec byte
  obtain ⟨p,pLeft,pLive,pInv,pCarry,pAgree,pTodo⟩ := route_scalar (ordinary := ordinary) a c2 initial current start finish cursor available
    (cursor-initial.base+1) byte punctLeft (.stmt punctLookPair::.stmt punctCallAndCheck::.stmt punctLast::ending)
    _ env (Split.live_todo live _) inv carried byteInput rfl (by simp [Avoids,extra,punctLeft_shape]) exec
  have p3 := seq_path (ordinary := ordinary) a p initial start finish punctLook punctRight (.stmt punctCallAndCheck::.stmt punctLast::ending) pLive
    (by simpa only [punctLookPair_shape] using pTodo)
  let p0c := { p with todo := .stmt punctLook::.stmt punctRight::.stmt punctCallAndCheck::.stmt punctLast::ending }
  let xs : CoreRules.Symbolic.Env := [("$callArgument366",.bits .w8 byte)]
  have withLeft := pCarry.join (inputs_of_agrees pAgree has)
  obtain ⟨q,right,pLook,qLive,qInv,qCarry,qRead,lookGuarantee,qTodo⟩ := lookahead_path (ordinary := ordinary) a p0c initial current
    start finish cursor available (cursor-initial.base+1) byte byte (.stmt punctRight::.stmt punctCallAndCheck::.stmt punctLast::ending)
    (Split.live_todo pLive _) pInv inside withLeft rfl
  obtain ⟨env1,exec1,has1⟩ := punct_right_exec right
  obtain ⟨r,pRight,rLive,rInv,rCarry,rAgree,rTodo⟩ := scalar_carried (ordinary := ordinary) a q initial current start finish cursor available
    (cursor-initial.base+1) byte xs punctRight (.stmt punctCallAndCheck::.stmt punctLast::ending)
    _ env1 qLive qInv qCarry qRead qTodo (by simp [Avoids,argsExtra,extra,xs,punctRight_shape]) exec1
  have args : Inputs r [(punctuationSite.leftArgument,.bits .w8 byte),(punctuationSite.rightArgument,.bits .w8 right)] := by
    have rightRead := inputs_of_agrees rAgree has1
    intro nv hm; simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl
    · exact rCarry ("$callArgument366",.bits .w8 byte) (by simp [xs,punctuationSite])
    · exact rightRead ("$callArgument376",.bits .w8 right) (by simp [punctuationSite])
  have p4 := seq_path (ordinary := ordinary) a r initial start finish punctCallPair punctCheckPair (.stmt punctLast::ending) rLive
    (by simpa only [punctCallAndCheck_shape] using rTodo)
  let r0 := { r with todo := .stmt punctCallPair::.stmt punctCheckPair::.stmt punctLast::ending }
  have p5 := seq_path (ordinary := ordinary) a r0 initial start finish punctCall punctResult (.stmt punctCheckPair::.stmt punctLast::ending)
    (Split.live_todo rLive _) (by rw [←punctCallPair_shape])
  let r1 := { r with todo := .stmt punctCall::.stmt punctResult::.stmt punctCheckPair::.stmt punctLast::ending }
  let callRest := .stmt punctResult::.stmt punctCheckPair::.stmt punctLast::ending
  let callBase := { r1 with todo := callRest }
  obtain ⟨k,called,kLive,kInv,kEffect,result,codeBound,twoByte,reads,pCall⟩ := punctuation_preserves_scan (ordinary := ordinary) a helpers callBase initial current
    start finish cursor available byte right (Split.live_todo rLive _) rInv args
  have callEq : punctCall = punctuationStatement := rfl
  change Path accept a initial start finish r1 k at pCall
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
  obtain ⟨l,pResult,lLive,lInv,lCarry,lAgree,lTodo⟩ := route_scalar (ordinary := ordinary) a k initial current start finish cursor available
    (cursor-initial.base+1) byte punctResult (.stmt punctCheckPair::.stmt punctLast::ending) _ env2 kLive kInv kCarry resultInput kTodo
    (by simp [Avoids,extra,punctResult_shape]) exec2
  have p6 := seq_path (ordinary := ordinary) a l initial start finish punctKind punctCheck (.stmt punctLast::ending) lLive
    (by simpa only [punctCheckPair_shape] using lTodo)
  let l0 := { l with todo := .stmt punctKind::.stmt punctCheck::.stmt punctLast::ending }
  obtain ⟨env3,exec3,has3⟩ := punct_kind_exec code
  obtain ⟨m,pKind,mLive,mInv,mCarry,mAgree,mTodo⟩ := route_scalar (ordinary := ordinary) a l0 initial current start finish cursor available
    (cursor-initial.base+1) byte punctKind (.stmt punctCheck::.stmt punctLast::ending) _ env3 (Split.live_todo lLive _) lInv lCarry
    (inputs_of_agrees lAgree has2) rfl (by simp [Avoids,extra,punctKind_shape]) exec3
  let ys : CoreRules.Symbolic.Env := [("kind@1773",u32 code)]
  have mKind := inputs_of_agrees mAgree has3
  obtain ⟨env4,exec4,test4⟩ := punct_check_exec code codeBound
  obtain ⟨v,pCheck,vLive,vInv,vCarry,vAgree,vTodo⟩ := select_carried (ordinary := ordinary) a m initial current start finish cursor available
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
    obtain ⟨w,pSkip,wLive,wInv,wCarry,wAgree,wTodo⟩ := scalar_carried (ordinary := ordinary) a v initial current start finish cursor available
      (cursor-initial.base+1) byte ys .skip (.stmt punctLast::ending) [] [] vLive vInv vCarry noneInput
      (by simpa only [zero,decide_false,Bool.false_eq_true,ite_false,punctOk_shape] using vTodo) (by trivial) rfl
    have finishBound : finish ≤ a.n := inv.2.2.2.2.2.2.1
    have maxInput : a.n ≤ 16777214 := inv.1.1.1.1
    obtain ⟨advance,nextBound,safe⟩ := punctuation_cursor_progress a p0c.state.mem cursor finish byte right inside finishBound maxInput
      lookGuarantee zero twoByte
    obtain ⟨t,pFinish,advanced⟩ := punct_finish (ordinary := ordinary) (commit := commit) a w initial current start finish cursor available code byte rest
      wLive wInv flags bounds wCarry.append.1 wCarry.append.2 codeBound advance nextBound safe wTodo
    exact ⟨t,prefixPath.trans (pSkip.trans pFinish),Or.inr advanced⟩



end S4Shape.Callee.ScanCoverage.Ident
