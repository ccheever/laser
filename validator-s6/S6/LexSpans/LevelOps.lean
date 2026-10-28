import S6.LexSpans.LevelMemory
import S6.ScanLine.Read

/-!
[inferred] Typed field reads and writes on the real Level/saved descriptors.
The read side requires every field byte initialized; padding is never touched.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — shared memory operations for root range bodies.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

variable {s : Scope}

theorem level_read
    (read : s.context.buffer name = .ok (levelView name role base))
    (lookup : levelLayout.fields.find? (·.name == field) = some fld)
    (inside : index < 5793) (nowrap : base.toNat+5793*16 ≤ 2^64)
    (alignment : base.toNat % 8 = 0) (source : role ≠ .source) (constant : role ≠ .constant)
    (initialized : initializedRange s.context.heap (recordAddress base index fld.offset) fld.ty.bytes = true)
    (value : fieldValue fld.ty (fld.ty.read s.context.heap.mem (recordAddress base index fld.offset)) = .ok result) :
    readField fullLayouts s.context name index field = .ok result := by
  simp only [readField,full_level_address read lookup inside nowrap alignment source constant (fun _ => initialized),
    Bind.bind,Except.bind]
  exact value

theorem level_store_scalar
    (read : s.context.buffer name = .ok (levelView name role base))
    (lookup : levelLayout.fields.find? (·.name == field) = some fld)
    (inside : index < 5793) (nowrap : base.toNat+5793*16 ≤ 2^64)
    (alignment : base.toNat % 8 = 0) (source : role ≠ .source) (constant : role ≠ .constant)
    (integer : ExprPath fullLayouts fullProgram indexExpr s (Val.nat .size index) s)
    (rhs : ExprPath fullLayouts fullProgram rhsExpr s (.scalar kind value) s)
    (typed : fld.ty.accepts value = true) :
    ScanLine.Prefix fullLayouts fullProgram [.set (.element name indexExpr field) rhsExpr] s .normal
      (storeField s (recordAddress base index fld.offset) fld value) := by
  intro suffix flow final rest
  apply BodyPath.setElement integer (nat_value .size index (by change index < 2^64; omega))
    (full_level_address read lookup inside nowrap alignment source constant (write := true) (by intro bad; cases bad)) rhs
    (storeField_scalar typed)
  exact rest

theorem level_store_bool
    (read : s.context.buffer name = .ok (levelView name role base))
    (lookup : levelLayout.fields.find? (·.name == field) = some fld)
    (inside : index < 5793) (nowrap : base.toNat+5793*16 ≤ 2^64)
    (alignment : base.toNat % 8 = 0) (source : role ≠ .source) (constant : role ≠ .constant)
    (integer : ExprPath fullLayouts fullProgram indexExpr s (Val.nat .size index) s)
    (rhs : ExprPath fullLayouts fullProgram rhsExpr s (.bool value) s)
    (typed : fld.ty.accepts (.bool value) = true) :
    ScanLine.Prefix fullLayouts fullProgram [.set (.element name indexExpr field) rhsExpr] s .normal
      (storeField s (recordAddress base index fld.offset) fld (.bool value)) := by
  intro suffix flow final rest
  apply BodyPath.setElement integer (nat_value .size index (by change index < 2^64; omega))
    (full_level_address read lookup inside nowrap alignment source constant (write := true) (by intro bad; cases bad)) rhs
    (storeField_bool typed)
  exact rest

#print axioms level_read
#print axioms level_store_scalar
#print axioms level_store_bool
end S6.LexSpans
