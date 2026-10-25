import Validator.Showcase.LexerCore.ScanIdentPunct.IdentifierAtoms

/-!
[inferred] Both identifier endpoint choices strictly advance before invoking
only the permitted commit callback. No other route theorem is imported.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — vendor and ordinary identifier progress.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem path_byte {start : Nat} (src : Source a c) (path : Path a initial start finish c t)
    (i : Nat) (bound : i < a.n+64) : byteAt a t.state.mem i = byteAt a c.state.mem i := by
  exact congrArg BitVec.toNat (immutable_offset path.immutable (sourceRegion_member a) rfl (source_nowrap src) bound)

theorem identifier_finish (a : EntryInput) (commit : CommitCorrect a) (c : Config) (initial current : LexState)
    (start finish cursor next available : Nat) (byte : BitVec 8) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c) (inv : ScanInvariant a c initial current start finish cursor available)
    (flags : ScanFlags initial current) (bounds : initial.depth ≤ start ∧ initial.base ≤ start)
    (carried : Inputs c (carry byte cursor finish (cursor-initial.base+1)))
    (input : Inputs c [("$assignmentRhs72",u64 next)]) (advance : cursor < next) (nextBound : next ≤ finish)
    (todo : c.todo = .stmt identifierAssign::commitTasks (marker finish cursor rest)) :
    ∃ t, Path a initial start finish c t ∧ Advanced a initial start finish cursor available rest t := by
  obtain ⟨env,exec,has⟩ := identifier_assign_exec next
  obtain ⟨m,path,mLive,frame,effect,agree,mTodo⟩ := pure_path a (postRO++["s@1319.depth"])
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
  obtain ⟨t,pCommit,tInv,tFlags,tEnd,tTodo⟩ := commit c m initial current start finish cursor next available 1 current.depth rest candidate mTodo
  exact ⟨t,path.trans pCommit,completedToken current 1 current.depth,next,tInv,tFlags,tEnd,tTodo,advance⟩

