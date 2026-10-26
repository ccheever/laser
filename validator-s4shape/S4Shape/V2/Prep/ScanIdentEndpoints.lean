import S4Shape.V2.Prep.ScanIdentFront
import S4Shape.V2.Prep.ScanCommitCoverage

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

theorem vendor_finish (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available bad value : Nat) (byte : BitVec 8) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c) (inv : ScanInvariant a c initial current start finish cursor available)
    (carried : Inputs c (carry byte cursor finish bad)) (input : Inputs c [("$ifResult35",u64 value)])
    (todo : c.todo = .stmt vendorCopy::.stmt vendorAssign::rest) :
    ∃ t, Path accept a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧ Inputs t (carry byte cursor finish bad) ∧
      Inputs t [("vendor@1684",u64 value),("kind@1773",u32 0)] ∧ t.todo = rest := by
  obtain ⟨env,exec,has⟩ := vendor_copy_exec value
  obtain ⟨m,path,mLive,mInv,mCarry,mAgree,mTodo⟩ := route_scalar (ordinary := ordinary) a c initial current start finish cursor available bad byte
    vendorCopy (.stmt vendorAssign::rest) _ env live inv carried input todo
    (by simp [Avoids,extra,vendorCopy_shape]) exec
  have initInput := inputs_of_agrees mAgree has
  obtain ⟨env',exec',has'⟩ := vendor_assign_exec value
  obtain ⟨t,tPath,tLive,tInv,tCarry,tAgree,tTodo⟩ := route_scalar (ordinary := ordinary) a m initial current start finish cursor available bad byte
    vendorAssign rest _ env' mLive mInv mCarry initInput mTodo
    (by simp [Avoids,extra,vendorAssign_shape]) exec'
  exact ⟨t,path.trans tPath,tLive,tInv,tCarry,inputs_of_agrees tAgree has',tTodo⟩


