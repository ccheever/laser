import S6.LexSpans.SourceHeader

/-!
[inferred] A checked scalar State write moves its field to the front in the
actual Scope. All other source roots and all heap bytes are preserved.
-- @ref LLP 0002.003.001#8-the-s6-pilot — reusable noncanonical root State updates.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem state_store (fields : Joint.FieldEntry.state scope state) :
    Joint.FieldEntry.state (storeField scope addr fld value) state := by
  obtain ⟨actual,read,agree⟩ := fields
  exact ⟨actual,read,agree⟩

theorem schema_store (schema : Schema.StateOK scope) :
    Schema.StateOK (storeField scope addr fld value) := by
  obtain ⟨actual,read,plain⟩ := schema
  exact ⟨actual,read,plain⟩

theorem RootView.write_state (view : RootView a c source state count)
    (named : field ∈ stateNames)
    (current : RootSplit.Current a t (stateWithField state field n) count)
    (consumed : Inputs t [("consumed@5293",u64 a.n)])
    (heap : Joint.Entry.heap t source) :
    RootView a t (putField source "s" field (stateWriteValue field n))
      (stateWithField state field n) count := by
  have plain := (state_fields view.fields).1 field (stateWriteValue field (stateComponent state field)) (by
    simp only [stateNames,List.mem_cons,List.not_mem_nil,or_false] at named
    rcases named with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp [stateFields,stateWriteValue,stateComponent])
  have changed : S6.ScanLine.LocalEffect ["s"] source (putField source "s" field (stateWriteValue field n)) := field_effect plain
  exact ⟨current,view.params.state_put view.fields named,state_put view.fields named,
    Schema.state_put_ok view.schema view.fields named,consumed,
    (changed.machineRead (by decide)).trans view.countRead,(changed.machineRead (by decide)).trans view.consumed,
    view.writableState,view.writableCount,view.writableConsumed,
    heap.1.trans (congrArg State.mem changed.heap).symm,heap.2.trans (congrArg State.initialized changed.heap).symm⟩

end S6.LexSpans
