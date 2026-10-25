import Validator.Showcase.LexerCore.RootRecovery.Model

/-!
[inferred] A copied Level initializes exactly its fields and recovers its
saved indentation. Other regions and other records keep their bytes.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — restored initialized stack prefixes.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
open Hoare Hoare.Symbolic Validator.Lower
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

theorem saved_read_initialized (prefixLevels : LevelPrefix c (savedBase a) count)
    (inside : i < count) : initializedRange c.state (address a .saved i 0) 8 = true ∧
      initializedRange c.state (address a .saved i 8) 1 = true := by
  constructor <;> apply List.all_eq_true.mpr <;> intro j member
  · have hj := List.mem_range.mp member
    rw [address_eq]
    simpa only [areaBuffer,areaLayout,levelLayout,Nat.add_zero,BitVec.ofNat_add,BitVec.add_assoc,Nat.mul_comm] using
      prefixLevels i inside j (by omega)
  · have hj := List.mem_range.mp member
    have eq : j = 0 := by omega
    subst j
    rw [address_eq]
    simpa only [areaBuffer,areaLayout,levelLayout,BitVec.add_zero,Nat.mul_comm] using
      prefixLevels i inside 8 (by omega)

theorem saved_attribute_initialized (buffers : RootBuffers a c) (prefixLevels : LevelPrefix c (savedBase a) count)
    (inside : i < count) (slots : count ≤ 5793) :
    initializedRange (copyWriteIndent a c.state i) (address a .saved i 8) 1 = true := by
  apply List.all_eq_true.mpr
  intro j member
  exact (copy_indent_bytes buffers (by omega) c.state).2.1 _
    (List.all_eq_true.mp (saved_read_initialized prefixLevels inside).2 j member)

theorem copy_initialized (buffers : RootBuffers a c) (index : i < 5793) (s : State)
    (j : Nat) (hj : j < 9) :
    (copyModel a s i).initialized (a.scratch+BitVec.ofNat 64 (16*i+j)) = true := by
  have facts := area_facts buffers .levels
  have addr0 := address_nat facts index (off := 0) (by decide)
  have addr8 := address_nat facts index (off := 8) (by decide)
  simp only [areaBuffer,areaLayout,levelLayout] at addr0 addr8
  have nowrap := facts.nowrap
  change a.scratch.toNat+5793*16 ≤ 2^64 at nowrap
  have hx : (a.scratch+BitVec.ofNat 64 (16*i+j)).toNat = a.scratch.toNat+16*i+j :=
    by simpa only [Nat.add_assoc] using add_toNat a.scratch (16*i+j) (by omega)
  simp only [copyModel,copyReadAttribute,copyWriteIndent,copyReadIndent,storedState,recordAccess,
    State.markInitialized,indentField,attributeField,Ty.bytes,Width.bits,addr0,addr8,hx,
    Bool.or_eq_true,Bool.and_eq_true,decide_eq_true_eq]
  omega

theorem copy_indent (a : EntryInput) (s : State) (i : Nat) :
    ((copyModel a s i).mem.readLE (address a .levels i 0) 8 : BitVec 64) =
      s.mem.readLE (address a .saved i 0) 8 := by
  change (((s.mem.writeLE (address a .levels i 0) 8
    (s.mem.readLE (address a .saved i 0) 8)).writeLE (address a .levels i 8) 1 _).readLE
      (address a .levels i 0) 8 : BitVec 64) = _
  rw [Validator.Lower.FragmentV1.readLE_writeLE_frame]
  · exact Validator.Lower.FragmentV1.readLE_writeLE _ _ 8 _ (by decide)
  · intro j hj k hk equal
    have hk0 : k = 0 := by omega
    subst k
    simp only [address_eq,areaBuffer,areaLayout,levelLayout,Nat.add_zero,
      BitVec.add_zero,BitVec.ofNat_add,BitVec.add_assoc] at equal
    have injected := (BitVec.add_right_inj a.scratch).mp equal
    have injected := (BitVec.add_right_inj (BitVec.ofNat 64 (i*16))).mp injected
    have natEq := congrArg BitVec.toNat injected
    simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show j < 2^64 by omega)] at natEq
    omega

theorem outside_slot (buffers : RootBuffers a c) (member : r ∈ entryRegions lexerS3 a)
    (writable : r.writable = true) (different : r.role ≠ .levels) (inside : r.Contains x)
    (index : i < 5793) : ¬ slotWrites a i x := by
  have contract := buffers.1.1
  have ne : r ≠ areaRegion a .levels := by intro eq; exact different (congrArg Region.role eq)
  have compatible := contract.2.2.2.2.2.2.2.1 r member _ (area_member a .levels) ne
  have disjoint : r.Disjoint (areaRegion a .levels) := by
    rcases compatible with h | h | h
    · exact h
    · simp [Region.ImagePool,writable] at h
    · simp [Region.ImagePool,areaRegion] at h
  rcases disjoint with h | h <;>
    simp only [Region.Contains] at inside <;>
    simp only [Region.Disjoint,areaRegion] at h <;>
    simp only [slotWrites,ByteRange] <;> omega

theorem region_copy_same {t : Config} (buffers : RootBuffers a c)
    (effect : ByteEffect (slotWrites a i) c.state t.state) (index : i < 5793)
    (member : r ∈ entryRegions lexerS3 a) (writable : r.writable = true)
    (different : r.role ≠ .levels) (inside : off < r.bytes) :
    t.state.mem (r.base+BitVec.ofNat 64 off) = c.state.mem (r.base+BitVec.ofNat 64 off) ∧
    t.state.initialized (r.base+BitVec.ofNat 64 off) = c.state.initialized (r.base+BitVec.ofNat 64 off) := by
  have nowrap := (buffers.1.1.2.2.2.2.2.2.1 r member).1
  exact effect.1 _ (outside_slot buffers member writable different
    (Hoare.CoreRules.region_offset_contains r nowrap off inside) index)

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
