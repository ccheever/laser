import S6.LexSpans.LevelShared
import Validator.Showcase.LexerCore.RootRecovery.Model
import Validator.Showcase.LexerCore.RootRecovery.CopyFacts

/-!
[inferred] Recovery copies execute the two source stores in order. Their heap
projections equal S3's copy model at all addresses, not merely initialized fields.
-- @ref LLP 0002.003.001#8-the-s6-pilot — exact saved-to-live source copy body.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def restoreIndentScope (a : EntryInput) (s : Scope) (i : Nat) : Scope :=
  storeField s (recordAddress a.scratch i 0) indentField
    (indentField.ty.read s.context.heap.mem (recordAddress (savedBase a) i 0))
def restoreScopeCopy (a : EntryInput) (s : Scope) (i : Nat) : Scope :=
  let first := restoreIndentScope a s i
  storeField first (recordAddress a.scratch i 8) attributesField
    (attributesField.ty.read first.context.heap.mem (recordAddress (savedBase a) i 8))
def restoreBodySource : List Surface.Stmt := [
  .set (.element "levels" (.var "j") "indent") (.element "saved" (.var "j") "indent"),
  .set (.element "levels" (.var "j") "attributes") (.element "saved" (.var "j") "attributes")]

theorem restore_indent_shared (heap : Joint.Entry.heap c scope) :
    Joint.Entry.heap {c with state := RootSplit.Recovery.copyWriteIndent a c.state i} (restoreIndentScope a scope i) := by
  constructor
  · simp only [restoreIndentScope,storeField,RootSplit.Recovery.copyWriteIndent,Hoare.storedState,recordAccess,State.markInitialized,
      indentField,RootSplit.Recovery.indentField,RootSplit.Recovery.copyReadIndent,RootSplit.Recovery.address,RootSplit.Recovery.areaBuffer,RootSplit.Recovery.areaLayout,RootSplit.Recovery.levelLayout,recordAddress,levelLayout,heap.1]
  · simp only [restoreIndentScope,storeField,RootSplit.Recovery.copyWriteIndent,Hoare.storedState,recordAccess,State.markInitialized,
      indentField,RootSplit.Recovery.indentField,RootSplit.Recovery.copyReadIndent,RootSplit.Recovery.address,RootSplit.Recovery.areaBuffer,RootSplit.Recovery.areaLayout,RootSplit.Recovery.levelLayout,recordAddress,levelLayout,heap.2]

theorem restore_shared (heap : Joint.Entry.heap c scope) :
    Joint.Entry.heap {c with state := RootSplit.Recovery.copyModel a c.state i} (restoreScopeCopy a scope i) := by
  have first := restore_indent_shared (a := a) (i := i) heap
  have firstMem : (RootSplit.Recovery.copyWriteIndent a c.state i).mem = (restoreIndentScope a scope i).context.heap.mem := first.1
  have firstInit : (RootSplit.Recovery.copyWriteIndent a c.state i).initialized = (restoreIndentScope a scope i).context.heap.initialized := first.2
  constructor
  · simp only [restoreScopeCopy,storeField,RootSplit.Recovery.copyModel,Hoare.storedState,recordAccess,State.markInitialized,
      attributesField,RootSplit.Recovery.attributeField,RootSplit.Recovery.copyReadAttribute,RootSplit.Recovery.address,RootSplit.Recovery.areaBuffer,RootSplit.Recovery.areaLayout,RootSplit.Recovery.levelLayout,recordAddress,levelLayout,firstMem]
  · simp only [restoreScopeCopy,storeField,RootSplit.Recovery.copyModel,Hoare.storedState,recordAccess,State.markInitialized,
      attributesField,RootSplit.Recovery.attributeField,RootSplit.Recovery.copyReadAttribute,RootSplit.Recovery.address,RootSplit.Recovery.areaBuffer,RootSplit.Recovery.areaLayout,RootSplit.Recovery.levelLayout,recordAddress,levelLayout,firstInit]

theorem restore_source (params : Parameters a scope) (buffers : RootBuffers a c)
    (heap : Joint.Entry.heap c scope) (prefix_ : LevelPrefix c (savedBase a) count)
    (inside : i < count) (cap : count ≤ 5793)
    (index : machineRead scope.context scope.loans "j" = .ok (Val.nat .size i)) :
    ScanLine.Prefix fullLayouts fullProgram restoreBodySource scope .normal (restoreScopeCopy a scope i) := by
  have savedGeo := level_source_geometry buffers false
  have liveGeo := level_source_geometry buffers true
  have initialized := RootSplit.Recovery.saved_read_initialized prefix_ inside
  have indentInit : initializedRange c.state (recordAddress (savedBase a) i 0) 8 = true := by
    simpa only [RootSplit.Recovery.address,RootSplit.Recovery.areaBuffer,RootSplit.Recovery.areaLayout,RootSplit.Recovery.levelLayout,levelLayout,recordAddress] using initialized.1
  have attributeInit := RootSplit.Recovery.saved_attribute_initialized buffers prefix_ inside cap
  have rhs := level_indent_source params buffers heap true indentInit (by omega) (ExprPath.var index)
  have first : ScanLine.Prefix fullLayouts fullProgram [restoreBodySource[0]] scope .normal (restoreIndentScope a scope i) := by
    apply level_store_scalar (level_source_buffer params false) (fld := indentField) (field := "indent")
      rfl (by omega) savedGeo.1 savedGeo.2 (by decide) (by decide) (ExprPath.var index)
    · simpa only [heap.1,levelName,levelBase,RootSplit.Snapshot.levelName,RootSplit.Snapshot.levelBase,Bool.true_eq_false,↓reduceIte] using rhs
    · rfl
  let middle := restoreIndentScope a scope i
  have middleParams : Parameters a middle := params.store
  have middleIndex : machineRead middle.context middle.loans "j" = .ok (Val.nat .size i) := index
  have middleHeap := restore_indent_shared (a := a) (i := i) heap
  have middleInit : (RootSplit.Recovery.copyWriteIndent a c.state i).initialized = middle.context.heap.initialized := middleHeap.2
  have sourceInit : initializedRange middle.context.heap (recordAddress (savedBase a) i 8) 1 = true := by
    simpa only [initializedRange,RootSplit.Recovery.address,RootSplit.Recovery.areaBuffer,RootSplit.Recovery.areaLayout,RootSplit.Recovery.levelLayout,
      levelLayout,middleInit,recordAddress] using attributeInit
  have rhsAttr : ExprPath fullLayouts fullProgram (.element "saved" (.var "j") "attributes") middle
      (.bool (middle.context.heap.mem (recordAddress (savedBase a) i 8) != 0)) middle := by
    apply ExprPath.index (ExprPath.var middleIndex) (nat_value .size i (by change i < 2^64; omega))
    exact level_read (level_source_buffer middleParams true) rfl (by omega) liveGeo.1 liveGeo.2
      (by decide) (by decide) sourceInit rfl
  have second : ScanLine.Prefix fullLayouts fullProgram [restoreBodySource[1]] middle .normal (restoreScopeCopy a scope i) := by
    exact level_store_bool (level_source_buffer middleParams false) (fld := attributesField) (field := "attributes") rfl (by omega) savedGeo.1 savedGeo.2
      (by decide) (by decide) (ExprPath.var middleIndex) rhsAttr rfl
  exact first.append second

#print axioms restore_source
#print axioms restore_shared
end S6.LexSpans
