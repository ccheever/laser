import Layout.Dscan.Slices
import SDscan.Split.Line.WordGet

/-! [observed] The exact old code has one address instruction and no literal
loads. Chunk getters keep its kernel census below the whole-array memory cost.
-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — bind the address cases to the proved image's actual words.
-/
namespace Layout.Dscan.SliceR
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def addressWordCheck (index : Nat) : Bool :=
  match decode (SDscan.WordTransport.wordAt 4 index) with
  | none => true
  | some i => if stepClass i = .address then
      decide (index = 2337 ∧ i = .adr false 1 14760) else true

def addressChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (4423-64*chunk))).all fun offset =>
    addressWordCheck (64*chunk+offset)

theorem address_chunk_0 : addressChunk 0 = true := by decide +kernel

theorem address_chunk_1 : addressChunk 1 = true := by decide +kernel

theorem address_chunk_2 : addressChunk 2 = true := by decide +kernel

theorem address_chunk_3 : addressChunk 3 = true := by decide +kernel

theorem address_chunk_4 : addressChunk 4 = true := by decide +kernel

theorem address_chunk_5 : addressChunk 5 = true := by decide +kernel

theorem address_chunk_6 : addressChunk 6 = true := by decide +kernel

theorem address_chunk_7 : addressChunk 7 = true := by decide +kernel

theorem address_chunk_8 : addressChunk 8 = true := by decide +kernel

theorem address_chunk_9 : addressChunk 9 = true := by decide +kernel

theorem address_chunk_10 : addressChunk 10 = true := by decide +kernel

theorem address_chunk_11 : addressChunk 11 = true := by decide +kernel

theorem address_chunk_12 : addressChunk 12 = true := by decide +kernel

theorem address_chunk_13 : addressChunk 13 = true := by decide +kernel

theorem address_chunk_14 : addressChunk 14 = true := by decide +kernel

theorem address_chunk_15 : addressChunk 15 = true := by decide +kernel

theorem address_chunk_16 : addressChunk 16 = true := by decide +kernel

theorem address_chunk_17 : addressChunk 17 = true := by decide +kernel

theorem address_chunk_18 : addressChunk 18 = true := by decide +kernel

theorem address_chunk_19 : addressChunk 19 = true := by decide +kernel

theorem address_chunk_20 : addressChunk 20 = true := by decide +kernel

theorem address_chunk_21 : addressChunk 21 = true := by decide +kernel

theorem address_chunk_22 : addressChunk 22 = true := by decide +kernel

theorem address_chunk_23 : addressChunk 23 = true := by decide +kernel

theorem address_chunk_24 : addressChunk 24 = true := by decide +kernel

theorem address_chunk_25 : addressChunk 25 = true := by decide +kernel

theorem address_chunk_26 : addressChunk 26 = true := by decide +kernel

theorem address_chunk_27 : addressChunk 27 = true := by decide +kernel

theorem address_chunk_28 : addressChunk 28 = true := by decide +kernel

theorem address_chunk_29 : addressChunk 29 = true := by decide +kernel

theorem address_chunk_30 : addressChunk 30 = true := by decide +kernel

theorem address_chunk_31 : addressChunk 31 = true := by decide +kernel

theorem address_chunk_32 : addressChunk 32 = true := by decide +kernel

theorem address_chunk_33 : addressChunk 33 = true := by decide +kernel

theorem address_chunk_34 : addressChunk 34 = true := by decide +kernel

theorem address_chunk_35 : addressChunk 35 = true := by decide +kernel

theorem address_chunk_36 : addressChunk 36 = true := by decide +kernel

theorem address_chunk_37 : addressChunk 37 = true := by decide +kernel

theorem address_chunk_38 : addressChunk 38 = true := by decide +kernel

theorem address_chunk_39 : addressChunk 39 = true := by decide +kernel

theorem address_chunk_40 : addressChunk 40 = true := by decide +kernel

theorem address_chunk_41 : addressChunk 41 = true := by decide +kernel

