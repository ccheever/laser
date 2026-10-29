import S6.LexSpans.LevelShared
import S6.LexSpans.CopyExact

/-!
[inferred] Snapshot copies execute the two source stores in order. Their heap
projections equal S3's copy model at all addresses, not merely initialized fields.
-- @ref LLP 0002.003.001#8-the-s6-pilot — exact live-to-saved source copy body.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def copyIndentScope (a : EntryInput) (s : Scope) (i : Nat) : Scope :=
  storeField s (recordAddress (savedBase a) i 0) indentField
    (indentField.ty.read s.context.heap.mem (recordAddress a.scratch i 0))
def copyScope (a : EntryInput) (s : Scope) (i : Nat) : Scope :=
  let first := copyIndentScope a s i
  storeField first (recordAddress (savedBase a) i 8) attributesField
    (attributesField.ty.read first.context.heap.mem (recordAddress a.scratch i 8))
def copyBodySource : List Surface.Stmt := [
  .set (.element "saved" (.var "j") "indent") (.element "levels" (.var "j") "indent"),
  .set (.element "saved" (.var "j") "attributes") (.element "levels" (.var "j") "attributes")]

theorem copy_indent_shared (heap : Joint.Entry.heap c scope) :
    Joint.Entry.heap {c with state := RootSplit.Snapshot.copyIndent a c.state i} (copyIndentScope a scope i) := by
  constructor
  · simp only [copyIndentScope,storeField,RootSplit.Snapshot.copyIndent,Hoare.storedState,recordAccess,State.markInitialized,
      indentField,RootSplit.Snapshot.indentField,RootSplit.Snapshot.levelAddress,levelBase,RootSplit.Snapshot.levelBase,Bool.false_eq_true,↓reduceIte,recordAddress,heap.1]
  · simp only [copyIndentScope,storeField,RootSplit.Snapshot.copyIndent,Hoare.storedState,recordAccess,State.markInitialized,
      indentField,RootSplit.Snapshot.indentField,RootSplit.Snapshot.levelAddress,levelBase,RootSplit.Snapshot.levelBase,Bool.false_eq_true,↓reduceIte,recordAddress,heap.2]

theorem copy_shared (heap : Joint.Entry.heap c scope) :
    Joint.Entry.heap {c with state := RootSplit.Snapshot.copyModel a c.state i} (copyScope a scope i) := by
  have first := copy_indent_shared (a := a) (i := i) heap
  have firstMem : (RootSplit.Snapshot.copyIndent a c.state i).mem = (copyIndentScope a scope i).context.heap.mem := first.1
  have firstInit : (RootSplit.Snapshot.copyIndent a c.state i).initialized = (copyIndentScope a scope i).context.heap.initialized := first.2
  constructor
  · simp only [copyScope,storeField,RootSplit.Snapshot.copyModel,Hoare.storedState,recordAccess,State.markInitialized,
      attributesField,RootSplit.Snapshot.attrField,RootSplit.Snapshot.levelAddress,levelBase,RootSplit.Snapshot.levelBase,Bool.false_eq_true,↓reduceIte,recordAddress,firstMem]
  · simp only [copyScope,storeField,RootSplit.Snapshot.copyModel,Hoare.storedState,recordAccess,State.markInitialized,
      attributesField,RootSplit.Snapshot.attrField,RootSplit.Snapshot.levelAddress,levelBase,RootSplit.Snapshot.levelBase,Bool.false_eq_true,↓reduceIte,recordAddress,firstInit]

theorem copy_source (params : Parameters a scope) (buffers : RootBuffers a c)
    (heap : Joint.Entry.heap c scope) (prefix_ : LevelPrefix c a.scratch count)
    (inside : i < count) (cap : count ≤ 5793)
    (index : machineRead scope.context scope.loans "j" = .ok (Val.nat .size i)) :
    ScanLine.Prefix fullLayouts fullProgram copyBodySource scope .normal (copyScope a scope i) := by
  have savedGeo := level_source_geometry buffers true
  have liveGeo := level_source_geometry buffers false
  have initialized := RootSplit.Snapshot.copy_reads_initialized prefix_ inside
  have rhs := level_indent_source params buffers heap false initialized.1 (by omega) (ExprPath.var index)
  have first : ScanLine.Prefix fullLayouts fullProgram [copyBodySource[0]] scope .normal (copyIndentScope a scope i) := by
    apply level_store_scalar (level_source_buffer params true) (fld := indentField) (field := "indent")
      rfl (by omega) savedGeo.1 savedGeo.2 (by decide) (by decide) (ExprPath.var index)
    · simpa only [heap.1,levelName,levelBase,RootSplit.Snapshot.levelName,RootSplit.Snapshot.levelBase,Bool.false_eq_true,↓reduceIte] using rhs
    · rfl
  let middle := copyIndentScope a scope i
  have middleParams : Parameters a middle := params.store
  have middleIndex : machineRead middle.context middle.loans "j" = .ok (Val.nat .size i) := index
  have middleHeap := copy_indent_shared (a := a) (i := i) heap
  have middleInit : (RootSplit.Snapshot.copyIndent a c.state i).initialized = middle.context.heap.initialized := middleHeap.2
  have sourceInit : initializedRange middle.context.heap (recordAddress a.scratch i 8) 1 = true := by
    simpa only [initializedRange,RootSplit.Snapshot.levelAddress,RootSplit.Snapshot.levelBase,Bool.false_eq_true,↓reduceIte,middleInit,recordAddress] using initialized.2
  have rhsAttr : ExprPath fullLayouts fullProgram (.element "levels" (.var "j") "attributes") middle
      (.bool (middle.context.heap.mem (recordAddress a.scratch i 8) != 0)) middle := by
    apply ExprPath.index (ExprPath.var middleIndex) (nat_value .size i (by change i < 2^64; omega))
    exact level_read (level_source_buffer middleParams false) rfl (by omega) liveGeo.1 liveGeo.2
      (by decide) (by decide) sourceInit rfl
  have second : ScanLine.Prefix fullLayouts fullProgram [copyBodySource[1]] middle .normal (copyScope a scope i) := by
    exact level_store_bool (level_source_buffer middleParams true) (fld := attributesField) (field := "attributes") rfl (by omega) savedGeo.1 savedGeo.2
      (by decide) (by decide) (ExprPath.var middleIndex) rhsAttr rfl
  exact first.append second

#print axioms copy_source
#print axioms copy_shared
end S6.LexSpans
