import S6.LexSpans.AttributesJoint
import S6.LexSpans.NewlineJoint

/-!
[inferred] Classification cleanup and the optional newline are composed along
the frozen sequence tree, from the actual source scope after scanning.
-- @ref LLP 0002.003.001#8-the-s6-pilot — complete paired successful-line subtree.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.Structural
open Hoare Hoare.Symbolic
set_option maxRecDepth 65536
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def successSource : List Surface.Stmt := [attrStatementSource,newlineStatementSource]

theorem success_source_joint (helpers : Joint.HelpersReady) (view : RootView a c scope state count)
    (stack : IndentStack a c a.scratch count paid)
    (ordered : state.base ≤ finish) (finishBound : finish ≤ a.n)
    (finishRead : Inputs c [("end@5725",u64 finish)])
    (endRead : machineRead scope.context scope.loans "end" = .ok (Val.nat .size finish))
    (credit : Credit a state.ntok (if state.nref=0 ∧ state.depth=0 then 1 else 0)) :
    ∃ t final, Checked lexerS3 a success c .normal [] t ∧ Effect LaserFragment.fn_935 c t (rootWrites a) ∧
      RootView a t final (newlined state) count ∧ IndentStack a t a.scratch count paid ∧ KeepRest c t ∧
      ScanLine.Prefix fullLayouts fullProgram successSource scope .normal final ∧ RootRest scope final := by
  let d := {c with todo := .stmt newline::c.todo}
  obtain ⟨m,middle,ha,ea,ka,va,sa,sourceAttrs,roots⟩ := attributes_source_joint (view.with_todo (todo := d.todo)) stack
  let next := {m with todo := c.todo}
  have finishIR : Inputs next [("end@5725",u64 finish)] := by
    intro nv member; cases List.mem_singleton.mp member
    exact (ka "end@5725" (by simp [keep])).trans (finishRead ("end@5725",u64 finish) (by simp))
  have finishSource : machineRead middle.context middle.loans "end" = .ok (Val.nat .size finish) :=
    (roots "end" (by decide)).trans endRead
  obtain ⟨t,final,hn,en,vn,sn,kn,sourceNewline,newlineRoots⟩ := newline_source_joint helpers
    (va.with_todo (todo := next.todo)) sa finishSource ordered finishBound finishIR credit
  have checked : Checked lexerS3 a success c .normal [] t := by
    rw [success_shape]
    exact checked_seq ha hn
  exact ⟨t,final,checked,ea.trans en,vn,sn,ka.rest.trans kn,sourceAttrs.append sourceNewline,roots.root.trans newlineRoots⟩

#print axioms success_source_joint
end S6.LexSpans
