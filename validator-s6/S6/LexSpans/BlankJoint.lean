import S6.LexSpans.BlankIR
import S6.LexSpans.BlankSource

/-!
[inferred] The actual routing bit selects the same source branch and IR branch.
On a blank line, the real move-to-front base write supplies the next root entry.
-- @ref LLP 0002.003.001#8-the-s6-pilot — non-vacuous State entry on the blank outer back edge.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 14000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def blankScope (source : Scope) (next : Nat) (flag : Bool) : Scope :=
  if flag then putField source "s" "base" (Val.nat .size next) else source

theorem blank_joint (helpers : Joint.HelpersReady) (view : RootView a c source current count)
    (header : SpaceSource a source pos finish tab) (ordered : pos ≤ finish) (bound : finish ≤ a.n)
    (nextBound : next ≤ a.n)
    (ready : RootPhysical.Ready a current count (RootPhysical.lineLocals pos finish next tab) c)
    (nextRead : machineRead source.context source.loans "next" = .ok (Val.nat .size next)) :
    ∃ t flag, RootPhysical.SegmentRun a RootPhysical.blankBranch c (if flag then .continueLoop else .normal) t ∧
      RootView a t (blankScope source next flag) (if flag then {current with base := next} else current) count ∧
      RootPhysical.Ready a (if flag then {current with base := next} else current) count (RootPhysical.lineLocals pos finish next tab) t ∧
      ScanLine.Prefix fullLayouts fullProgram [.branch blankCondition blankBody []] source
        (if flag then .continueLoop else .normal) (blankScope source next flag) ∧
      (flag = false → pos < finish ∧ ¬(byteAt a t.state.mem pos = 47 ∧ byteAt a t.state.mem (pos+1) = 47)) := by
  obtain ⟨t,flag,run,after,nonblank,flagEq⟩ := BlankIR.blank_branch_exact a (helper_summaries a) c current count pos finish next tab
    ready ordered bound nextBound
  have condition := blank_test_source helpers view header ordered bound
  have condition' : ExprPath fullLayouts fullProgram blankCondition source (.bool flag) source := by
    simpa only [flagEq] using condition
  have irConsumed : Inputs t [("consumed@5293",u64 a.n)] := by
    intro pair member
    cases List.mem_singleton.mp member
    exact after.2 _ (by simp)
  have plainBase := (state_fields view.fields) "base" (Val.nat .size current.base) (by simp [stateFields])
  have changed : S6.ScanLine.LocalEffect ["s"] source (putField source "s" "base" (Val.nat .size next)) := field_effect plainBase
  have heap : Joint.Entry.heap t source :=
    ⟨run.effect.memory.trans view.heap.1,run.effect.initialized.trans view.heap.2⟩
  cases hf : flag with
  | false =>
    have finalView : RootView a t source current count :=
      view.at_ir (by simpa only [hf,ite_false,Bool.false_eq_true] using after.1) irConsumed heap
    have sourcePath : ScanLine.Prefix fullLayouts fullProgram [.branch blankCondition blankBody []] source .normal source :=
      ScanLine.Prefix.branch (by simpa only [hf] using condition') ScanLine.Prefix.nil
    exact ⟨t,false,by simpa only [hf,Bool.false_eq_true,ite_false] using run,finalView,
      by simpa only [hf,Bool.false_eq_true,ite_false] using after,sourcePath,by simpa only [hf] using nonblank⟩
  | true =>
    have sourceFields : Joint.FieldEntry.state (putField source "s" "base" (Val.nat .size next)) {current with base := next} :=
      state_put view.fields (by decide : "base" ∈ stateNames)
    have sourceSchema := Schema.state_put_ok view.schema view.fields (n := next) (by decide : "base" ∈ stateNames)
    have finalView : RootView a t (putField source "s" "base" (Val.nat .size next)) {current with base := next} count :=
      ⟨by simpa only [hf,ite_true] using after.1,view.params.state_put view.fields (by decide : "base" ∈ stateNames),
        sourceFields,sourceSchema,irConsumed,(changed.machineRead (by decide)).trans view.countRead,
        (changed.machineRead (by decide)).trans view.consumed,view.writableState,view.writableCount,view.writableConsumed,
        heap.1.trans (congrArg State.mem changed.heap).symm,heap.2.trans (congrArg State.initialized changed.heap).symm⟩
    have sourcePath : ScanLine.Prefix fullLayouts fullProgram [.branch blankCondition blankBody []] source .continueLoop
        (putField source "s" "base" (Val.nat .size next)) := by
      apply ScanLine.Prefix.branch (by simpa only [hf] using condition')
      simpa only [List.append_nil,↓reduceIte] using blank_body_source view nextRead
    exact ⟨t,true,by simpa only [hf,ite_true] using run,finalView,
      by simpa only [hf,ite_true] using after,sourcePath,by intro impossible; cases impossible⟩

#print axioms blank_joint
end S6.LexSpans
