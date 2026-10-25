import Validator.Showcase.LexerCore.ScanIdentPunct.Read
import Validator.Showcase.LexerCore.ScanIdentPunct.IdentifierPath

/-!
[inferred] The conditional direct lookahead loads only when inside the line;
the copied left punctuation argument remains protected throughout.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — punctuation endpoint and initialized lookahead.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem lookahead_path (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available bad : Nat) (byte left : BitVec 8) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c) (inv : ScanInvariant a c initial current start finish cursor available)
    (inside : cursor < finish)
    (carried : Inputs c (carry byte cursor finish bad ++ [("$callArgument366",.bits .w8 left)]))
    (todo : c.todo = .stmt punctLook::rest) :
    ∃ t right, Path a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Inputs t (carry byte cursor finish bad ++ [("$callArgument366",.bits .w8 left)]) ∧
      Inputs t [("$ifResult367",.bits .w8 right)] ∧
      right = (if cursor+1 < finish then c.state.mem (a.source+BitVec.ofNat 64 (cursor+1)) else 0) ∧ t.todo = rest := by
  have finishBound : finish ≤ a.n := inv.2.2.2.2.2.2.1
  have maxInput : a.n ≤ 16777214 := inv.1.1.1.1
  let xs : Env := [("$callArgument366",.bits .w8 left)]
  have argsInput : Inputs c (lookInput cursor finish) := by
    intro nv hm; simp only [lookInput,List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl
    · exact inv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 _ (by simp)
    · exact carried ("end@1289",u64 finish) (by simp [carry])
  obtain ⟨prepExec,test⟩ := look_prep_exec cursor finish (by omega) (by omega)
  obtain ⟨m,pSelect,mLive,mInv,mCarry,mAgree,mTodo⟩ := select_carried a c initial current start finish cursor available bad byte xs
    lookPrep (.binary .lt .unsigned (.local "$lhs370") (.local "$rhs371")) lookYes lookNo (decide (cursor+1 < finish)) rest
    _ _ live inv carried argsInput (by simpa only [punctLook_shape] using todo)
    (by simp [Avoids,argsExtra,extra,xs,lookPrep_shape]) prepExec test
  by_cases nextInside : cursor+1 < finish
  · have p0 := seq_path a m initial start finish lookArithmetic lookTail rest mLive
      (by simpa only [nextInside,decide_true,ite_true,lookYes_shape] using mTodo)
    let m0 := { m with todo := .stmt lookArithmetic::.stmt lookTail::rest }
    have iInput : Inputs m0 [("i@1393",u64 cursor)] := by
      intro nv hm; simp only [List.mem_singleton] at hm; subst nv
      exact mInv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 _ (by simp)
    obtain ⟨q,pArithmetic,qLive,qInv,qCarry,qAgree,qTodo⟩ := scalar_carried a m0 initial current start finish cursor available bad byte xs
      lookArithmetic (.stmt lookTail::rest) _ _ (Split.live_todo mLive _) mInv mCarry iInput rfl
      (by simp [Avoids,argsExtra,extra,xs,lookArithmetic_shape]) (look_arithmetic_exec cursor (by omega))
    have p1 := seq_path a q initial start finish lookIndexGuard lookLoadCopy rest qLive
      (by simpa only [lookTail_shape] using qTodo)
    let q0 := { q with todo := .stmt lookIndexGuard::.stmt lookLoadCopy::rest }
    have p2 := seq_path a q0 initial start finish lookIndex lookGuard (.stmt lookLoadCopy::rest) (Split.live_todo qLive _)
      (by rw [←lookIndexGuard_shape])
    let q1 := { q with todo := .stmt lookIndex::.stmt lookGuard::.stmt lookLoadCopy::rest }
    have indexInput : Inputs q1 [("$lhs372",u64 cursor),("$rhs373",u64 1)] := by
      apply inputs_of_agrees qAgree
      simp [lookArithmeticEnv,Symbolic.read_cons]
    obtain ⟨env,exec,has⟩ := look_index_exec cursor
    obtain ⟨r,pIndex,rLive,rInv,rCarry,rAgree,rTodo⟩ := scalar_carried a q1 initial current start finish cursor available bad byte xs
      lookIndex (.stmt lookGuard::.stmt lookLoadCopy::rest) _ env (Split.live_todo qLive _) qInv qCarry indexInput rfl
      (by simp [Avoids,argsExtra,extra,xs,lookIndex_shape]) exec
    have indexRead := inputs_of_agrees rAgree has
    have pGuard := look_guard_path a r initial start finish (cursor+1) (.stmt lookLoadCopy::rest)
      rLive rInv.1 indexRead (by omega) rTodo
    let r0 := { r with todo := .stmt lookLoadCopy::rest }
    have p3 := seq_path a r0 initial start finish lookLoad lookCopy rest (Split.live_todo rLive _)
      (by rw [←lookLoadCopy_shape])
    let r1 := { r with todo := .stmt lookLoad::.stmt lookCopy::rest }
    have prefixPath := pSelect.trans p0
    have prefixPath := prefixPath.trans pArithmetic
    have prefixPath := prefixPath.trans p1
    have prefixPath := prefixPath.trans p2
    have prefixPath := prefixPath.trans pIndex
    have prefixPath := prefixPath.trans pGuard
    have prefixPath := prefixPath.trans p3
    obtain ⟨k,pLoad,kLive,kInv,kCarry,kRead,kTodo⟩ := look_load_path a r1 initial current start finish cursor available bad (cursor+1)
      byte left (.stmt lookCopy::rest) (Split.live_todo rLive _) rInv rCarry indexRead (by omega) rfl
    let right := c.state.mem (a.source+BitVec.ofNat 64 (cursor+1))
    have physical : r1.state.mem (a.source+BitVec.ofNat 64 (cursor+1)) = right := by
      apply BitVec.eq_of_toNat_eq
      exact path_byte inv.1 prefixPath (cursor+1) (by omega)
    have copiedInput : Inputs k [("$loadField375",.bits .w8 right)] := by simpa only [physical] using kRead
    obtain ⟨env',exec',has'⟩ := look_copy_exec right
    obtain ⟨t,pCopy,tLive,tInv,tCarry,tAgree,tTodo⟩ := scalar_carried a k initial current start finish cursor available bad byte xs
      lookCopy rest _ env' kLive kInv kCarry copiedInput kTodo (by simp [Avoids,argsExtra,extra,xs,lookCopy_shape]) exec'
    exact ⟨t,right,prefixPath.trans (pLoad.trans pCopy),tLive,tInv,tCarry,inputs_of_agrees tAgree has',
      by simp only [nextInside,ite_true,right],tTodo⟩
  · obtain ⟨env,exec,has⟩ := look_no_exec
    have noneInputs : Inputs m [] := by intro nv hm; cases hm
    obtain ⟨t,path,tLive,tInv,tCarry,tAgree,tTodo⟩ := scalar_carried a m initial current start finish cursor available bad byte xs
      lookNo rest [] env mLive mInv mCarry noneInputs
      (by simpa only [nextInside,decide_false,Bool.false_eq_true,ite_false] using mTodo)
      (by simp [Avoids,argsExtra,extra,xs,lookNo_shape]) exec
    exact ⟨t,0,pSelect.trans path,tLive,tInv,tCarry,inputs_of_agrees tAgree has,
      by simp only [nextInside,ite_false],tTodo⟩

#print axioms lookahead_path
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
