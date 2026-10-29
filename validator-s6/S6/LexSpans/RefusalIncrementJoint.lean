import S6.LexSpans.RefusalWriteJoint
import S6.LexSpans.RefusalIncrementExact

/-!
[inferred] The refusal count advances only after all three fields are written.
Its source write preserves the actual remaining State order and every heap bit.
-- @ref LLP 0002.003.001#8-the-s6-pilot — paired actual refusal-count increment.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.Recovery
open Hoare
set_option maxRecDepth 65536
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def refusalIncrementScope (scope : Scope) (state : LexState) : Scope := putField scope "s" "nref" (Val.nat .size (state.nref+1))

theorem refusal_increment_source_joint (written : Written a c state l.header.count depth l.next code bad)
    (source : LineSource a c scope l (depthState state depth) l.header.count depth code bad) (index : state.nref<20)
    (todo : c.todo = .stmt incPart::.stmt (.seq setRef stopPart)::rest) :
    ∃ t, Path a c t ∧ RecoveredReady a t state l.header.count depth l.next code bad ∧ t.todo = .stmt stopPart::rest ∧
      LineSource a t (refusalIncrementScope scope state) l (refusalState state depth) l.header.count depth code bad ∧
      ScanLine.Prefix fullLayouts fullProgram [.addAssign (.field "s" "nref") (.num .size 1)] scope .normal (refusalIncrementScope scope state) := by
  obtain ⟨t,path,ready,todo,effect⟩ := increment_exact written index todo
  have consumed : Inputs t [("consumed@5293",u64 a.n)] := by
    intro nv member; cases List.mem_singleton.mp member
    exact ready.reads ("consumed@5293",u64 a.n) (by simp [commonEnv])
  have stateEq : stateWithField (depthState state depth) "nref" (state.nref+1) = refusalState state depth := rfl
  have view : RootView a t (refusalIncrementScope scope state) (refusalState state depth) l.header.count := by
    simpa [stateEq,stateWriteValue,refusalIncrementScope] using source.view.write_state (field := "nref") (n := state.nref+1)
      (by decide) (by simpa only [stateEq] using ready.current) consumed
      ⟨effect.2.1.trans source.view.heap.1,effect.2.2.1.trans source.view.heap.2⟩
  have plain := (state_fields source.view.fields) "nref" (Val.nat .size state.nref) (by simp [stateFields,depthState])
  have changed : S6.ScanLine.LocalEffect ["s"] scope (refusalIncrementScope scope state) := field_effect plain
  have finalSource : LineSource a t (refusalIncrementScope scope state) l (refusalState state depth) l.header.count depth code bad :=
    ⟨view,source.line.after (RootRest.local changed (by simp [rootWorkingNames])),
      (changed.machineRead (by decide)).trans source.savedCount,(changed.machineRead (by decide)).trans source.savedDepthRead,
      (changed.machineRead (by decide)).trans source.refusal,(changed.machineRead (by decide)).trans source.badCol,
      source.writableRefusal,source.writableBad⟩
  have sourcePath : ScanLine.Prefix fullLayouts fullProgram [.addAssign (.field "s" "nref") (.num .size 1)] scope .normal (refusalIncrementScope scope state) := by
    apply ScanLine.Prefix.addField (value := Val.nat .size (state.nref+1)) source.view.writableState
      (state_read (field := "nref") source.view.fields (by rfl)) plain (ExprPath.num (k := .size) (n := 1) (by decide))
    · exact (checked_nat .size state.nref 1 (by change state.nref<2^64; omega) (by decide)).trans
        (by simp [show state.nref+1≤IntTy.size.max by change state.nref+1≤9007199254740991; omega])
    · exact ScanLine.Prefix.nil
  exact ⟨t,path,ready,todo,finalSource,sourcePath⟩

#print axioms refusal_increment_source_joint
end S6.LexSpans
