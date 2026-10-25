import Validator.Showcase.LexerCore.ScanIdentPunct.CommentAtoms

/-!
[inferred] The complete noncomment path stops after the real comment branch,
with the original loaded byte retained for vendor/identifier/punctuation tests.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked slash lookahead and continuation.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem comment_path (a : EntryInput) (helpers : HelperSummaries a) (c : Config)
    (initial current : LexState) (start finish cursor available : Nat) (byte : BitVec 8) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available) (inside : cursor < finish)
    (input : Inputs c [("c@1484",.bits .w8 byte)])
    (noncomment : byte = 47 → c.state.mem (a.source+BitVec.ofNat 64 (cursor+1)) ≠ 47)
    (todo : c.todo = .stmt Comment.branch::rest) :
    ∃ t, Path a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Inputs t [("c@1484",.bits .w8 byte)] ∧ t.todo = rest := by
  by_cases slash : byte = 47
  · subst byte
    let ro := scanKeep++["c@1484"]
    let branchTask := Task.branch (.local "$shortCircuitResult18") .breakLoop .skip
    have admin := ite_path a c initial start finish Comment.preparation (.local "$shortCircuitResult18")
      .breakLoop .skip rest live (by simpa only [Comment.branch_shape] using todo)
    let c0 := { c with todo := .stmt Comment.preparation::branchTask::rest }
    have preExec : Symbolic.exec LaserFragment.fn_934.locals ro Symbolic.noLengths [("c@1484",u8 47)]
        slashPrelude = .ok (slashEnv,none) :=
      (exec_protect ["c@1484"] scanKeep LaserFragment.fn_934.locals Symbolic.noLengths slashPrelude
        (by simp [Avoids,slashPrelude,pair_shape,left_shape,result_shape]) _).trans slash_prelude_exec
    obtain ⟨m,pPre,mLive,mFrame,mEff,mAgree,mTodo⟩ := spine_path a ro (protects_extra _) initial start finish
      slash_spine c0 (branchTask::rest) _ _ (Split.live_todo live _) (agrees_of_inputs input) rfl preExec
    have mInv := invariant_local inv mFrame mEff
    have mByte : Inputs m [("c@1484",u8 47)] := inputs_local input mFrame mEff (by simp [ro])
    obtain ⟨r,pSelect,rLive,rFrame,rEff,rAgree,rTodo⟩ := select_path a ro (protects_extra _) m initial start finish
      .skip (.local "$shortCircuitLeft17") Comment.arm .skip true (branchTask::rest) slashEnv slashEnv
      mLive mAgree (by simpa only [Comment.lookahead_shape] using mTodo) rfl rfl
    have rInv := invariant_local mInv rFrame rEff
    have rByte : Inputs r [("c@1484",u8 47)] := inputs_local mByte rFrame rEff (by simp [ro])
    have armShape : Comment.arm = .seq Comment.arguments Comment.callTail := rfl
    have armAdmin := seq_path a r initial start finish Comment.arguments Comment.callTail (branchTask::rest) rLive
      (by simpa only [Bool.true_eq,ite_true,armShape] using rTodo)
    let r0 := { r with todo := .stmt Comment.arguments::.stmt Comment.callTail::branchTask::rest }
    have maxInput : a.n ≤ 16777214 := inv.1.1.1.1
    have finishBound : finish ≤ a.n := inv.2.2.2.2.2.2.1
    have argInput : Inputs r0 [("i@1393",u64 cursor)] := by
      intro nv hm; simp only [List.mem_singleton] at hm; subst nv
      exact rInv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 _ (by simp)
    have argExec : Symbolic.exec LaserFragment.fn_934.locals ro Symbolic.noLengths [("i@1393",u64 cursor)]
        Comment.arguments = .ok (commentArgsEnv cursor,none) :=
      (exec_protect ["c@1484"] scanKeep LaserFragment.fn_934.locals Symbolic.noLengths Comment.arguments
        (by simp [Avoids,Comment.arguments_shape]) _).trans (comment_args_exec cursor (by omega))
    obtain ⟨q,pArgs,qLive,qFrame,qEff,qAgree,qTodo⟩ := pure_path a ro (protects_extra _) r0 initial start finish
      Comment.arguments (.stmt Comment.callTail::branchTask::rest) _ _ (Split.live_todo rLive _) (agrees_of_inputs argInput) rfl argExec
    have qInv := invariant_local rInv qFrame qEff
    have qByte : Inputs q [("c@1484",u8 47)] := inputs_local rByte qFrame qEff (by simp [ro])
    have qArg : Inputs q [("$callArgument21",u64 (cursor+1))] := by
      apply inputs_of_agrees qAgree
      simp [commentArgsEnv,Symbolic.read_cons]
    have tailShape : Comment.callTail = .seq (.seq (lookaheadStatement .comment) Comment.copyResult) Comment.comparison := rfl
    have pairAdmin := seq_path a q initial start finish (.seq (lookaheadStatement .comment) Comment.copyResult)
      Comment.comparison (branchTask::rest) qLive (by simpa only [tailShape] using qTodo)
    let q0 := { q with todo := .stmt (.seq (lookaheadStatement .comment) Comment.copyResult)::.stmt Comment.comparison::branchTask::rest }
    have callAdmin := seq_path a q0 initial start finish (lookaheadStatement .comment) Comment.copyResult
      (.stmt Comment.comparison::branchTask::rest) (Split.live_todo qLive _) rfl
    let q1 := { q with todo := .stmt (lookaheadStatement .comment)::.stmt Comment.copyResult::.stmt Comment.comparison::branchTask::rest }
    let callRest := .stmt Comment.copyResult::.stmt Comment.comparison::branchTask::rest
    let callBase := { q1 with todo := callRest }
    obtain ⟨k,called,kLive,kInv,kEffect,result,mem,init,reads⟩ := lookahead_preserves_scan a helpers callBase
      initial current start finish cursor available .comment (BitVec.ofNat 64 (cursor+1))
      (Split.live_todo qLive _) qInv qArg
    have pCall := checked_path a q1 k initial start finish (lookaheadStatement .comment) callRest rfl called kEffect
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
    have copyExec : Symbolic.exec LaserFragment.fn_934.locals ro Symbolic.noLengths [("$callResult22",.bits .w8 look)]
        Comment.copyResult = .ok ([("$equalityLeft23",.bits .w8 look),("$callResult22",.bits .w8 look)],none) :=
      (exec_protect ["c@1484"] scanKeep LaserFragment.fn_934.locals Symbolic.noLengths Comment.copyResult
        (by simp [Avoids,Comment.copy_shape]) _).trans (comment_copy_exec look)
    obtain ⟨l,pCopy,lLive,lFrame,lEff,lAgree,lTodo⟩ := pure_path a ro (protects_extra _) k initial start finish
      Comment.copyResult (.stmt Comment.comparison::branchTask::rest) _ _ kLive (agrees_of_inputs resultInput) kTodo copyExec
    have lInv := invariant_local kInv lFrame lEff
    have lByte : Inputs l [("c@1484",u8 47)] := inputs_local kByte lFrame lEff (by simp [ro])
    have compareInput : Inputs l [("$equalityLeft23",.bits .w8 look)] := by
      apply inputs_of_agrees lAgree
      simp [Symbolic.read_cons]
    have lookNe : look ≠ (47#8) := noncomment rfl
    have compareExec : Symbolic.exec LaserFragment.fn_934.locals ro Symbolic.noLengths [("$equalityLeft23",.bits .w8 look)]
        Comment.comparison = .ok ([("$shortCircuitResult18",.bool false),("$equalityRight24",u8 47),
          ("$equalityLeft23",.bits .w8 look)],none) :=
      (exec_protect ["c@1484"] scanKeep LaserFragment.fn_934.locals Symbolic.noLengths Comment.comparison
        (by simp [Avoids,Comment.comparison_shape]) _).trans (comment_compare_exec look lookNe)
    obtain ⟨v,pCompare,vLive,vFrame,vEff,vAgree,vTodo⟩ := pure_path a ro (protects_extra _) l initial start finish
      Comment.comparison (branchTask::rest) _ _ lLive (agrees_of_inputs compareInput) lTodo compareExec
    have vInv := invariant_local lInv vFrame vEff
    have vByte : Inputs v [("c@1484",u8 47)] := inputs_local lByte vFrame vEff (by simp [ro])
    have falseInput : Inputs v [("$shortCircuitResult18",.bool false)] := by
      apply inputs_of_agrees vAgree
      simp [Symbolic.read_cons]
    have selected := branch_path a v initial start finish (.local "$shortCircuitResult18") .breakLoop .skip false rest
      vLive vTodo (local_bool falseInput)
    let v0 := { v with todo := .stmt .skip::rest }
    obtain ⟨t,pSkip,tLive,tFrame,tEff,tAgree,tTodo⟩ := pure_path a ro (protects_extra _) v0 initial start finish .skip rest
      [] [] (Split.live_todo vLive _) (by intro n value h; simp [Symbolic.read,Option.toExcept] at h) rfl rfl
    have tInv := invariant_local vInv tFrame tEff
    have tByte : Inputs t [("c@1484",u8 47)] := inputs_local vByte tFrame tEff (by simp [ro])
    exact ⟨t,admin.trans (pPre.trans (pSelect.trans (armAdmin.trans (pArgs.trans (pairAdmin.trans
      (callAdmin.trans (pCall.trans (pCopy.trans (pCompare.trans (selected.trans pSkip)))))))))),tLive,tInv,tByte,tTodo⟩
  · obtain ⟨t,path,tLive,frame,effect,agree,tTodo⟩ := pure_path a scanKeep protects_scan c initial start finish
      Comment.branch rest [("c@1484",.bits .w8 byte)] (commentEnv byte) live (agrees_of_inputs input) todo (nonslash_exec byte slash)
    refine ⟨t,path,tLive,invariant_of_local inv frame effect,?_,tTodo⟩
    apply inputs_of_agrees agree
    simp [commentEnv,Symbolic.read_cons]

#print axioms comment_path
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
