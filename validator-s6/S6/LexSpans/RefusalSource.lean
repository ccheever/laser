import S6.LexSpans.RefusalMemory
import S6.LexSpans.RecoverySyntax

/-!
[inferred] Appending a refusal executes exactly three checked u32 stores at
the real nref index. The complete heap/init matches the frozen refusal model.
-- @ref LLP 0002.003.001#8-the-s6-pilot — actual source refusal record stores.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.Recovery
open Hoare
set_option maxRecDepth 65536
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def refusalIdScope (a : EntryInput) (scope : Scope) (i code : Nat) : Scope :=
  storeField scope (refusalAddress a i 0) (refField "id" 0) (u32 code)
def refusalLineScope (a : EntryInput) (scope : Scope) (i code line : Nat) : Scope :=
  storeField (refusalIdScope a scope i code) (refusalAddress a i 4) (refField "line" 4) (u32 line)
def refusalFieldsScope (a : EntryInput) (scope : Scope) (i code line bad : Nat) : Scope :=
  storeField (refusalLineScope a scope i code line) (refusalAddress a i 8) (refField "col" 8) (u32 bad)

theorem refusal_fields_shared (heap : Joint.Entry.heap c scope) :
    Joint.Entry.heap {c with state := refusalModel a c.state i code line bad} (refusalFieldsScope a scope i code line bad) := by
  constructor
  · simp only [refusalFieldsScope,refusalLineScope,refusalIdScope,storeField,refusalModel,idModel,lineModel,colModel,
      storedState,recordAccess,State.markInitialized,RootSplit.Recovery.address,areaBuffer,areaLayout,RootSplit.Recovery.refusalLayout,
      refField,refusalAddress,heap.1]
  · simp only [refusalFieldsScope,refusalLineScope,refusalIdScope,storeField,refusalModel,idModel,lineModel,colModel,
      storedState,recordAccess,State.markInitialized,RootSplit.Recovery.address,areaBuffer,areaLayout,RootSplit.Recovery.refusalLayout,
      refField,refusalAddress,heap.2]

theorem refusal_fields_source (source : LineSource a c scope l state count depth code bad) (index : state.nref<20) :
    ScanLine.Prefix fullLayouts fullProgram [refusalIdSource,refusalLineSource,refusalColSource] scope .normal
      (refusalFieldsScope a scope state.nref code state.line bad) := by
  have nowrap : a.refusals.toNat+20*12 ≤ 2^64 := (area_facts source.view.ir.1 .refs).nowrap
  have alignment : a.refusals.toNat%4=0 := (source.view.ir.1.1.1.2.2.2.2.2.2.1 _ (area_member a .refs)).2.2
  have first := refusal_store_source (field := "id") (off := 0) source.view.params rfl index nowrap alignment
    (ExprPath.field (state_read (field := "nref") source.view.fields (by rfl))) (ExprPath.var source.refusal)
  let middle := refusalIdScope a scope state.nref code
  have middleFields : Joint.FieldEntry.state middle state := state_store source.view.fields
  have second := refusal_store_source (scope := middle) (field := "line") (off := 4) source.view.params.store rfl index nowrap alignment
    (ExprPath.field (state_read (field := "nref") middleFields (by rfl)))
    (ExprPath.field (state_read (field := "line") middleFields (by rfl)))
  let last := refusalLineScope a scope state.nref code state.line
  have lastFields : Joint.FieldEntry.state last state := state_store middleFields
  have lastBad : machineRead last.context last.loans "bad_col" = .ok (Val.nat .u32 bad) := source.badCol
  have third := refusal_store_source (scope := last) (field := "col") (off := 8) source.view.params.store.store rfl index nowrap alignment
    (ExprPath.field (state_read (field := "nref") lastFields (by rfl))) (ExprPath.var lastBad)
  exact first.append (second.append third)

#print axioms refusal_fields_source
end S6.LexSpans