theorem identifier_path (a : EntryInput) (helpers : HelperSummaries a) (commit : CommitCorrect a)
    (c : Config) (initial current : LexState) (start finish cursor available vendor : Nat) (byte : BitVec 8) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c) (inv : ScanInvariant a c initial current start finish cursor available)
    (flags : ScanFlags initial current) (bounds : initial.depth ≤ start ∧ initial.base ≤ start)
    (carried : Inputs c (carry byte cursor finish (cursor-initial.base+1)))
    (vendorInput : Inputs c [("vendor@1684",u64 vendor),("kind@1773",u32 0)])
    (inside : cursor < finish) (vendorBound : vendor ≤ finish)
    (byteRead : byteAt a c.state.mem cursor = byte.toNat) (selected : identifierFlag byte vendor cursor = true)
    (todo : c.todo = .stmt identifierBody::commitTasks (marker finish cursor rest)) :
    ∃ t, Path a initial start finish c t ∧ Advanced a initial start finish cursor available rest t := by
  have finishBound : finish ≤ a.n := inv.2.2.2.2.2.2.1
  have maxInput : a.n ≤ 16777214 := inv.1.1.1.1
  have p0 := seq_path a c initial start finish identifierPair identifierAssign
    (commitTasks (marker finish cursor rest)) live (by simpa only [identifierBody_shape] using todo)
  let c0 := { c with todo := .stmt identifierPair::.stmt identifierAssign::commitTasks (marker finish cursor rest) }
  have inputs : Inputs c0 [("vendor@1684",u64 vendor),("i@1393",u64 cursor)] := by
    intro nv hm; simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl
    · exact vendorInput ("vendor@1684",u64 vendor) (by simp)
    · exact inv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 _ (by simp)
  by_cases gt : vendor > cursor
  · obtain ⟨env,exec,has⟩ := identifier_vendor_exec vendor cursor (by omega) (by omega) gt
    obtain ⟨m,path,mLive,mInv,mCarry,mAgree,mTodo⟩ := route_scalar a c0 initial current start finish cursor available
      (cursor-initial.base+1) byte identifierPair (.stmt identifierAssign::commitTasks (marker finish cursor rest)) _ env
      (Split.live_todo live _) inv carried inputs rfl
      (by simp [Avoids,extra,identifierPair_shape,identifierChoice_shape,identifierChoicePrep_shape,identifierVendor_shape,
        identifierYes_shape,identifierArgs_shape,identifierCallTail_shape,identifierCall_shape,identifierResult_shape,identifierCopy_shape]) exec
    obtain ⟨t,pFinish,advanced⟩ := identifier_finish a commit m initial current start finish cursor vendor available byte rest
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
    have p1 := seq_path a c0 initial start finish identifierChoice identifierCopy
      (.stmt identifierAssign::commitTasks (marker finish cursor rest)) (Split.live_todo live _)
      (by rw [←identifierPair_shape])
    let c1 := { c with todo := .stmt identifierChoice::.stmt identifierCopy::.stmt identifierAssign::commitTasks (marker finish cursor rest) }
    obtain ⟨env,exec,test⟩ := identifier_choice_exec vendor cursor (by omega) (by omega) le
    obtain ⟨m,pSelect,mLive,mInv,mCarry,mAgree,mTodo⟩ := route_select a c1 initial current start finish cursor available
      (cursor-initial.base+1) byte identifierChoicePrep (.binary .gt .unsigned (.local "$lhs67") (.local "$rhs68"))
      identifierVendor identifierYes false (.stmt identifierCopy::.stmt identifierAssign::commitTasks (marker finish cursor rest))
      _ env (Split.live_todo live _) inv carried inputs (by rw [←identifierChoice_shape])
      (by simp [Avoids,extra,identifierChoicePrep_shape]) exec test
    have p2 := seq_path a m initial start finish identifierArgs identifierCallTail
      (.stmt identifierCopy::.stmt identifierAssign::commitTasks (marker finish cursor rest)) mLive
      (by simpa only [Bool.false_eq_true,ite_false,identifierYes_shape] using mTodo)
    let m0 := { m with todo := .stmt identifierArgs::.stmt identifierCallTail::.stmt identifierCopy::.stmt identifierAssign::commitTasks (marker finish cursor rest) }
    have argsInput : Inputs m0 [("i@1393",u64 cursor),("end@1289",u64 finish)] := by
      intro nv hm; simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
      rcases hm with rfl | rfl
      · exact mInv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 _ (by simp)
      · exact mCarry ("end@1289",u64 finish) (by simp [carry])
    obtain ⟨env',exec',has'⟩ := identifier_args_exec cursor finish
    obtain ⟨q,pArgs,qLive,qInv,qCarry,qAgree,qTodo⟩ := route_scalar a m0 initial current start finish cursor available
      (cursor-initial.base+1) byte identifierArgs (.stmt identifierCallTail::.stmt identifierCopy::.stmt identifierAssign::commitTasks (marker finish cursor rest))
      _ env' (Split.live_todo mLive _) mInv mCarry argsInput rfl (by simp [Avoids,extra,identifierArgs_shape]) exec'
    have p3 := seq_path a q initial start finish identifierCall identifierResult
      (.stmt identifierCopy::.stmt identifierAssign::commitTasks (marker finish cursor rest)) qLive
      (by simpa only [identifierCallTail_shape] using qTodo)
    let q0 := { q with todo := .stmt identifierCall::.stmt identifierResult::.stmt identifierCopy::.stmt identifierAssign::commitTasks (marker finish cursor rest) }
    have callEq : identifierCall = endpointStatement .ident := rfl
    obtain ⟨k,value,pCall,kLive,kInv,kCarry,result,guarantee,reads,kTodo⟩ := endpoint_path a helpers q0 initial current
      start finish cursor available (cursor-initial.base+1) byte .ident
      (.stmt identifierResult::.stmt identifierCopy::.stmt identifierAssign::commitTasks (marker finish cursor rest))
      (Split.live_todo qLive _) qInv qCarry (inputs_of_agrees qAgree has') (by rw [←callEq])
    have prefixPath := p0.trans p1
    have prefixPath := prefixPath.trans pSelect
    have prefixPath := prefixPath.trans p2
    have prefixPath := prefixPath.trans pArgs
    have prefixPath := prefixPath.trans p3
    have physical := path_byte inv.1 prefixPath cursor (by omega)
    have advance : cursor < value := guarantee.2.2 inside (by simpa only [q0,physical,byteRead] using word)
    have resultInput : Inputs k [("$callResult71",u64 value)] := by
      intro nv hm; simp only [List.mem_singleton] at hm; subst nv; exact result
    obtain ⟨env2,exec2,has2⟩ := identifier_result_exec value
    obtain ⟨l,pResult,lLive,lInv,lCarry,lAgree,lTodo⟩ := route_scalar a k initial current start finish cursor available
      (cursor-initial.base+1) byte identifierResult (.stmt identifierCopy::.stmt identifierAssign::commitTasks (marker finish cursor rest))
      _ env2 kLive kInv kCarry resultInput kTodo (by simp [Avoids,extra,identifierResult_shape]) exec2
    obtain ⟨env3,exec3,has3⟩ := identifier_copy_exec value
    obtain ⟨r,pCopy,rLive,rInv,rCarry,rAgree,rTodo⟩ := route_scalar a l initial current start finish cursor available
      (cursor-initial.base+1) byte identifierCopy (.stmt identifierAssign::commitTasks (marker finish cursor rest))
      _ env3 lLive lInv lCarry (inputs_of_agrees lAgree has2) lTodo (by simp [Avoids,extra,identifierCopy_shape]) exec3
    obtain ⟨t,pFinish,advanced⟩ := identifier_finish a commit r initial current start finish cursor value available byte rest
      rLive rInv flags bounds rCarry (inputs_of_agrees rAgree has3) advance guarantee.2.1 rTodo
    exact ⟨t,prefixPath.trans (pCall.trans (pResult.trans (pCopy.trans pFinish))),advanced⟩

#print axioms identifier_path
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
