import Validator.Showcase.LaneLemmas

/-!
[inferred] Generic lane laws for table intersection, byte shifts, and EXT.
The new constructors only add cases to Instr and its evaluator; all old cases
retain their definitions. Constants lower to an image literal load, not an
uncontracted data-memory read. Word refinement must validate that literal.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — conservative extension.
-/
namespace Validator.Showcase

def tableByte (table : V128) (index : Byte) : Byte :=
  if index.toNat < 16 then lane table index.toNat else 0

def nibbleByte (low high : V128) (b : Byte) : Byte :=
  tableByte low (b &&& 15) &&& tableByte high (b >>> 4)

def nibbleClass (low high v : V128) : V128 :=
  tbl low (v &&& splat 15) &&& tbl high (vshr v 4)

def masked (v : V128) (bits : Byte) : V128 :=
  ~~~veq (v &&& splat bits) (splat 0)

@[simp] theorem lane_map (f : Byte → Byte) (v : V128) (i : Nat) (hi : i < 16) :
    lane (mapBytes f v) i = f (lane v i) := lane_pack _ _ hi

@[simp] theorem lane_tbl (table indices : V128) (i : Nat) (hi : i < 16) :
    lane (tbl table indices) i = tableByte table (lane indices i) := lane_map _ _ i hi

@[simp] theorem lane_vshr (v : V128) (k i : Nat) (hi : i < 16) :
    lane (vshr v k) i = lane v i >>> k := lane_map _ _ i hi

@[simp] theorem lane_nibbleClass (low high v : V128) (i : Nat) (hi : i < 16) :
    lane (nibbleClass low high v) i = nibbleByte low high (lane v i) := by
  simp [nibbleClass, nibbleByte, tableByte, tbl, vshr, hi]

@[simp] theorem lane_masked (v : V128) (bits : Byte) (i : Nat) (hi : i < 16) :
    lane (masked v bits) i = truthByte (!(lane v i &&& bits == 0)) := by
  simp [masked, veq, hi]

/-- [inferred] Adjacent loads supply the next-byte vector without an
unaligned overlapping load; the last lane comes from the second load. -/
theorem lane_ext_next (m : Mem) (a : Addr) (i : Nat) (hi : i < 16) :
    lane (vext (m.readLE a 16) (m.readLE (a+16) 16) 1) i =
      m (a + BitVec.ofNat 64 (i+1)) := by
  simp only [vext, lane_pack _ _ hi]
  split
  · rename_i h
    exact lane_load m a (i+1) h
  · have he : i = 15 := by omega
    subst i
    simp [lane_load]

end Validator.Showcase
