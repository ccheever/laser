import S6.LexSpans.RootRest
import S6.LexSpans.ManualSource
import S6.LexSpans.ManualExact

/-!
[inferred] The manual recovery arm pairs its checked IR stores with the real
source Token load/stores, exact heap projections, and updated root resources.
-- @ref LLP 0002.003.001#8-the-s6-pilot — declaration manual newline joint.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
open RootSplit.Snapshot RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 14000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem manual_stores_shared (heap : Joint.Entry.heap c source) :
    Joint.Entry.heap {c with state := manualModel a c.state ntok last}
      (manualStores a source ntok last) := by
  constructor
  · simp only [manualStores,manualStore2,manualStore1,manualStore0,manualStart,S6.ScanLine.bind,
      storeField,manualModel,manualRead,Simple.storeToken,Hoare.storedState,recordAccess,
      State.markInitialized,recoveredToken,heap.1]
    rfl
  · simp only [manualStores,manualStore2,manualStore1,manualStore0,manualStart,S6.ScanLine.bind,
      storeField,manualModel,manualRead,Simple.storeToken,Hoare.storedState,recordAccess,
      State.markInitialized,recoveredToken,heap.2]
    rfl

theorem manual_joint (view : RootView a c source current count)
    (stack : IndentStack a c a.scratch count paid)
    (positive : 0 < current.ntok) (credit : Credit a current.ntok 1) :
    ∃ t final, Checked lexerS3 a manualNewline c .normal [] t ∧
      Effect lexSpansFn c t (TokenRange a current.ntok 1) ∧
      RootView a t final {current with ntok := current.ntok+1} count ∧
      IndentStack a t a.scratch count paid ∧ Keeps manualKeep c t ∧
      ScanLine.Prefix fullLayouts fullProgram manualSource source .normal final ∧ RootRest source final := by
  obtain ⟨t,checked,effect,currentT,stackT,keeps,memory,initialized⟩ :=
    manual_exact a c current count paid view.ir stack positive credit
  let last := readToken c.state.mem a.tokens (current.ntok-1)
  let middle := manualStores a source current.ntok last
  let final := manualFinal a source current.ntok last
  have started := view.bind_aux (name := "last") (mutable_ := false) (value := .record (tokenValues last)) (by decide) (by decide)
  have params : Parameters a middle := started.params.store.store.store.store
  have fields : Joint.FieldEntry.state middle current := state_store (state_store (state_store (state_store started.fields)))
  have schema : Schema.StateOK middle := schema_store (schema_store (schema_store (schema_store started.schema)))
  have plain := (state_fields fields) "ntok" (Val.nat .size current.ntok) (by simp [stateFields])
  have changed : S6.ScanLine.LocalEffect ["s"] middle final := field_effect plain
  have storedHeap := manual_stores_shared (a := a) (ntok := current.ntok) (last := last) view.heap
  have heap : Joint.Entry.heap t middle := ⟨memory.trans storedHeap.1,initialized.trans storedHeap.2⟩
  have consumed : Inputs t [("consumed@5293",u64 a.n)] := by
    intro pair member
    cases List.mem_singleton.mp member
    rw [keeps _ (by simp [manualKeep,keep])]
    exact view.irConsumed _ (by simp)
  have resultView : RootView a t final {current with ntok := current.ntok+1} count :=
    ⟨currentT,params.state_put fields (by decide : "ntok" ∈ stateNames),
      state_put fields (by decide : "ntok" ∈ stateNames),
      Schema.state_put_ok schema fields (by decide : "ntok" ∈ stateNames),consumed,
      (changed.machineRead (by decide)).trans started.countRead,(changed.machineRead (by decide)).trans started.consumed,
      started.writableState,started.writableCount,started.writableConsumed,
      heap.1.trans (congrArg State.mem changed.heap).symm,heap.2.trans (congrArg State.initialized changed.heap).symm⟩
  have inside : current.ntok < a.tokenCapacity := by have := credit.1; have := credit.2; omega
  have roots : RootRest source final := by
    intro name absent
    have noState : name ≠ "s" := by simpa only [List.mem_cons,List.not_mem_nil,or_false,not_or] using (fun h => absent (by simp [rootWorkingNames,h]))
    have noLast : name ≠ "last" := fun h => absent (by simp [rootWorkingNames,h])
    rw [changed.machineRead (by simpa only [List.mem_singleton] using noState)]
    exact read_bind_other (s := source) (name := "last") (mutable_ := false)
      (value := .record (tokenValues last)) noLast
  exact ⟨t,final,checked,effect,resultView,stackT,keeps,manual_source view positive inside,roots⟩

#print axioms manual_joint
end S6.LexSpans
