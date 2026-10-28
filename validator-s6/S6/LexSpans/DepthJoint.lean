import S6.LexSpans.RecoverySyntax
import S6.LexSpans.RestorePair
import S6.LexSpans.DepthExact
import S6.LexSpans.TopSource

/-!
[inferred] The source seen test chooses zero or saved_depth, then writes the
actual depth field to the front of State. No source record is reordered.
-- @ref LLP 0002.003.001#8-the-s6-pilot — paired actual recovery depth assignment.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.Recovery
open Hoare Hoare.CoreRules
set_option maxRecDepth 65536
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def restoredDepthScope (scope : Scope) (state : LexState) (depth : Nat) : Scope :=
  putField scope "s" "depth" (Val.nat .size (if state.seen>0 then 0 else depth))

theorem depth_source_joint (ready : Ready a c state l.header.count depth l.next code bad)
    (source : LineSource a c scope l state l.header.count depth code bad)
    (stack : IndentStack a c a.scratch l.header.count state.base) (depthBound : depth ≤ state.base)
    (todo : c.todo = .stmt depthPart::rest) :
    ∃ t, Path a c t ∧ t.todo = rest ∧ DepthReady a t state l.header.count depth l.next code bad ∧
      Inputs t (("$index287",u64 state.nref)::commonEnv a (depthState state depth) l.header.count l.header.count depth l.next code bad) ∧
      LineSource a t (restoredDepthScope scope state depth) l (depthState state depth) l.header.count depth code bad ∧
      ScanLine.Prefix fullLayouts fullProgram [depthStatementSource] scope .normal (restoredDepthScope scope state depth) := by
  obtain ⟨t,path,todo,after,inputs,effect⟩ := prepare_depth_exact ready stack depthBound todo
  have depthValue : ExprPath fullLayouts fullProgram depthValueSource scope
      (Val.nat .size (if state.seen>0 then 0 else depth)) scope := by
    have seenBound : state.seen < 2^64 := by have hn : a.n ≤ 16777214 := ready.buffers.1.1.1; have := ready.bounded.2.2.2.2.2.1; omega
    have test := size_gt_source (ExprPath.field (state_read (field := "seen") source.view.fields (by rfl)))
      (ExprPath.num (k := .size) (n := 0) (by decide)) seenBound (by decide)
    apply ExprPath.conditional test
    by_cases seen : state.seen>0
    · simpa only [seen,decide_true,ite_true] using (ExprPath.num (layouts := fullLayouts) (p := fullProgram) (k := .size) (n := 0) (s := scope) (by decide))
    · simpa only [seen,decide_false,Bool.false_eq_true,ite_false] using (ExprPath.var (layouts := fullLayouts) (p := fullProgram) source.savedDepthRead)
  have sourcePath : ScanLine.Prefix fullLayouts fullProgram [depthStatementSource] scope .normal (restoredDepthScope scope state depth) :=
    state_set_path source.view.fields (by decide : "depth" ∈ stateNames) source.view.writableState depthValue
  have consumed : Inputs t [("consumed@5293",u64 a.n)] := by
    intro nv member; cases List.mem_singleton.mp member
    exact after.reads ("consumed@5293",u64 a.n) (by simp [commonEnv])
  have stateEq : stateWithField state "depth" (if state.seen>0 then 0 else depth) = depthState state depth := rfl
  have view : RootView a t (restoredDepthScope scope state depth) (depthState state depth) l.header.count := by
    simpa [stateEq,stateWriteValue,restoredDepthScope] using source.view.write_state (field := "depth")
      (n := if state.seen>0 then 0 else depth) (by decide)
      (by simpa only [stateEq] using after.current) consumed
      ⟨effect.2.1.trans source.view.heap.1,effect.2.2.1.trans source.view.heap.2⟩
  have plain := (state_fields source.view.fields).1 "depth" (Val.nat .size state.depth) (by simp [stateFields])
  have changed : S6.ScanLine.LocalEffect ["s"] scope (restoredDepthScope scope state depth) := field_effect plain
  have roots : RootRest scope (restoredDepthScope scope state depth) := RootRest.local changed (by simp [rootWorkingNames])
  have finalSource : LineSource a t (restoredDepthScope scope state depth) l (depthState state depth) l.header.count depth code bad :=
    ⟨view,source.line.after roots,(changed.machineRead (by decide)).trans source.savedCount,
      (changed.machineRead (by decide)).trans source.savedDepthRead,(changed.machineRead (by decide)).trans source.refusal,
      (changed.machineRead (by decide)).trans source.badCol,source.writableRefusal,source.writableBad⟩
  exact ⟨t,path,todo,after,inputs,finalSource,sourcePath⟩

#print axioms depth_source_joint
end S6.LexSpans