theorem address_chunk_42 : addressChunk 42 = true := by decide +kernel

theorem address_chunk_43 : addressChunk 43 = true := by decide +kernel

theorem address_chunk_44 : addressChunk 44 = true := by decide +kernel

theorem address_chunk_45 : addressChunk 45 = true := by decide +kernel

theorem address_chunk_46 : addressChunk 46 = true := by decide +kernel

theorem address_chunk_47 : addressChunk 47 = true := by decide +kernel

theorem address_chunk_48 : addressChunk 48 = true := by decide +kernel

theorem address_chunk_49 : addressChunk 49 = true := by decide +kernel

theorem address_chunk_50 : addressChunk 50 = true := by decide +kernel

theorem address_chunk_51 : addressChunk 51 = true := by decide +kernel

theorem address_chunk_52 : addressChunk 52 = true := by decide +kernel

theorem address_chunk_53 : addressChunk 53 = true := by decide +kernel

theorem address_chunk_54 : addressChunk 54 = true := by decide +kernel

theorem address_chunk_55 : addressChunk 55 = true := by decide +kernel

theorem address_chunk_56 : addressChunk 56 = true := by decide +kernel

theorem address_chunk_57 : addressChunk 57 = true := by decide +kernel

theorem address_chunk_58 : addressChunk 58 = true := by decide +kernel

theorem address_chunk_59 : addressChunk 59 = true := by decide +kernel

theorem address_chunk_60 : addressChunk 60 = true := by decide +kernel

theorem address_chunk_61 : addressChunk 61 = true := by decide +kernel

theorem address_chunk_62 : addressChunk 62 = true := by decide +kernel

theorem address_chunk_63 : addressChunk 63 = true := by decide +kernel

theorem address_chunk_64 : addressChunk 64 = true := by decide +kernel

theorem address_chunk_65 : addressChunk 65 = true := by decide +kernel

theorem address_chunk_66 : addressChunk 66 = true := by decide +kernel

theorem address_chunk_67 : addressChunk 67 = true := by decide +kernel

theorem address_chunk_68 : addressChunk 68 = true := by decide +kernel

theorem address_chunk_69 : addressChunk 69 = true := by decide +kernel

theorem address_chunks : (List.range 70).all addressChunk = true := by
  simp only [List.range_succ,List.range_zero,List.all_append,List.all_cons,List.all_nil,
    address_chunk_0,address_chunk_1,address_chunk_2,address_chunk_3,address_chunk_4,
    address_chunk_5,address_chunk_6,address_chunk_7,address_chunk_8,address_chunk_9,
    address_chunk_10,address_chunk_11,address_chunk_12,address_chunk_13,address_chunk_14,
    address_chunk_15,address_chunk_16,address_chunk_17,address_chunk_18,address_chunk_19,
    address_chunk_20,address_chunk_21,address_chunk_22,address_chunk_23,address_chunk_24,
    address_chunk_25,address_chunk_26,address_chunk_27,address_chunk_28,address_chunk_29,
    address_chunk_30,address_chunk_31,address_chunk_32,address_chunk_33,address_chunk_34,
    address_chunk_35,address_chunk_36,address_chunk_37,address_chunk_38,address_chunk_39,
    address_chunk_40,address_chunk_41,address_chunk_42,address_chunk_43,address_chunk_44,
    address_chunk_45,address_chunk_46,address_chunk_47,address_chunk_48,address_chunk_49,
    address_chunk_50,address_chunk_51,address_chunk_52,address_chunk_53,address_chunk_54,
    address_chunk_55,address_chunk_56,address_chunk_57,address_chunk_58,address_chunk_59,
    address_chunk_60,address_chunk_61,address_chunk_62,address_chunk_63,address_chunk_64,
    address_chunk_65,address_chunk_66,address_chunk_67,address_chunk_68,address_chunk_69,
    Bool.and_true]

#print axioms address_chunks
end Layout.Dscan.SliceR
