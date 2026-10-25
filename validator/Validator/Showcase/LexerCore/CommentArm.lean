import Validator.Showcase.LexerCore.CommentArguments
import Validator.Showcase.LexerCore.CommentCompare

/-!
[inferred] Compose the complete selected comment lookahead arm, rather than
assuming the argument or result has already been assigned. The cursor+1 guard,
actual at call, actual result copy and comparison all execute in order.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — branch-local checked call composition.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scan.Comment
open Hoare.CoreRules
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

private theorem with_todo (live : LiveFrame fn c) (todo : List Task) :
    LiveFrame fn { c with todo := todo } := live.after rfl rfl (Nat.le_refl _) live.fresh

 theorem call_tail_checked (a : EntryInput) (helpers : HelperSummaries a) (c : Config)
    (initial current : LexState) (start finish cursor available : Nat)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available) (inside : cursor < finish)
    (argument : Inputs c [("$callArgument21",u64 (cursor+1))]) :
    ∃ t, Checked lexerS3 a callTail c .normal [] t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Effect LaserFragment.fn_934 c t (fun _ => False) ∧
      Inputs t [("$shortCircuitResult18",.bool
        (decide (c.state.mem (a.source+BitVec.ofNat 64 (cursor+1)) = 47)))] := by
  let caller := { c with todo := .stmt copyResult :: .stmt comparison :: c.todo }
  let next := c.state.mem (a.source+BitVec.ofNat 64 (cursor+1))
  have finishBound : finish ≤ a.n := inv.2.2.2.2.2.2.1
  have maxInput : a.n ≤ 16777214 := inv.1.1.1.1
  have small : cursor+1 < 2^64 := by omega
  have indexBound : cursor+1 < a.n+64 := by omega
  obtain ⟨m,called,afterCallLive,afterCallInv,callEffect,result,mem,init,reads⟩ :=
    lookahead_preserves_scan a helpers caller initial current start finish cursor available .comment
      (BitVec.ofNat 64 (cursor+1)) (with_todo live _) inv argument
  have resultInput : Inputs m [("$callResult22",.bits .w8 next)] := by
    intro nv member
    simp only [List.mem_singleton] at member
    subst nv
    simpa [lookaheadSite,BitVec.toNat_ofNat,Nat.mod_eq_of_lt small,indexBound,byteAt,u8,next,caller] using result
  let copyEntry := { m with todo := .stmt comparison :: c.todo }
  obtain ⟨n,copied,copyFrame,afterCopyLive,afterCopyInv,copyEffect,copyInputs⟩ :=
    copy_checked a copyEntry initial current start finish cursor available next (with_todo afterCallLive _) afterCallInv resultInput
  let compareEntry := { n with todo := c.todo }
  obtain ⟨t,compared,compareFrame,afterLive,afterInv,compareEffect,flag⟩ :=
    comparison_checked a compareEntry initial current start finish cursor available next (with_todo afterCopyLive _) afterCopyInv copyInputs
  have paired : Checked lexerS3 a (.seq (lookaheadStatement .comment) copyResult)
      { c with todo := .stmt comparison :: c.todo } .normal [] n := checked_seq called copied
  have tailShape : callTail = .seq (.seq (lookaheadStatement .comment) copyResult) comparison := rfl
  have checked : Checked lexerS3 a callTail c .normal [] t := by
    rw [tailShape]
    exact checked_seq paired compared
  have firstEffect : Effect LaserFragment.fn_934 c n (fun _ => False) := callEffect.trans copyEffect
  have effect : Effect LaserFragment.fn_934 c t (fun _ => False) := firstEffect.trans compareEffect
  exact ⟨t,checked,afterLive,afterInv,effect,flag⟩

 theorem arm_checked (a : EntryInput) (helpers : HelperSummaries a) (c : Config)
    (initial current : LexState) (start finish cursor available : Nat)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available) (inside : cursor < finish) :
    ∃ t, Checked lexerS3 a arm c .normal [] t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Effect LaserFragment.fn_934 c t (fun _ => False) ∧
      Inputs t [("$shortCircuitResult18",.bool
        (decide (c.state.mem (a.source+BitVec.ofNat 64 (cursor+1)) = 47)))] := by
  let argEntry := { c with todo := .stmt callTail :: c.todo }
  obtain ⟨m,args,frame,localEffect,afterArgsLive,afterArgsInv,argument⟩ :=
    arguments_checked a argEntry initial current start finish cursor available (with_todo live _) inv inside
  let callEntry := { m with todo := c.todo }
  obtain ⟨t,tail,afterLive,afterInv,tailEffect,flag⟩ :=
    call_tail_checked a helpers callEntry initial current start finish cursor available (with_todo afterArgsLive _) afterArgsInv inside argument
  have callTailShape : arm = .seq arguments callTail := rfl
  have checked : Checked lexerS3 a arm c .normal [] t := by
    rw [callTailShape]
    exact checked_seq args tail
  have callers : m.callers = c.callers := by cases args.segment <;> assumption
  have argumentEffect : Effect LaserFragment.fn_934 c m (fun _ => False) :=
    effect_of_local live frame callers (localEffect.restrict (by
      intro name member
      rw [scan_readonly] at member
      exact List.mem_append_left _ member))
  have effect : Effect LaserFragment.fn_934 c t (fun _ => False) := argumentEffect.trans tailEffect
  refine ⟨t,checked,afterLive,afterInv,effect,?_⟩
  simpa only [callEntry,localEffect.2.1] using flag

#print axioms call_tail_checked
#print axioms arm_checked
end Validator.Showcase.FragmentV1.Lexer.Scan.Comment
