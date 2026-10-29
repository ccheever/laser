import S6.LexSpans.SnapshotJoint
import S6.LexSpans.IndentSyntax

/-!
[inferred] The snapshot's concrete source values establish the fresh bad_col
binding before any indentation arm. Unrelated caller loans remain arbitrary.
-- @ref LLP 0002.003.001#8-the-s6-pilot — actual pre-indentation source boundary.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 14000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

structure BeforeIndent (a : EntryInput) (c : Config) (scope : Scope) (l : RootSplit.Line)
    (state : LexState) (depth : Nat) : Prop where
  view : RootView a c scope state l.header.count
  line : LineLocals scope l.pos l.finish l.next l.tab (l.pos-state.base)
  savedCount : machineRead scope.context scope.loans "saved_count" = .ok (Val.nat .size l.header.count)
  savedDepth : machineRead scope.context scope.loans "saved_depth" = .ok (Val.nat .size depth)
  refusal : machineRead scope.context scope.loans "refusal" = .ok (Val.nat .u32 0)
  writableRefusal : (scope.readonly.contains "refusal" || scope.loans.contains "refusal") = false

def badScope (s : Scope) : Scope := bind s "bad_col" true (Val.nat .u32 1)

theorem BeforeIndent.bind_bad (source : BeforeIndent a c scope l state depth) :
    LineSource a c (badScope scope) l state l.header.count depth 0 1 := by
  have changed : S6.ScanLine.LocalEffect ["bad_col"] scope (badScope scope) := S6.ScanLine.LocalEffect.bind (by simp)
  exact ⟨source.view.bind_aux (by decide) (by decide),
    source.line.after (RootRest.local changed (by simp [rootWorkingNames])),
    (changed.machineRead (by decide)).trans source.savedCount,(changed.machineRead (by decide)).trans source.savedDepth,
    (changed.machineRead (by decide)).trans source.refusal,read_bind_scalar (source.view.params.locals "bad_col" (by decide)),
    (by simpa only [changed.readonly "refusal" (by decide),changed.loans] using source.writableRefusal),
    writable_bind_mutable (source.view.params.locals "bad_col" (by decide))⟩

theorem bind_bad_source : ScanLine.Prefix fullLayouts fullProgram [badBindingSource] scope .normal (badScope scope) :=
  ScanLine.Prefix.binding (ExprPath.num (k := .u32) (n := 1) (by decide)) ScanLine.Prefix.nil

theorem snapshot_line_joint (helpers : Joint.HelpersReady)
    (ready : RootSplit.LineReady a c l) (view : RootView a c scope (RootSplit.lineState l) l.header.count)
    (posSource : machineRead scope.context scope.loans "pos" = .ok (Val.nat .size l.pos))
    (endSource : machineRead scope.context scope.loans "end" = .ok (Val.nat .size l.finish))
    (nextSource : machineRead scope.context scope.loans "next" = .ok (Val.nat .size l.next))
    (tabSource : machineRead scope.context scope.loans "tab" = .ok (.bool l.tab)) :
    ∃ t state final, Hoare.CoreRules.Checked lexerS3 a RootSplit.Snapshot.snapshot
      {c with todo := .stmt RootSplit.afterSnapshot::RootSplit.marker l.header.s.base a.n} .normal [] t ∧
      Effect lexSpansFn c t (rootWrites a) ∧ RootSplit.SnapshotReady a t l state state.depth ∧
      BeforeIndent a t final l state state.depth ∧ ScanLine.Prefix fullLayouts fullProgram snapshotSource scope .normal final := by
  obtain ⟨t,state,final,checked,effect,ready,view,body,line,count,depth,refusal,writable⟩ :=
    snapshot_joint a helpers c l ready view posSource endSource nextSource tabSource
  exact ⟨t,state,final,checked,effect,ready,⟨view,line,count,depth,refusal,writable⟩,body⟩

#print axioms snapshot_line_joint
end S6.LexSpans
