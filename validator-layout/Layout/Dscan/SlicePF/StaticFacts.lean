import Layout.Dscan.SlicePF.Checks09

/-! [inferred] Apply finite checks to any actual old prefix, including native interiors.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — fetch from safety-preserved placement before using static facts.
-/
namespace Layout.Dscan.SlicePF
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem chunks_checked : (List.range 70).all chunk = true := by
  simp only [List.range_succ,List.range_zero,List.all_append,List.all_cons,List.all_nil,
    chunk_0,chunk_1,chunk_2,chunk_3,chunk_4,chunk_5,chunk_6,chunk_7,chunk_8,chunk_9,chunk_10,chunk_11,chunk_12,chunk_13,chunk_14,chunk_15,chunk_16,chunk_17,chunk_18,chunk_19,chunk_20,chunk_21,chunk_22,chunk_23,chunk_24,chunk_25,chunk_26,chunk_27,chunk_28,chunk_29,chunk_30,chunk_31,chunk_32,chunk_33,chunk_34,chunk_35,chunk_36,chunk_37,chunk_38,chunk_39,chunk_40,chunk_41,chunk_42,chunk_43,chunk_44,chunk_45,chunk_46,chunk_47,chunk_48,chunk_49,chunk_50,chunk_51,chunk_52,chunk_53,chunk_54,chunk_55,chunk_56,chunk_57,chunk_58,chunk_59,chunk_60,chunk_61,chunk_62,chunk_63,chunk_64,chunk_65,chunk_66,chunk_67,chunk_68,chunk_69,Bool.and_true]

attribute [local irreducible] SDscan.WordTransport.wordAt

theorem cell_checked (index : Nat) (bound : index < 4423) : cell index = true := by
  have row : chunk (index/64) = true :=
    List.all_eq_true.mp chunks_checked (index/64) (List.mem_range.mpr (by omega))
  change (List.range (min 64 (4423-64*(index/64)))).all
    (fun j => cell (64*(index/64)+j)) = true at row
  have inside : index%64 < min 64 (4423-64*(index/64)) := by omega
  have item : cell (64*(index/64)+index%64) = true :=
    List.all_eq_true.mp row (index%64) (List.mem_range.mpr inside)
  have position : 64*(index/64)+index%64 = index := by omega
  rw [position] at item
  exact item

theorem instruction_checked (index : Nat) (bound : index < 4423) (i : Instr)
    (decoded : decode (SDscan.WordTransport.wordAt 4 index) = some i) :
    instructionCheck i = true := by
  have item : cell index = true := cell_checked index bound
  unfold cell at item
  rw [decoded] at item
  exact item

#print axioms instruction_checked
end Layout.Dscan.SlicePF
