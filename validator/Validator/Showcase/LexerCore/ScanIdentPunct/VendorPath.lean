import Validator.Showcase.LexerCore.ScanIdentPunct.VendorAtoms

/-!
[inferred] Vendor routing runs only its actual dash call, including argument
copies and both result assignments. The helper's bounds feed identifier routing.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — vendor endpoint admission and continuation.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem vendor_finish (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available bad value : Nat) (byte : BitVec 8) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c) (inv : ScanInvariant a c initial current start finish cursor available)
    (carried : Inputs c (carry byte cursor finish bad)) (input : Inputs c [("$ifResult35",u64 value)])
    (todo : c.todo = .stmt vendorCopy::.stmt vendorAssign::rest) :
    ∃ t, Path a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧ Inputs t (carry byte cursor finish bad) ∧
      Inputs t [("vendor@1684",u64 value),("kind@1773",u32 0)] ∧ t.todo = rest := by
  obtain ⟨env,exec,has⟩ := vendor_copy_exec value
  obtain ⟨m,path,mLive,mInv,mCarry,mAgree,mTodo⟩ := route_scalar a c initial current start finish cursor available bad byte
    vendorCopy (.stmt vendorAssign::rest) _ env live inv carried input todo
    (by simp [Avoids,extra,vendorCopy_shape]) exec
  have initInput := inputs_of_agrees mAgree has
  obtain ⟨env',exec',has'⟩ := vendor_assign_exec value
  obtain ⟨t,tPath,tLive,tInv,tCarry,tAgree,tTodo⟩ := route_scalar a m initial current start finish cursor available bad byte
    vendorAssign rest _ env' mLive mInv mCarry initInput mTodo
    (by simp [Avoids,extra,vendorAssign_shape]) exec'
  exact ⟨t,path.trans tPath,tLive,tInv,tCarry,inputs_of_agrees tAgree has',tTodo⟩

theorem vendor_path (a : EntryInput) (helpers : HelperSummaries a) (c : Config) (initial current : LexState)
    (start finish cursor available bad : Nat) (byte : BitVec 8) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c) (inv : ScanInvariant a c initial current start finish cursor available)
    (carried : Inputs c (carry byte cursor finish bad)) (todo : c.todo = .stmt vendorSetup::rest) :
    ∃ t value, Path a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧ Inputs t (carry byte cursor finish bad) ∧
      Inputs t [("vendor@1684",u64 value),("kind@1773",u32 0)] ∧ cursor ≤ value ∧ value ≤ finish ∧ t.todo = rest := by
  change c.todo = .stmt vendorCode::rest at todo
  have byteInput : Inputs c [("c@1484",.bits .w8 byte)] := by
    intro nv hm; simp only [List.mem_singleton] at hm; subst nv
    exact carried ("c@1484",.bits .w8 byte) (by simp [carry])
  by_cases dash : byte = 45
  · subst byte
    have p0 := seq_path a c initial start finish vendorPair vendorAssign rest live
      (by simpa only [←vendorCode_shape] using todo)
    let c0 := { c with todo := .stmt vendorPair::.stmt vendorAssign::rest }
    have p1 := seq_path a c0 initial start finish vendorChoice vendorCopy (.stmt vendorAssign::rest)
      (Split.live_todo live _) (by rw [←vendorPair_shape])
    let c1 := { c with todo := .stmt vendorChoice::.stmt vendorCopy::.stmt vendorAssign::rest }
    obtain ⟨env,exec,test⟩ := vendor_prep_exec
    obtain ⟨m,pSelect,mLive,mInv,mCarry,mAgree,mTodo⟩ := route_select a c1 initial current start finish cursor available bad 45
      vendorPrep (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft36") (.local "$equalityRight37")))
      vendorYes vendorNo true (.stmt vendorCopy::.stmt vendorAssign::rest) _ env (Split.live_todo live _) inv carried byteInput
      (by rw [←vendorChoice_shape]) (by simp [Avoids,extra,vendorPrep_shape]) exec test
    have p2 := seq_path a m initial start finish vendorArgs vendorCallTail (.stmt vendorCopy::.stmt vendorAssign::rest) mLive
      (by simpa only [ite_true,vendorYes_shape] using mTodo)
    let m0 := { m with todo := .stmt vendorArgs::.stmt vendorCallTail::.stmt vendorCopy::.stmt vendorAssign::rest }
    have argInput : Inputs m0 [("i@1393",u64 cursor),("end@1289",u64 finish)] := by
      intro nv hm; simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
      rcases hm with rfl | rfl
      · exact mInv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 _ (by simp)
      · exact mCarry ("end@1289",u64 finish) (by simp [carry])
    obtain ⟨env',exec',has'⟩ := vendor_args_exec cursor finish
    obtain ⟨q,pArgs,qLive,qInv,qCarry,qAgree,qTodo⟩ := route_scalar a m0 initial current start finish cursor available bad 45
      vendorArgs (.stmt vendorCallTail::.stmt vendorCopy::.stmt vendorAssign::rest) _ env' (Split.live_todo mLive _) mInv mCarry argInput
      rfl (by simp [Avoids,extra,vendorArgs_shape]) exec'
    have args := inputs_of_agrees qAgree has'
    have p3 := seq_path a q initial start finish vendorCall vendorResult (.stmt vendorCopy::.stmt vendorAssign::rest) qLive
      (by simpa only [vendorCallTail_shape] using qTodo)
    let q0 := { q with todo := .stmt vendorCall::.stmt vendorResult::.stmt vendorCopy::.stmt vendorAssign::rest }
    have callEq : vendorCall = endpointStatement .vendor := rfl
    obtain ⟨k,value,pCall,kLive,kInv,kCarry,result,guarantee,reads,kTodo⟩ := endpoint_path a helpers q0 initial current
      start finish cursor available bad 45 .vendor (.stmt vendorResult::.stmt vendorCopy::.stmt vendorAssign::rest)
      (Split.live_todo qLive _) qInv qCarry args (by rw [←callEq])
    have resultInput : Inputs k [("$callResult40",u64 value)] := by
      intro nv hm; simp only [List.mem_singleton] at hm; subst nv
      exact result
    obtain ⟨env2,exec2,has2⟩ := vendor_result_exec value
    obtain ⟨l,pResult,lLive,lInv,lCarry,lAgree,lTodo⟩ := route_scalar a k initial current start finish cursor available bad 45
      vendorResult (.stmt vendorCopy::.stmt vendorAssign::rest) _ env2 kLive kInv kCarry resultInput kTodo
      (by simp [Avoids,extra,vendorResult_shape]) exec2
    obtain ⟨t,pFinish,tLive,tInv,tCarry,tInputs,tTodo⟩ := vendor_finish a l initial current start finish cursor available bad value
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
    obtain ⟨t,path,tLive,tInv,tCarry,tAgree,tTodo⟩ := route_scalar a c initial current start finish cursor available bad byte
      vendorCode rest _ env live inv carried input todo
      (by simp [Avoids,extra,vendorCode_shape,vendorPair_shape,vendorChoice_shape,vendorPrep_shape,vendorYes_shape,
        vendorArgs_shape,vendorCallTail_shape,vendorCall_shape,vendorResult_shape,vendorNo_shape,vendorCopy_shape,vendorAssign_shape]) exec
    exact ⟨t,cursor,path,tLive,tInv,tCarry,inputs_of_agrees tAgree has,Nat.le_refl _,inv.2.2.2.2.2.1,tTodo⟩

#print axioms vendor_path
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
