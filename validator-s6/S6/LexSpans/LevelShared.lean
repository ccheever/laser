import S6.LexSpans.LevelOps
import S6.LexSpans.SourceHeader
import Validator.Showcase.LexerCore.RootSnapshot.CopyFacts

/-!
[inferred] Shared Level reads use initialized field bytes in the actual source
heap. The descriptor, address and raw bits are the same as S3's live/saved view.
-- @ref LLP 0002.003.001#8-the-s6-pilot — reuse typed scratch access at exact source scopes.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 10000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

abbrev levelName := RootSplit.Snapshot.levelName
abbrev levelBase := RootSplit.Snapshot.levelBase
abbrev levelRole (saved : Bool) : BufferRole := if saved then .saved else .levels

theorem level_source_buffer (params : Parameters a s) (saved : Bool) :
    s.context.buffer (levelName saved) = .ok (levelView (levelName saved) (levelRole saved) (levelBase a saved)) := by
  cases saved
  · exact buffer_of_machine_read params.levels
  · exact buffer_of_machine_read params.saved

theorem level_source_geometry (buffers : RootBuffers a c) (saved : Bool) :
    (levelBase a saved).toNat+5793*16 ≤ 2^64 ∧ (levelBase a saved).toNat % 8 = 0 :=
  ⟨RootSplit.Snapshot.level_nowrap buffers saved,
    (buffers.1.1.2.2.2.2.2.2.1 _ (RootSplit.Snapshot.levelRegion_member a saved)).2.2⟩

theorem level_init_shared (shared : Joint.Entry.heap c scope)
    (prefix_ : LevelPrefix c (levelBase a saved) count) (inside : i < count)
    (fits : off+bytes ≤ 9) :
    initializedRange scope.context.heap (recordAddress (levelBase a saved) i off) bytes = true := by
  apply List.all_eq_true.mpr
  intro j member
  have bound : j < bytes := List.mem_range.mp member
  have initialized := prefix_ i inside (off+j) (by omega)
  rw [shared.2] at initialized
  simpa only [recordAddress,BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq,Nat.mul_comm,BitVec.add_assoc] using initialized

theorem level_indent_source (params : Parameters a scope) (buffers : RootBuffers a c)
    (heap : Joint.Entry.heap c scope) (saved : Bool)
    (initialized : initializedRange c.state (recordAddress (levelBase a saved) i 0) 8 = true)
    (inside : i < 5793)
    (index : ExprPath fullLayouts fullProgram indexExpr scope (Val.nat .size i) scope) :
    ExprPath fullLayouts fullProgram (.element (levelName saved) indexExpr "indent") scope
      (.scalar .size ((.int .w64 .unsigned .size : Ty).read c.state.mem (recordAddress (levelBase a saved) i 0))) scope := by
  have geometry := level_source_geometry buffers saved
  have init : initializedRange scope.context.heap (recordAddress (levelBase a saved) i 0) 8 = true := by
    simpa only [initializedRange,heap.2] using initialized
  apply ExprPath.index index (nat_value .size i (by change i < 2^64; omega))
  apply level_read (level_source_buffer params saved) (fld := indentField) (field := "indent")
    rfl inside geometry.1 geometry.2 (by cases saved <;> decide) (by cases saved <;> decide) init
  rw [←heap.1]
  rfl

theorem level_attributes_source (params : Parameters a scope) (buffers : RootBuffers a c)
    (heap : Joint.Entry.heap c scope) (saved : Bool)
    (initialized : initializedRange c.state (recordAddress (levelBase a saved) i 8) 1 = true)
    (inside : i < 5793)
    (index : ExprPath fullLayouts fullProgram indexExpr scope (Val.nat .size i) scope) :
    ExprPath fullLayouts fullProgram (.element (levelName saved) indexExpr "attributes") scope
      (.bool (c.state.mem (recordAddress (levelBase a saved) i 8) != 0)) scope := by
  have geometry := level_source_geometry buffers saved
  have init : initializedRange scope.context.heap (recordAddress (levelBase a saved) i 8) 1 = true := by
    simpa only [initializedRange,heap.2] using initialized
  apply ExprPath.index index (nat_value .size i (by change i < 2^64; omega))
  apply level_read (level_source_buffer params saved) (fld := attributesField) (field := "attributes")
    rfl inside geometry.1 geometry.2 (by cases saved <;> decide) (by cases saved <;> decide) init
  rw [←heap.1]
  rfl

#print axioms level_indent_source
#print axioms level_attributes_source
end S6.LexSpans
