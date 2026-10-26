import S4Shape.V2.Prep.ScanIdentCalls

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

theorem comment_path (a : EntryInput) (helpers : HelperSummaries a) (c : Config)
    (initial current : LexState) (start finish cursor available : Nat) (byte : BitVec 8) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available) (inside : cursor < finish)
    (input : Inputs c [("c@1484",.bits .w8 byte)])
    (noncomment : byte = 47 → c.state.mem (a.source+BitVec.ofNat 64 (cursor+1)) ≠ 47)
    (todo : c.todo = .stmt Comment.branch::rest) :
    ∃ t, Path accept a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Inputs t [("c@1484",.bits .w8 byte)] ∧ t.todo = rest := by
  by_cases slash : byte = 47
  · subst byte
    let ro := scanKeep++["c@1484"]
    let branchTask := Task.branch (.local "$shortCircuitResult18") .breakLoop .skip
    have admin := ite_path (ordinary := ordinary) a c initial start finish Comment.preparation (.local "$shortCircuitResult18")
      .breakLoop .skip rest live (by simpa only [Comment.branch_shape] using todo)
    let c0 := { c with todo := .stmt Comment.preparation::branchTask::rest }
    have preExec : CoreRules.Symbolic.exec LaserFragment.fn_934.locals ro CoreRules.Symbolic.noLengths [("c@1484",u8 47)]
        slashPrelude = .ok (slashEnv,none) :=
      (exec_protect ["c@1484"] scanKeep LaserFragment.fn_934.locals CoreRules.Symbolic.noLengths slashPrelude
        (by simp [Avoids,slashPrelude,pair_shape,left_shape,result_shape]) _).trans slash_prelude_exec
    obtain ⟨m,pPre,mLive,mFrame,mEff,mAgree,mTodo⟩ := spine_path (ordinary := ordinary) a ro (protects_extra _) initial start finish
      slash_spine c0 (branchTask::rest) _ _ (Split.live_todo live _) (agrees_of_inputs input) rfl preExec
    have mInv := invariant_local inv mFrame mEff
    have mByte : Inputs m [("c@1484",u8 47)] := inputs_local input mFrame mEff (by simp [ro])
    obtain ⟨r,pSelect,rLive,rFrame,rEff,rAgree,rTodo⟩ := select_path (ordinary := ordinary) a ro (protects_extra _) m initial start finish
      .skip (.local "$shortCircuitLeft17") Comment.arm .skip true (branchTask::rest) slashEnv slashEnv
      mLive mAgree (by simpa only [Comment.lookahead_shape] using mTodo) rfl rfl
    have rInv := invariant_local mInv rFrame rEff
    have rByte : Inputs r [("c@1484",u8 47)] := inputs_local mByte rFrame rEff (by simp [ro])
    have armShape : Comment.arm = .seq Comment.arguments Comment.callTail := rfl
    have armAdmin := seq_path (ordinary := ordinary) a r initial start finish Comment.arguments Comment.callTail (branchTask::rest) rLive
      (by simpa only [Bool.true_eq,ite_true,armShape] using rTodo)
    let r0 := { r with todo := .stmt Comment.arguments::.stmt Comment.callTail::branchTask::rest }
    have maxInput : a.n ≤ 16777214 := inv.1.1.1.1
    have finishBound : finish ≤ a.n := inv.2.2.2.2.2.2.1
    have argInput : Inputs r0 [("i@1393",u64 cursor)] := by
      intro nv hm; simp only [List.mem_singleton] at hm; subst nv
      exact rInv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 _ (by simp)
    have argExec : CoreRules.Symbolic.exec LaserFragment.fn_934.locals ro CoreRules.Symbolic.noLengths [("i@1393",u64 cursor)]
        Comment.arguments = .ok (commentArgsEnv cursor,none) :=
      (exec_protect ["c@1484"] scanKeep LaserFragment.fn_934.locals CoreRules.Symbolic.noLengths Comment.arguments
        (by simp [Avoids,Comment.arguments_shape]) _).trans (comment_args_exec cursor (by omega))
    obtain ⟨q,pArgs,qLive,qFrame,qEff,qAgree,qTodo⟩ := pure_path (ordinary := ordinary) a ro (protects_extra _) r0 initial start finish
      Comment.arguments (.stmt Comment.callTail::branchTask::rest) _ _ (Split.live_todo rLive _) (agrees_of_inputs argInput) rfl argExec
    have qInv := invariant_local rInv qFrame qEff
    have qByte : Inputs q [("c@1484",u8 47)] := inputs_local rByte qFrame qEff (by simp [ro])
    have qArg : Inputs q [("$callArgument21",u64 (cursor+1))] := by
      apply inputs_of_agrees qAgree
      simp [commentArgsEnv,CoreRules.Symbolic.read_cons]
    have tailShape : Comment.callTail = .seq (.seq (lookaheadStatement .comment) Comment.copyResult) Comment.comparison := rfl
    have pairAdmin := seq_path (ordinary := ordinary) a q initial start finish (.seq (lookaheadStatement .comment) Comment.copyResult)
      Comment.comparison (branchTask::rest) qLive (by simpa only [tailShape] using qTodo)
    let q0 := { q with todo := .stmt (.seq (lookaheadStatement .comment) Comment.copyResult)::.stmt Comment.comparison::branchTask::rest }
    have callAdmin := seq_path (ordinary := ordinary) a q0 initial start finish (lookaheadStatement .comment) Comment.copyResult
      (.stmt Comment.comparison::branchTask::rest) (Split.live_todo qLive _) rfl
    let q1 := { q with todo := .stmt (lookaheadStatement .comment)::.stmt Comment.copyResult::.stmt Comment.comparison::branchTask::rest }
    let callRest := .stmt Comment.copyResult::.stmt Comment.comparison::branchTask::rest
    let callBase := { q1 with todo := callRest }
    obtain ⟨k,called,kLive,kInv,kEffect,result,mem,init,reads,pCall⟩ := lookahead_preserves_scan (ordinary := ordinary) a helpers callBase
      initial current start finish cursor available .comment (BitVec.ofNat 64 (cursor+1))
      (Split.live_todo qLive _) qInv qArg
    change Path accept a initial start finish q1 k at pCall
    have kTodo : k.todo = callRest := by cases called.segment <;> assumption
    have kByte : Inputs k [("c@1484",u8 47)] := by
      intro nv hm; simp only [List.mem_singleton] at hm; subst nv
      rw [reads "c@1484" (by decide)]
      exact qByte ("c@1484",u8 47) (by simp)
    let look := c.state.mem (a.source+BitVec.ofNat 64 (cursor+1))
    have beforeMem : q.state.mem = c.state.mem := qEff.2.1.trans (rEff.2.1.trans mEff.2.1)
    have resultInput : Inputs k [("$callResult22",.bits .w8 look)] := by
      intro nv hm; simp only [List.mem_singleton] at hm; subst nv
      simpa [lookaheadSite,callBase,q1,beforeMem,look,BitVec.toNat_ofNat,
        Nat.mod_eq_of_lt (show cursor+1 < 2^64 by omega),show cursor+1 < a.n+64 by omega,u8,byteAt] using result
    have copyExec : CoreRules.Symbolic.exec LaserFragment.fn_934.locals ro CoreRules.Symbolic.noLengths [("$callResult22",.bits .w8 look)]
        Comment.copyResult = .ok ([("$equalityLeft23",.bits .w8 look),("$callResult22",.bits .w8 look)],none) :=
      (exec_protect ["c@1484"] scanKeep LaserFragment.fn_934.locals CoreRules.Symbolic.noLengths Comment.copyResult
        (by simp [Avoids,Comment.copy_shape]) _).trans (comment_copy_exec look)
    obtain ⟨l,pCopy,lLive,lFrame,lEff,lAgree,lTodo⟩ := pure_path (ordinary := ordinary) a ro (protects_extra _) k initial start finish
      Comment.copyResult (.stmt Comment.comparison::branchTask::rest) _ _ kLive (agrees_of_inputs resultInput) kTodo copyExec
    have lInv := invariant_local kInv lFrame lEff
    have lByte : Inputs l [("c@1484",u8 47)] := inputs_local kByte lFrame lEff (by simp [ro])
    have compareInput : Inputs l [("$equalityLeft23",.bits .w8 look)] := by
      apply inputs_of_agrees lAgree
      simp [CoreRules.Symbolic.read_cons]
    have lookNe : look ≠ (47#8) := noncomment rfl
    have compareExec : CoreRules.Symbolic.exec LaserFragment.fn_934.locals ro CoreRules.Symbolic.noLengths [("$equalityLeft23",.bits .w8 look)]
        Comment.comparison = .ok ([("$shortCircuitResult18",.bool false),("$equalityRight24",u8 47),
          ("$equalityLeft23",.bits .w8 look)],none) :=
      (exec_protect ["c@1484"] scanKeep LaserFragment.fn_934.locals CoreRules.Symbolic.noLengths Comment.comparison
        (by simp [Avoids,Comment.comparison_shape]) _).trans (comment_compare_exec look lookNe)
    obtain ⟨v,pCompare,vLive,vFrame,vEff,vAgree,vTodo⟩ := pure_path (ordinary := ordinary) a ro (protects_extra _) l initial start finish
      Comment.comparison (branchTask::rest) _ _ lLive (agrees_of_inputs compareInput) lTodo compareExec
    have vInv := invariant_local lInv vFrame vEff
    have vByte : Inputs v [("c@1484",u8 47)] := inputs_local lByte vFrame vEff (by simp [ro])
    have falseInput : Inputs v [("$shortCircuitResult18",.bool false)] := by
      apply inputs_of_agrees vAgree
      simp [CoreRules.Symbolic.read_cons]
    have selected := branch_path (ordinary := ordinary) a v initial start finish (.local "$shortCircuitResult18") .breakLoop .skip false rest
      vLive vTodo (local_bool falseInput)
    let v0 := { v with todo := .stmt .skip::rest }
    obtain ⟨t,pSkip,tLive,tFrame,tEff,tAgree,tTodo⟩ := pure_path (ordinary := ordinary) a ro (protects_extra _) v0 initial start finish .skip rest
      [] [] (Split.live_todo vLive _) (by intro n value h; simp [CoreRules.Symbolic.read,Option.toExcept] at h) rfl rfl
    have tInv := invariant_local vInv tFrame tEff
    have tByte : Inputs t [("c@1484",u8 47)] := inputs_local vByte tFrame tEff (by simp [ro])
    exact ⟨t,admin.trans (pPre.trans (pSelect.trans (armAdmin.trans (pArgs.trans (pairAdmin.trans
      (callAdmin.trans (pCall.trans (pCopy.trans (pCompare.trans (selected.trans pSkip)))))))))),tLive,tInv,tByte,tTodo⟩
  · obtain ⟨t,path,tLive,frame,effect,agree,tTodo⟩ := pure_path (ordinary := ordinary) a scanKeep protects_scan c initial start finish
      Comment.branch rest [("c@1484",.bits .w8 byte)] (commentEnv byte) live (agrees_of_inputs input) todo (nonslash_exec byte slash)
    refine ⟨t,path,tLive,invariant_of_local inv frame effect,?_,tTodo⟩
    apply inputs_of_agrees agree
    simp [commentEnv,CoreRules.Symbolic.read_cons]


theorem front_path (a : EntryInput) (helpers : HelperSummaries a) (c : Config)
    (initial current : LexState) (start finish cursor available : Nat) (rest : List Task)
    (ready : BodyReady a initial current start finish cursor available rest c) :
    ∃ t, Path accept a initial start finish { c with todo := .stmt body::c.todo } t ∧
      LiveFrame LaserFragment.fn_934 t ∧ ScanInvariant a t initial current start finish cursor available ∧
      Inputs t [("c@1484",.bits .w8 (c.state.mem (a.source+BitVec.ofNat 64 cursor))),
        ("begin@1610",u64 cursor),("end@1289",u64 finish),("bad_col@1360",u32 (cursor-initial.base+1))] ∧
      t.todo = .stmt bodyRightTail::c.todo := by
  rcases ready with ⟨live,inv,flags,initialBounds,endRead,inside,nonspace,noncomment,todo⟩
  let c0 := { c with todo := .stmt body::c.todo }
  have c0Live := Split.live_todo live (.stmt body::c.todo)
  have p0 := seq_path (ordinary := ordinary) a c0 initial start finish (.seq front bodyLeftTail) bodyRightTail c.todo c0Live
    (by rw [←body_front_code])
  let c1 := { c with todo := .stmt (.seq front bodyLeftTail)::.stmt bodyRightTail::c.todo }
  have p1 := seq_path (ordinary := ordinary) a c1 initial start finish front bodyLeftTail (.stmt bodyRightTail::c.todo)
    (Split.live_todo live _) rfl
  let c2 := { c with todo := .stmt front::.stmt bodyLeftTail::.stmt bodyRightTail::c.todo }
  have p2 := seq_path (ordinary := ordinary) a c2 initial start finish readPrefixCode frontRight (.stmt bodyLeftTail::.stmt bodyRightTail::c.todo)
    (Split.live_todo live _) (by rw [←front_right_shape])
  let readRest := .stmt frontRight::.stmt bodyLeftTail::.stmt bodyRightTail::c.todo
  let readStart := { c with todo := .stmt readPrefixCode::readRest }
  obtain ⟨r,readPath,readFrame,rLive,rInv,rEffect,rInput,readSteps⟩ := read_checked (ordinary := ordinary) a { c with todo := readRest } initial current
    start finish cursor available (Split.live_todo live _) inv endRead inside
  change Path accept a initial start finish readStart r at readSteps
  have rTodo : r.todo = readRest := by cases readPath.segment <;> assumption
  let whitePair := Stmt.seq whitespaceBranchCode afterWhite
  let commonRest := .stmt bodyLeftTail::.stmt bodyRightTail::c.todo
  have p3 := seq_path (ordinary := ordinary) a r initial start finish whitePair captureBegin commonRest rLive rTodo
  let r0 := { r with todo := .stmt whitePair::.stmt captureBegin::commonRest }
  have p4 := seq_path (ordinary := ordinary) a r0 initial start finish whitespaceBranchCode afterWhite (.stmt captureBegin::commonRest)
    (Split.live_todo rLive _) rfl
  let r1 := { r with todo := .stmt whitespaceBranchCode::.stmt afterWhite::.stmt captureBegin::commonRest }
  let byte := c.state.mem (a.source+BitVec.ofNat 64 cursor)
  obtain ⟨w,pWhite,wLive,wFrame,wEff,wAgree,wTodo⟩ := pure_path (ordinary := ordinary) a scanKeep protects_scan r1 initial start finish
    whitespaceBranchCode (.stmt afterWhite::.stmt captureBegin::commonRest) _ _ (Split.live_todo rLive _)
    (agrees_of_inputs rInput) rfl (white_exec byte nonspace)
  have wInv := invariant_of_local rInv wFrame wEff
  have wInput : Inputs w [("c@1484",.bits .w8 byte)] := by
    apply inputs_of_agrees wAgree
    simp [whiteEnv,CoreRules.Symbolic.read_cons]
  have rMem : r.state.mem = c.state.mem := by
    funext addr; exact (rEffect.2.2.2.2.1 addr (by simp)).1
  have wMem : w.state.mem = c.state.mem := wEff.2.1.trans rMem
  have p5 := seq_path (ordinary := ordinary) a w initial start finish Comment.branch initializeBegin (.stmt captureBegin::commonRest)
    wLive (by simpa only [after_white_shape] using wTodo)
  let w0 := { w with todo := .stmt Comment.branch::.stmt initializeBegin::.stmt captureBegin::commonRest }
  have notComment : byte = 47 → w0.state.mem (a.source+BitVec.ofNat 64 (cursor+1)) ≠ 47 := by
    intro eq nextEq
    apply noncomment
    constructor
    · change byte.toNat = 47
      rw [eq]; rfl
    · change (c.state.mem (a.source+BitVec.ofNat 64 (cursor+1))).toNat = 47
      rw [show c.state.mem (a.source+BitVec.ofNat 64 (cursor+1)) = 47 from by simpa only [w0,wMem] using nextEq]
      rfl
  obtain ⟨k,pComment,kLive,kInv,kInput,kTodo⟩ := comment_path (ordinary := ordinary) a helpers w0 initial current start finish cursor available
    byte (.stmt initializeBegin::.stmt captureBegin::commonRest) (Split.live_todo wLive _) wInv inside wInput notComment rfl
  let ro := scanKeep++["c@1484"]
  have kCursor : Inputs k [("i@1393",u64 cursor)] := by
    intro nv hm; simp only [List.mem_singleton] at hm; subst nv
    exact kInv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 _ (by simp)
  have initExec := (exec_protect ["c@1484"] scanKeep LaserFragment.fn_934.locals CoreRules.Symbolic.noLengths initializeBegin
    (by simp [Avoids,initialize_shape]) [("i@1393",u64 cursor)]).trans (initialize_exec cursor)
  obtain ⟨l,pInit,lLive,lFrame,lEff,lAgree,lTodo⟩ := pure_path (ordinary := ordinary) a ro (protects_extra _) k initial start finish initializeBegin
    (.stmt captureBegin::commonRest) _ _ kLive (agrees_of_inputs kCursor) kTodo initExec
  have lInv := invariant_local kInv lFrame lEff
  have lInput := inputs_local kInput lFrame lEff (by simp [ro])
  have captureInputs : Inputs l (captureInput cursor current.base) := by
    intro nv hm
    simp only [captureInput,List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl
    · exact lAgree "$initializer25" (u64 cursor) rfl
    · exact lInv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 _ (by simp [LexState.values])
  have captureRun := (exec_protect ["c@1484"] scanKeep LaserFragment.fn_934.locals CoreRules.Symbolic.noLengths captureBegin
    (by simp [Avoids,capture_shape]) (captureInput cursor current.base)).trans (capture_exec cursor current.base)
  obtain ⟨m,pCapture,mLive,mFrame,mEff,mAgree,mTodo⟩ := pure_path (ordinary := ordinary) a ro (protects_extra _) l initial start finish captureBegin
    commonRest _ _ lLive (agrees_of_inputs captureInputs) lTodo captureRun
  have mInv := invariant_local lInv mFrame mEff
  have mInput := inputs_local lInput mFrame mEff (by simp [ro])
  have mArgs : Inputs m [("$lhs26",u64 cursor),("$rhs27",u64 current.base)] := by
    apply inputs_of_agrees mAgree
    simp [captureEnv,CoreRules.Symbolic.read_cons]
  have prefixPath := p0.trans p1
  have prefixPath := prefixPath.trans p2
  have prefixPath := prefixPath.trans readSteps
  have prefixPath := prefixPath.trans p3
  have prefixPath := prefixPath.trans p4
  have prefixPath := prefixPath.trans pWhite
  have prefixPath := prefixPath.trans p5
  have prefixPath := prefixPath.trans pComment
  have prefixPath := prefixPath.trans pInit
  have prefixPath := prefixPath.trans pCapture
  have mCarry : Inputs m [("c@1484",.bits .w8 byte),("begin@1610",u64 cursor),("end@1289",u64 finish)] := by
    intro nv hm
    simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl | rfl
    · exact mInput ("c@1484",.bits .w8 byte) (by simp)
    · exact mAgree "begin@1610" (u64 cursor) (by simp [captureEnv,CoreRules.Symbolic.read_cons])
    · have allPath := prefixPath
      have h := allPath.effect.2.2.2.2.2.2.2.1 "end@1289" (by rw [scan_readonly]; simp [scanReadonly]) (by simp [scanMutable])
      exact h.trans (endRead ("end@1289",u64 finish) (by simp))
  obtain ⟨t,pColumn,tLive,tInv,tInputs,tTodo⟩ := column_path (ordinary := ordinary) a m initial current start finish cursor available byte
    (.stmt bodyRightTail::c.todo) mLive mInv initialBounds.2 mArgs mCarry mTodo
  exact ⟨t,prefixPath.trans pColumn,tLive,tInv,tInputs,tTodo⟩



end S4Shape.Callee.ScanCoverage.Ident
