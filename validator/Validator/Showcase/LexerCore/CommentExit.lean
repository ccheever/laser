import Validator.Showcase.LexerCore.CommentBody

/-!
[inferred] Consume the real nearest break marker and then recheck the frozen
outer invariant before leaving the loop. Calls may have advanced the allocator;
these steps only change the continuation.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked comment exit including post-break annotations.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scan.Comment
open Hoare.CoreRules
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

 theorem body_exit (a : EntryInput) (helpers : HelperSummaries a) (c : Config)
    (initial current : LexState) (start finish cursor available : Nat) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (endRead : Inputs c [("end@1289",u64 finish)]) (inside : cursor < finish)
    (slash : c.state.mem (a.source+BitVec.ofNat 64 cursor) = 47)
    (nextSlash : c.state.mem (a.source+BitVec.ofNat 64 (cursor+1)) = 47)
    (continuation : c.todo = .loopNext prep condition annotation body [finish-cursor] :: rest) :
    ∃ t count, Steps lexerS3 count { c with todo := .stmt body :: c.todo } t ∧
      AccessSafe lexerS3 a count { c with todo := .stmt body :: c.todo } ∧
      ImmutablePreserved lexerS3 a c.state.mem t.state.mem ∧
      LiveFrame LaserFragment.fn_934 t ∧ ScanInvariant a t initial current start finish cursor available ∧
      Effect LaserFragment.fn_934 c t (fun _ => False) ∧ Inputs t [("end@1289",u64 finish)] ∧ t.todo = rest := by
  obtain ⟨middle,checked,afterLive,afterInv,effect,stack⟩ :=
    body_checked a helpers c initial current start finish cursor available live inv endRead inside slash nextSlash
  obtain ⟨remaining,pending⟩ : ∃ remaining, middle.todo = .stmt .breakLoop :: remaining := by
    cases checked.segment with | breakLoop path pending scope => exact ⟨_,pending⟩
  have nearest : loopExit false remaining = .ok (.loopBreak annotation :: rest) := by
    have same := stack false
    simpa only [pending,continuation,loopExit,Bool.false_eq_true,↓reduceIte,Pure.pure,Except.pure] using same
  let atBreak := { middle with todo := .loopBreak annotation :: rest }
  have breakStep : step lexerS3 middle = .next atBreak := by
    have step := step_breakLoop lexerS3 { middle with todo := [] } nearest
    simpa only [←pending] using step
  have afterEnd : Inputs middle [("end@1289",u64 finish)] := by
    intro nv member
    simp only [List.mem_singleton] at member
    subst nv
    have same := effect.2.2.2.2.2.2.2.1 "end@1289" (by simp [LaserFragment.fn_934,paramNames]) (by simp)
    exact same.trans (endRead ("end@1289",u64 finish) (by simp))
  have reads : Inputs middle [("i@1393",u64 cursor),("end@1289",u64 finish)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · exact afterInv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 ("i@1393",u64 cursor) (by simp)
    · exact afterEnd ("end@1289",u64 finish) (by simp)
  have leave := step_loopBreak (ann := annotation) lexerS3 { middle with todo := rest }
    (invariant_checks afterInv.1 cursor finish (by omega) afterInv.2.2.2.2.2.2.1 reads)
  have leaveStep : step lexerS3 atBreak = .next { middle with todo := rest } := leave
  have breakSafe : AccessSafe lexerS3 a 1 middle := by simp only [AccessSafe,breakStep]; exact ⟨Or.inl rfl,trivial⟩
  have leaveSafe : AccessSafe lexerS3 a 1 atBreak := by simp only [AccessSafe,leaveStep]; exact ⟨Or.inl rfl,trivial⟩
  have path := checked.segment.path.trans ((Steps.single breakStep).trans (.single leaveStep))
  have safe := access_safe_append checked.segment.path checked.safe
    (access_safe_append (.single breakStep) breakSafe leaveSafe)
  exact ⟨_,checked.count+(1+1),path,safe,checked.immutable,
    afterLive.after rfl rfl (Nat.le_refl _) afterLive.fresh,afterInv,effect,afterEnd,rfl⟩

#print axioms body_exit
end Validator.Showcase.FragmentV1.Lexer.Scan.Comment
