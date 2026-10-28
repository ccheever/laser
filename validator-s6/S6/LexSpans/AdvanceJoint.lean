import S6.LexSpans.RecoverySyntax
import Validator.Showcase.LexerCore.RootStructural.Advance

/-!
[inferred] Both ordinary line paths write base=next on the actual State, then
return to the outer header with the saved consumed=n value and permissions.
-- @ref LLP 0002.003.001#8-the-s6-pilot — paired actual root base advance.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.Structural
open Hoare
set_option maxRecDepth 32768
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem advance_source_joint (view : RootView a c scope state count)
    (stack : IndentStack a c a.scratch count next) (bound : next≤a.n)
    (nextIR : Inputs c [("next@5638",u64 next),("consumed@5293",u64 a.n)])
    (nextRead : machineRead scope.context scope.loans "next" = .ok (Val.nat .size next)) :
    ∃ t, Checked lexerS3 a advance c .normal [] t ∧ Effect lexSpansFn c t (fun _ => False) ∧
      RootView a t (putField scope "s" "base" (Val.nat .size next)) {state with base:=next} count ∧
      IndentStack a t a.scratch count next ∧
      ScanLine.Prefix fullLayouts fullProgram [advanceSource] scope .normal (putField scope "s" "base" (Val.nat .size next)) := by
  obtain ⟨t,checked,effect,current,afterStack,consumed⟩ := advance_checked a c state count next view.ir stack bound nextIR
  have heap : Joint.Entry.heap t scope :=
    ⟨(funext fun x => (effect.2.2.2.2.1 x (by simp)).1).trans view.heap.1,
      (funext fun x => (effect.2.2.2.2.1 x (by simp)).2).trans view.heap.2⟩
  have finalView : RootView a t (putField scope "s" "base" (Val.nat .size next)) {state with base:=next} count := by
    simpa [stateWithField,stateWriteValue] using view.write_state (field := "base") (n := next) (by decide) current consumed heap
  exact ⟨t,checked,effect,finalView,afterStack,state_set_path view.fields (by decide : "base"∈stateNames) view.writableState (ExprPath.var nextRead)⟩

theorem RootView.header (view : RootView a head.c scope head.s head.count) (inv : HeaderInv a head) : Header a head scope :=
  ⟨inv,view.params,view.fields,view.countRead,view.consumed,view.writableState,view.writableCount,view.writableConsumed,
    view.heap.1,view.heap.2,(by simp [InoutsAgree,lexSpansFn,LaserFragment.fn_935])⟩

#print axioms advance_source_joint
end S6.LexSpans
