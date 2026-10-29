import S6.LexSpans.TopSource
import Validator.Showcase.LexerCore.RootIndentScan.PushStores

/-!
[inferred] Pushing writes precisely the two Level fields and increments the
real count local. The full source heap agrees with the checked S3 putLevel
model, including every untouched padding byte and initialization bit.
-- @ref LLP 0002.003.001#8-the-s6-pilot — actual pushed Level and source count.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 14000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def pushIndentScope (a : EntryInput) (scope : Scope) (count indent : Nat) : Scope :=
  storeField scope (recordAddress a.scratch count 0) indentField (u64 indent)
def pushAttributesScope (a : EntryInput) (scope : Scope) (count indent : Nat) : Scope :=
  storeField (pushIndentScope a scope count indent) (recordAddress a.scratch count 8) attributesField (.bool true)
def pushScope (a : EntryInput) (scope : Scope) (count indent : Nat) : Scope :=
  put (pushAttributesScope a scope count indent) "count" (Val.nat .size (count+1))
def pushStoresSource : List Surface.Stmt := [
  .set (.element "levels" (.var "count") "indent") (.var "indent"),
  .set (.element "levels" (.var "count") "attributes") (.boolean true),
  .addAssign (.local "count") (.num .size 1)]

theorem push_stores_shared (heap : Joint.Entry.heap c scope) :
    Joint.Entry.heap {c with state := RootSplit.IndentScan.putLevel a c.state count indent true site}
      (pushScope a scope count indent) := by
  constructor
  · simp only [pushScope,pushAttributesScope,pushIndentScope,put,storeField,
      RootSplit.IndentScan.putLevel,Hoare.storedState,recordAccess,State.markInitialized,
      RootSplit.IndentScan.levelByte,RootSplit.IndentScan.LevelField.field,
      indentField,attributesField,recordAddress,Nat.mul_comm,heap.1]
    rfl
  · simp only [pushScope,pushAttributesScope,pushIndentScope,put,storeField,
      RootSplit.IndentScan.putLevel,Hoare.storedState,recordAccess,State.markInitialized,
      RootSplit.IndentScan.levelByte,RootSplit.IndentScan.LevelField.field,
      indentField,attributesField,recordAddress,Nat.mul_comm,heap.2]
    rfl

theorem push_stores_source (source : LineSource a c scope l state count depth code bad)
    (inside : count < 5793) :
    ScanLine.Prefix fullLayouts fullProgram pushStoresSource scope .normal
      (pushScope a scope count (l.pos-state.base)) := by
  have geometry := level_source_geometry source.view.ir.1 false
  have first := level_store_scalar (s := scope) (field := "indent") (fld := indentField)
    (level_source_buffer source.view.params false) rfl inside geometry.1 geometry.2 (by decide) (by decide)
    (ExprPath.var source.view.countRead) (ExprPath.var source.line.indentRead) rfl
  have second := level_store_bool (s := pushIndentScope a scope count (l.pos-state.base)) (field := "attributes") (fld := attributesField)
    (level_source_buffer source.view.params.store false) rfl inside geometry.1 geometry.2 (by decide) (by decide)
    (ExprPath.var (show machineRead (pushIndentScope a scope count (l.pos-state.base)).context
      (pushIndentScope a scope count (l.pos-state.base)).loans "count" = .ok (Val.nat .size count) from source.view.countRead))
    (ExprPath.boolean (b := true)) rfl
  have third : ScanLine.Prefix fullLayouts fullProgram [.addAssign (.local "count") (.num .size 1)]
      (pushAttributesScope a scope count (l.pos-state.base)) .normal (pushScope a scope count (l.pos-state.base)) :=
    add_local_size (s := pushAttributesScope a scope count (l.pos-state.base)) source.view.countRead source.view.writableCount
      (by change count+1 ≤ 9007199254740991; omega) (by decide) ScanLine.Prefix.nil
  exact first.append (second.append third)

theorem LineSource.pushed (source : LineSource a c scope l state count depth code bad)
    (current : RootSplit.Current a t state (count+1)) (consumed : Inputs t [("consumed@5293",u64 a.n)])
    (heap : Joint.Entry.heap t (pushScope a scope count (l.pos-state.base))) :
    LineSource a t (pushScope a scope count (l.pos-state.base)) l state (count+1) depth code bad := by
  let middle := pushAttributesScope a scope count (l.pos-state.base)
  let final := pushScope a scope count (l.pos-state.base)
  have changed : S6.ScanLine.LocalEffect ["count"] middle final := S6.ScanLine.LocalEffect.put (by simp)
  have storedFields : Joint.FieldEntry.state middle state := state_store (state_store source.view.fields)
  have storedSchema : Schema.StateOK middle := schema_store (schema_store source.view.schema)
  obtain ⟨actual,read,agree⟩ := storedFields
  obtain ⟨typed,typedRead,plain⟩ := storedSchema
  have finalFields : Joint.FieldEntry.state final state :=
    ⟨actual,(changed.machineRead (by decide)).trans read,agree⟩
  have finalSchema : Schema.StateOK final := ⟨typed,(changed.machineRead (by decide)).trans typedRead,plain⟩
  have params := source.view.params.store.store.local changed (by
    intro name member
    simp [parameterNames] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp)
  have view : RootView a t final state (count+1) :=
    ⟨current,params,finalFields,finalSchema,consumed,read_put_scalar (Bool.or_eq_false_iff.mp source.view.writableCount).2,
      (changed.machineRead (by decide)).trans source.view.consumed,source.view.writableState,source.view.writableCount,source.view.writableConsumed,heap⟩
  have roots : RootRest scope final := by
    intro name absent
    exact read_put_other (s := middle) (name := "count") (value := Val.nat .size (count+1))
      (fun same => absent (by simp [rootWorkingNames,same]))
  exact ⟨view,source.line.after roots,(changed.machineRead (by decide)).trans source.savedCount,
    (changed.machineRead (by decide)).trans source.savedDepthRead,(changed.machineRead (by decide)).trans source.refusal,
    (changed.machineRead (by decide)).trans source.badCol,source.writableRefusal,source.writableBad⟩

#print axioms push_stores_source
end S6.LexSpans
