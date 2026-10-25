import Validator.Showcase.LexerCore.ScanDecimal.RoutingEntry
import Validator.Showcase.LexerCore.ScanDecimal.Number
import Validator.Showcase.LexerCore.ScanDecimal.Overflow

/-!
[inferred] Decimal routing composes the three checked digit loops, establishes
NumberSlice at the actual overflow call, and delegates only the frozen common
classification/emission suffix to the explicit CommitCorrect callback.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked decimal routing.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit
open Hoare Hoare.Symbolic ScanDecimal
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
attribute [local simp] stableKeep Scan.scanKeep

theorem decimal_step (a : EntryInput) (helpers : HelperSummaries a)
    (commit : CommitCorrect a) : RoutingCorrect a (fun byte => digitByte byte = true) := by
  intro c initial current start finish cursor available rest ready digit
  obtain ⟨d,entryPath,dLive,dInv,dTodo,dMem,dKnown⟩ :=
    enter_decimal a c initial current start finish cursor available rest ready digit
  rcases ready with ⟨live,originInv,flags,initialBounds,endRead,inside,nonspace,noncomment,todo⟩
  have digitAtEntry : digitByte (byteAt a d.state.mem cursor) = true := by rw [dMem]; exact digit
  obtain ⟨n,next,flag,numberPath,nLive,nInv,nKnown,nFlag,progress,nextBound,number,nTodo⟩ :=
    number_path a d initial current start finish cursor available (commitTasks c.todo)
      dLive dInv dKnown inside digitAtEntry dTodo
  let tail := .stmt kind :: commitTasks c.todo
  obtain ⟨o,overflowPath,oLive,oInv,oKnown,outcome⟩ := overflow_path a helpers n initial current
    start finish cursor next available flag tail nLive nInv nKnown nFlag number nTodo
  rcases outcome with normal | failed
  · have kindRun : stableExec a o.state.mem [] kind =
        .ok ([("kind@1773",u32 2),("$assignmentRhs207",u32 2)],.normal) := by
      change execControl _ _ _ _ _ _ = _; number_cert
    obtain ⟨k,kindPath,kLive,kInv,kTodo,kFrame,kEffect,kAgree⟩ := stable_stage a o initial current
      start finish next available oLive oInv normal (by intro nv member; cases member) kindRun
    have kKnown := preserved_inputs kFrame kEffect oKnown token_stable_names
    have kindRead : k.frame.read k.state "kind@1773" = .ok (u32 2) :=
      kAgree _ _ (by simp [Symbolic.read,Option.toExcept])
    have prefix_ : TokenPrefix a k current.ntok := by
      rcases kInv with ⟨_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,prefix_,_⟩
      exact prefix_
    have candidate : Candidate a c k initial current start finish cursor next available 2 current.depth := by
      refine ⟨originInv,flags.1,initialBounds,kLive,kInv.1,kInv.2.1,kInv.2.2.1,prefix_,
        progress,nextBound,by decide,Nat.le_succ _,?_⟩
      change Inputs k (current.values "s@1319" ++
        [("i@1393",u64 next),("begin@1610",u64 cursor),("kind@1773",u32 2),
          ("end@1289",u64 finish),("bad_col@1360",u32 (cursor-initial.base+1))])
      intro nv member
      rcases List.mem_append.mp member with member | member
      · exact invariant_inputs kInv nv (List.mem_append_left _ member)
      · simp only [List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with rfl | rfl | rfl | rfl | rfl
        · exact kKnown _ (by simp [tokenEnv,numberEnv])
        · exact kKnown _ (by simp [tokenEnv,numberEnv])
        · exact kindRead
        · exact kKnown _ (by simp [tokenEnv,numberEnv])
        · exact kKnown _ (by simp [tokenEnv,numberEnv])
    obtain ⟨u,committed,uInv,uFlags,uEnd,uTodo⟩ := commit c k initial current
      start finish cursor next available 2 current.depth rest candidate (by simpa only [todo] using kTodo)
    refine ⟨u,entryPath.trans (numberPath.trans (overflowPath.trans (kindPath.trans committed))),Or.inr ?_⟩
    exact ⟨completedToken current 2 current.depth,next,uInv,uFlags,uEnd,uTodo,progress⟩
  · refine ⟨o,entryPath.trans (numberPath.trans overflowPath),Or.inl ?_⟩
    exact ⟨current,next,3,[.lit (u32 3)],tail,oInv,flags.1,by decide,by decide,failed,rfl⟩

#print axioms decimal_step
end Validator.Showcase.FragmentV1.Lexer.ScanSplit