theorem vendor_path (a : EntryInput) (helpers : HelperSummaries a)
    (admit : ∀ which, SizeAdmission accept a (endpointSizeHelper which)) (c : Config) (initial current : LexState)
    (start finish cursor available bad : Nat) (byte : BitVec 8) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c) (inv : ScanInvariant a c initial current start finish cursor available)
    (carried : Inputs c (carry byte cursor finish bad)) (todo : c.todo = .stmt vendorSetup::rest) :
    ∃ t value, Path accept a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧ Inputs t (carry byte cursor finish bad) ∧
      Inputs t [("vendor@1684",u64 value),("kind@1773",u32 0)] ∧ cursor ≤ value ∧ value ≤ finish ∧ t.todo = rest := by
  change c.todo = .stmt vendorCode::rest at todo
  have byteInput : Inputs c [("c@1484",.bits .w8 byte)] := by
    intro nv hm; simp only [List.mem_singleton] at hm; subst nv
    exact carried ("c@1484",.bits .w8 byte) (by simp [carry])
  by_cases dash : byte = 45
  · subst byte
    have p0 := seq_path (ordinary := ordinary) a c initial start finish vendorPair vendorAssign rest live
      (by simpa only [←vendorCode_shape] using todo)
    let c0 := { c with todo := .stmt vendorPair::.stmt vendorAssign::rest }
    have p1 := seq_path (ordinary := ordinary) a c0 initial start finish vendorChoice vendorCopy (.stmt vendorAssign::rest)
      (Split.live_todo live _) (by rw [←vendorPair_shape])
    let c1 := { c with todo := .stmt vendorChoice::.stmt vendorCopy::.stmt vendorAssign::rest }
    obtain ⟨env,exec,test⟩ := vendor_prep_exec
    obtain ⟨m,pSelect,mLive,mInv,mCarry,mAgree,mTodo⟩ := route_select (ordinary := ordinary) a c1 initial current start finish cursor available bad 45
      vendorPrep (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft36") (.local "$equalityRight37")))
      vendorYes vendorNo true (.stmt vendorCopy::.stmt vendorAssign::rest) _ env (Split.live_todo live _) inv carried byteInput
      (by rw [←vendorChoice_shape]) (by simp [Avoids,extra,vendorPrep_shape]) exec test
    have p2 := seq_path (ordinary := ordinary) a m initial start finish vendorArgs vendorCallTail (.stmt vendorCopy::.stmt vendorAssign::rest) mLive
      (by simpa only [ite_true,vendorYes_shape] using mTodo)
    let m0 := { m with todo := .stmt vendorArgs::.stmt vendorCallTail::.stmt vendorCopy::.stmt vendorAssign::rest }
    have argInput : Inputs m0 [("i@1393",u64 cursor),("end@1289",u64 finish)] := by
      intro nv hm; simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
      rcases hm with rfl | rfl
      · exact mInv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 _ (by simp)
      · exact mCarry ("end@1289",u64 finish) (by simp [carry])
    obtain ⟨env',exec',has'⟩ := vendor_args_exec cursor finish
    obtain ⟨q,pArgs,qLive,qInv,qCarry,qAgree,qTodo⟩ := route_scalar (ordinary := ordinary) a m0 initial current start finish cursor available bad 45
      vendorArgs (.stmt vendorCallTail::.stmt vendorCopy::.stmt vendorAssign::rest) _ env' (Split.live_todo mLive _) mInv mCarry argInput
      rfl (by simp [Avoids,extra,vendorArgs_shape]) exec'
    have args := inputs_of_agrees qAgree has'
    have p3 := seq_path (ordinary := ordinary) a q initial start finish vendorCall vendorResult (.stmt vendorCopy::.stmt vendorAssign::rest) qLive
      (by simpa only [vendorCallTail_shape] using qTodo)
    let q0 := { q with todo := .stmt vendorCall::.stmt vendorResult::.stmt vendorCopy::.stmt vendorAssign::rest }
    have callEq : vendorCall = endpointStatement .vendor := rfl
    obtain ⟨k,value,pCall,kLive,kInv,kCarry,result,guarantee,reads,kTodo⟩ := endpoint_path (ordinary := ordinary) (admit := admit) a helpers q0 initial current
      start finish cursor available bad 45 .vendor (.stmt vendorResult::.stmt vendorCopy::.stmt vendorAssign::rest)
      (Split.live_todo qLive _) qInv qCarry args (by rw [←callEq])
    have resultInput : Inputs k [("$callResult40",u64 value)] := by
      intro nv hm; simp only [List.mem_singleton] at hm; subst nv
      exact result
    obtain ⟨env2,exec2,has2⟩ := vendor_result_exec value
    obtain ⟨l,pResult,lLive,lInv,lCarry,lAgree,lTodo⟩ := route_scalar (ordinary := ordinary) a k initial current start finish cursor available bad 45
      vendorResult (.stmt vendorCopy::.stmt vendorAssign::rest) _ env2 kLive kInv kCarry resultInput kTodo
      (by simp [Avoids,extra,vendorResult_shape]) exec2
    obtain ⟨t,pFinish,tLive,tInv,tCarry,tInputs,tTodo⟩ := vendor_finish (ordinary := ordinary) a l initial current start finish cursor available bad value
      45 rest lLive lInv lCarry (inputs_of_agrees lAgree has2) lTodo
    have path := p0.trans p1
    have path := path.trans pSelect
    have path := path.trans p2
    have path := path.trans pArgs
    have path := path.trans p3
    have path := path.trans pCall
    have path := path.trans pResult
    exact ⟨t,value,path.trans pFinish,tLive,tInv,tCarry,tInputs,guarantee.1,guarantee.2.1,tTodo⟩
  · have ne : byte ≠ (45#8) := dash
    have input : Inputs c [("c@1484",.bits .w8 byte),("i@1393",u64 cursor)] := by
      intro nv hm; simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
      rcases hm with rfl | rfl
      · exact byteInput ("c@1484",.bits .w8 byte) (by simp)
      · exact inv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 _ (by simp)
    obtain ⟨env,exec,has⟩ := vendor_nondash_exec byte cursor ne
    obtain ⟨t,path,tLive,tInv,tCarry,tAgree,tTodo⟩ := route_scalar (ordinary := ordinary) a c initial current start finish cursor available bad byte
      vendorCode rest _ env live inv carried input todo
      (by simp [Avoids,extra,vendorCode_shape,vendorPair_shape,vendorChoice_shape,vendorPrep_shape,vendorYes_shape,
        vendorArgs_shape,vendorCallTail_shape,vendorCall_shape,vendorResult_shape,vendorNo_shape,vendorCopy_shape,vendorAssign_shape]) exec
    exact ⟨t,cursor,path,tLive,tInv,tCarry,inputs_of_agrees tAgree has,Nat.le_refl _,inv.2.2.2.2.2.1,tTodo⟩


theorem identifier_finish (a : EntryInput)  (c : Config) (initial current : LexState)
    (start finish cursor next available : Nat) (byte : BitVec 8) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c) (inv : ScanInvariant a c initial current start finish cursor available)
    (flags : ScanFlags initial current) (bounds : initial.depth ≤ start ∧ initial.base ≤ start)
    (carried : Inputs c (carry byte cursor finish (cursor-initial.base+1)))
    (input : Inputs c [("$assignmentRhs72",u64 next)]) (advance : cursor < next) (nextBound : next ≤ finish)
    (todo : c.todo = .stmt identifierAssign::commitTasks (marker finish cursor rest))
    (commit : Commit.CommitCovered accept a initial start finish available) :
    ∃ t, Path accept a initial start finish c t ∧ Advanced a initial start finish cursor available rest t := by
  obtain ⟨env,exec,has⟩ := identifier_assign_exec next
  obtain ⟨m,path,mLive,frame,effect,agree,mTodo⟩ := pure_path (ordinary := ordinary) a (postRO++["s@1319.depth"])
    (by intro n hn; exact List.mem_append_left _ (protects_post n hn)) c initial start finish identifierAssign
    (commitTasks (marker finish cursor rest)) _ env live (agrees_of_inputs input) todo exec
  have newReads : Inputs m [("i@1393",u64 next),("kind@1773",u32 1),("s@1319.depth",u64 current.depth)] := by
    have assigned := inputs_of_agrees agree has
    intro nv hm; simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl | rfl
    · exact assigned ("i@1393",u64 next) (by simp)
    · exact assigned ("kind@1773",u32 1) (by simp)
    · rw [frame,effect.2.2.2.2.2 "s@1319.depth" (by simp)]
      exact inv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 ("s@1319.depth",u64 current.depth) (by simp [LexState.values])
  have candidate := candidate_local a c m initial current start finish cursor next available 1 current.depth byte inv flags bounds
    mLive frame (effect.restrict (by intro n hn; exact List.mem_append_left _ hn)) carried newReads advance nextBound (by decide) (by omega)
  obtain ⟨t,pCommit,tInv,tFlags,tEnd,tTodo⟩ := commit c m current cursor next 1 current.depth rest candidate mTodo
  exact ⟨t,path.trans pCommit,completedToken current 1 current.depth,next,tInv,tFlags,tEnd,tTodo,advance⟩


theorem identifier_path (a : EntryInput) (helpers : HelperSummaries a)
    (admit : ∀ which, SizeAdmission accept a (endpointSizeHelper which))
    (c : Config) (initial current : LexState) (start finish cursor available vendor : Nat) (byte : BitVec 8) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c) (inv : ScanInvariant a c initial current start finish cursor available)
    (flags : ScanFlags initial current) (bounds : initial.depth ≤ start ∧ initial.base ≤ start)
    (carried : Inputs c (carry byte cursor finish (cursor-initial.base+1)))
    (vendorInput : Inputs c [("vendor@1684",u64 vendor),("kind@1773",u32 0)])
    (inside : cursor < finish) (vendorBound : vendor ≤ finish)
    (byteRead : byteAt a c.state.mem cursor = byte.toNat) (selected : identifierFlag byte vendor cursor = true)
    (todo : c.todo = .stmt identifierBody::commitTasks (marker finish cursor rest))
    (commit : Commit.CommitCovered accept a initial start finish available) :
    ∃ t, Path accept a initial start finish c t ∧ Advanced a initial start finish cursor available rest t := by
  have finishBound : finish ≤ a.n := inv.2.2.2.2.2.2.1
  have maxInput : a.n ≤ 16777214 := inv.1.1.1.1
  have p0 := seq_path (ordinary := ordinary) a c initial start finish identifierPair identifierAssign
    (commitTasks (marker finish cursor rest)) live (by simpa only [identifierBody_shape] using todo)
  let c0 := { c with todo := .stmt identifierPair::.stmt identifierAssign::commitTasks (marker finish cursor rest) }
  have inputs : Inputs c0 [("vendor@1684",u64 vendor),("i@1393",u64 cursor)] := by
    intro nv hm; simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl
    · exact vendorInput ("vendor@1684",u64 vendor) (by simp)
    · exact inv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 _ (by simp)
  by_cases gt : vendor > cursor
  · obtain ⟨env,exec,has⟩ := identifier_vendor_exec vendor cursor (by omega) (by omega) gt
    obtain ⟨m,path,mLive,mInv,mCarry,mAgree,mTodo⟩ := route_scalar (ordinary := ordinary) a c0 initial current start finish cursor available
      (cursor-initial.base+1) byte identifierPair (.stmt identifierAssign::commitTasks (marker finish cursor rest)) _ env
      (Split.live_todo live _) inv carried inputs rfl
      (by simp [Avoids,extra,identifierPair_shape,identifierChoice_shape,identifierChoicePrep_shape,identifierVendor_shape,
        identifierYes_shape,identifierArgs_shape,identifierCallTail_shape,identifierCall_shape,identifierResult_shape,identifierCopy_shape]) exec
    obtain ⟨t,pFinish,advanced⟩ := identifier_finish (ordinary := ordinary) (commit := commit) a m initial current start finish cursor vendor available byte rest
      mLive mInv flags bounds mCarry (inputs_of_agrees mAgree has) gt vendorBound mTodo
    exact ⟨t,p0.trans (path.trans pFinish),advanced⟩
  · have le : vendor ≤ cursor := by omega
    have word : wordByte byte.toNat = true := by
      simp only [identifierFlag,Bool.or_eq_true,decide_eq_true_eq] at selected
      rcases selected with (letter | underscore) | impossible
      · simp [wordByte,letter]
      · have eq : byte.toNat = 95 := of_decide_eq_true underscore
        simp [wordByte,eq]
      · omega
    have p1 := seq_path (ordinary := ordinary) a c0 initial start finish identifierChoice identifierCopy
      (.stmt identifierAssign::commitTasks (marker finish cursor rest)) (Split.live_todo live _)
      (by rw [←identifierPair_shape])
    let c1 := { c with todo := .stmt identifierChoice::.stmt identifierCopy::.stmt identifierAssign::commitTasks (marker finish cursor rest) }
    obtain ⟨env,exec,test⟩ := identifier_choice_exec vendor cursor (by omega) (by omega) le
    obtain ⟨m,pSelect,mLive,mInv,mCarry,mAgree,mTodo⟩ := route_select (ordinary := ordinary) a c1 initial current start finish cursor available
      (cursor-initial.base+1) byte identifierChoicePrep (.binary .gt .unsigned (.local "$lhs67") (.local "$rhs68"))
      identifierVendor identifierYes false (.stmt identifierCopy::.stmt identifierAssign::commitTasks (marker finish cursor rest))
      _ env (Split.live_todo live _) inv carried inputs (by rw [←identifierChoice_shape])
      (by simp [Avoids,extra,identifierChoicePrep_shape]) exec test
    have p2 := seq_path (ordinary := ordinary) a m initial start finish identifierArgs identifierCallTail
      (.stmt identifierCopy::.stmt identifierAssign::commitTasks (marker finish cursor rest)) mLive
      (by simpa only [Bool.false_eq_true,ite_false,identifierYes_shape] using mTodo)
    let m0 := { m with todo := .stmt identifierArgs::.stmt identifierCallTail::.stmt identifierCopy::.stmt identifierAssign::commitTasks (marker finish cursor rest) }
    have argsInput : Inputs m0 [("i@1393",u64 cursor),("end@1289",u64 finish)] := by
      intro nv hm; simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
      rcases hm with rfl | rfl
      · exact mInv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 _ (by simp)
      · exact mCarry ("end@1289",u64 finish) (by simp [carry])
    obtain ⟨env',exec',has'⟩ := identifier_args_exec cursor finish
    obtain ⟨q,pArgs,qLive,qInv,qCarry,qAgree,qTodo⟩ := route_scalar (ordinary := ordinary) a m0 initial current start finish cursor available
      (cursor-initial.base+1) byte identifierArgs (.stmt identifierCallTail::.stmt identifierCopy::.stmt identifierAssign::commitTasks (marker finish cursor rest))
      _ env' (Split.live_todo mLive _) mInv mCarry argsInput rfl (by simp [Avoids,extra,identifierArgs_shape]) exec'
    have p3 := seq_path (ordinary := ordinary) a q initial start finish identifierCall identifierResult
      (.stmt identifierCopy::.stmt identifierAssign::commitTasks (marker finish cursor rest)) qLive
      (by simpa only [identifierCallTail_shape] using qTodo)
    let q0 := { q with todo := .stmt identifierCall::.stmt identifierResult::.stmt identifierCopy::.stmt identifierAssign::commitTasks (marker finish cursor rest) }
    have callEq : identifierCall = endpointStatement .ident := rfl
    obtain ⟨k,value,pCall,kLive,kInv,kCarry,result,guarantee,reads,kTodo⟩ := endpoint_path (ordinary := ordinary) (admit := admit) a helpers q0 initial current
      start finish cursor available (cursor-initial.base+1) byte .ident
      (.stmt identifierResult::.stmt identifierCopy::.stmt identifierAssign::commitTasks (marker finish cursor rest))
      (Split.live_todo qLive _) qInv qCarry (inputs_of_agrees qAgree has') (by rw [←callEq])
    have prefixPath := p0.trans p1
    have prefixPath := prefixPath.trans pSelect
    have prefixPath := prefixPath.trans p2
    have prefixPath := prefixPath.trans pArgs
    have prefixPath := prefixPath.trans p3
    have physical := ScanSplit.IdentPunct.path_byte inv.1 prefixPath.forget cursor (by omega)
    have advance : cursor < value := guarantee.2.2 inside (by simpa only [q0,physical,byteRead] using word)
    have resultInput : Inputs k [("$callResult71",u64 value)] := by
      intro nv hm; simp only [List.mem_singleton] at hm; subst nv; exact result
    obtain ⟨env2,exec2,has2⟩ := identifier_result_exec value
    obtain ⟨l,pResult,lLive,lInv,lCarry,lAgree,lTodo⟩ := route_scalar (ordinary := ordinary) a k initial current start finish cursor available
      (cursor-initial.base+1) byte identifierResult (.stmt identifierCopy::.stmt identifierAssign::commitTasks (marker finish cursor rest))
      _ env2 kLive kInv kCarry resultInput kTodo (by simp [Avoids,extra,identifierResult_shape]) exec2
    obtain ⟨env3,exec3,has3⟩ := identifier_copy_exec value
    obtain ⟨r,pCopy,rLive,rInv,rCarry,rAgree,rTodo⟩ := route_scalar (ordinary := ordinary) a l initial current start finish cursor available
      (cursor-initial.base+1) byte identifierCopy (.stmt identifierAssign::commitTasks (marker finish cursor rest))
      _ env3 lLive lInv lCarry (inputs_of_agrees lAgree has2) lTodo (by simp [Avoids,extra,identifierCopy_shape]) exec3
    obtain ⟨t,pFinish,advanced⟩ := identifier_finish (ordinary := ordinary) (commit := commit) a r initial current start finish cursor value available byte rest
      rLive rInv flags bounds rCarry (inputs_of_agrees rAgree has3) advance guarantee.2.1 rTodo
    exact ⟨t,prefixPath.trans (pCall.trans (pResult.trans (pCopy.trans pFinish))),advanced⟩



end S4Shape.Callee.ScanCoverage.Ident
