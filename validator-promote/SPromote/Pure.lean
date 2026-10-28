import Validator.Lower.FragmentV1.Locations

/-!
[inferred] Unchanged scalar instructions consume related live operands, even
when other physical registers hold promoted cells. These value laws do not
assume equality of the whole register file.
-- @ref LLP 0002.003#118-s4-the-route — reuse actual scalar semantics with live operand equality.
-/
namespace SPromote.Pure
open Validator Showcase.FragmentV1 Lower.FragmentV1

theorem logical_value (source target : Arm64.State) (destination : Fin 31)
    (left right : Arm64.Reg) (operation : Arm64.Logic) (invert : Bool)
    (lhs : source.readX left = target.readX left)
    (rhs : source.readX right = target.readX right) :
    (Arm64.exec (.logical .x64 operation invert (Recipe.reg destination) left (.shifted right .lsl 0)) source).x destination =
    (Arm64.exec (.logical .x64 operation invert (Recipe.reg destination) left (.shifted right .lsl 0)) target).x destination := by
  cases operation <;> cases invert <;>
    simp [Arm64.execLogical, Arm64.operand, Arm64.State.read, Arm64.State.write,
      Arm64.Width.bits, Arm64.shift, lhs, rhs]

theorem add_sub_value (source target : Arm64.State) (destination : Fin 31)
    (left right : Arm64.Reg) (subtract flags : Bool)
    (lhs : source.readX left = target.readX left)
    (rhs : source.readX right = target.readX right) :
    (Arm64.exec (.addSub .x64 subtract flags (Recipe.reg destination) left (.shifted right .lsl 0)) source).x destination =
    (Arm64.exec (.addSub .x64 subtract flags (Recipe.reg destination) left (.shifted right .lsl 0)) target).x destination := by
  cases flags <;>
    simp [Arm64.execAdd, Arm64.operand, Arm64.State.read, Arm64.State.write,
      Arm64.Width.bits, Arm64.shift, lhs, rhs]

theorem compare_flags (source target : Arm64.State) (left right : Arm64.Reg)
    (lhs : source.readX left = target.readX left)
    (rhs : source.readX right = target.readX right) :
    (Arm64.exec (.addSub .x64 true true 31 left (.shifted right .lsl 0)) source).flags =
    (Arm64.exec (.addSub .x64 true true 31 left (.shifted right .lsl 0)) target).flags := by
  simp [Arm64.execAdd, Arm64.operand, Arm64.State.read, Arm64.Width.bits, Arm64.shift, lhs, rhs]

theorem bitfield_value (source target : Arm64.State) (destination : Fin 31)
    (input : Arm64.Reg) (signed : Bool) (rotate top : Nat)
    (read : source.readX input = target.readX input) :
    (Arm64.exec (.bitfield .x64 signed (Recipe.reg destination) input rotate top) source).x destination =
    (Arm64.exec (.bitfield .x64 signed (Recipe.reg destination) input rotate top) target).x destination := by
  simp [Arm64.execBitfield, Arm64.State.read, Arm64.State.write, Arm64.Width.bits, read]

theorem wide_value (source target : Arm64.State) (destination : Fin 31)
    (operation : Arm64.MoveWide) (immediate : BitVec 16) (amount : Nat)
    (read : operation = .movk → source.readX (Recipe.reg destination) = target.readX (Recipe.reg destination)) :
    (Arm64.exec (.moveWide .x64 operation (Recipe.reg destination) immediate amount) source).x destination =
    (Arm64.exec (.moveWide .x64 operation (Recipe.reg destination) immediate amount) target).x destination := by
  cases operation with
  | movn => simp [Arm64.execMoveWide, Arm64.State.write, Arm64.Width.bits]
  | movz => simp [Arm64.execMoveWide, Arm64.State.write, Arm64.Width.bits]
  | movk =>
    have same := read rfl
    simp only [Recipe.read_reg] at same
    simp [Arm64.execMoveWide, Arm64.State.read, Arm64.State.write, Arm64.Width.bits, same]

theorem scalar_load_value (source target : Arm64.State) (size : Arm64.Size)
    (destination base : Fin 31) (offset : Addr) (scalar : size ≠ .q)
    (sameBase : source.x base = target.x base)
    (read : source.mem.readLE (source.x base+offset) size.bytes =
      target.mem.readLE (source.x base+offset) size.bytes) :
    (Arm64.exec (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) source).x destination =
    (Arm64.exec (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) target).x destination := by
  rw [Recipe.load_offset source size destination base offset scalar,
    Recipe.load_offset target size destination base offset scalar]
  simp only [Recipe.write_reg_same]
  rw [← sameBase, read]

#print axioms logical_value
#print axioms add_sub_value
#print axioms scalar_load_value
end SPromote.Pure
