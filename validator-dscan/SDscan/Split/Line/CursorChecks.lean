import SDscan.Split.Line.CursorChecks.G09

-- @ref LLP 0002.003#34-producers — extract the all-source incoming-edge certificate.
namespace SDscan.Split.Line
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem cursor_incoming_chunks : (List.range 70).all cursorIncomingChunk = true := by
  simp only [List.range_succ,List.range_zero,List.all_append,List.all_cons,List.all_nil,
cursor_incoming_chunk_0,cursor_incoming_chunk_1,cursor_incoming_chunk_2,cursor_incoming_chunk_3,cursor_incoming_chunk_4,cursor_incoming_chunk_5,cursor_incoming_chunk_6,cursor_incoming_chunk_7,cursor_incoming_chunk_8,cursor_incoming_chunk_9,cursor_incoming_chunk_10,cursor_incoming_chunk_11,cursor_incoming_chunk_12,cursor_incoming_chunk_13,cursor_incoming_chunk_14,cursor_incoming_chunk_15,cursor_incoming_chunk_16,cursor_incoming_chunk_17,cursor_incoming_chunk_18,cursor_incoming_chunk_19,cursor_incoming_chunk_20,cursor_incoming_chunk_21,cursor_incoming_chunk_22,cursor_incoming_chunk_23,cursor_incoming_chunk_24,cursor_incoming_chunk_25,cursor_incoming_chunk_26,cursor_incoming_chunk_27,cursor_incoming_chunk_28,cursor_incoming_chunk_29,cursor_incoming_chunk_30,cursor_incoming_chunk_31,cursor_incoming_chunk_32,cursor_incoming_chunk_33,cursor_incoming_chunk_34,cursor_incoming_chunk_35,cursor_incoming_chunk_36,cursor_incoming_chunk_37,cursor_incoming_chunk_38,cursor_incoming_chunk_39,cursor_incoming_chunk_40,cursor_incoming_chunk_41,cursor_incoming_chunk_42,cursor_incoming_chunk_43,cursor_incoming_chunk_44,cursor_incoming_chunk_45,cursor_incoming_chunk_46,cursor_incoming_chunk_47,cursor_incoming_chunk_48,cursor_incoming_chunk_49,cursor_incoming_chunk_50,cursor_incoming_chunk_51,cursor_incoming_chunk_52,cursor_incoming_chunk_53,cursor_incoming_chunk_54,cursor_incoming_chunk_55,cursor_incoming_chunk_56,cursor_incoming_chunk_57,cursor_incoming_chunk_58,cursor_incoming_chunk_59,cursor_incoming_chunk_60,cursor_incoming_chunk_61,cursor_incoming_chunk_62,cursor_incoming_chunk_63,cursor_incoming_chunk_64,cursor_incoming_chunk_65,cursor_incoming_chunk_66,cursor_incoming_chunk_67,cursor_incoming_chunk_68,cursor_incoming_chunk_69,Bool.and_true]

attribute [local irreducible] demandData

theorem cursor_incoming (index next : Nat) (bound : index < 4423) (instruction : Instr)
    (actual : codeAt index = some instruction) (edge : next ∈ successors demandData.calls index instruction)
    (inside : 69 ≤ next ∧ next ≤ 83) : 68 ≤ index ∧ index ≤ 83 := by
  have chunk := List.all_eq_true.mp cursor_incoming_chunks (index/64) (List.mem_range.mpr (by omega))
  have cell := List.all_eq_true.mp chunk (index%64) (List.mem_range.mpr (by omega))
  have position : 64*(index/64)+index%64 = index := by omega
  simp only [position,cursorIncoming,actual] at cell
  have valid := List.all_eq_true.mp cell next edge
  have zone : cursorZone next = true := decide_eq_true inside
  rw [zone] at valid
  exact of_decide_eq_true (by simpa only [Bool.not_true,Bool.false_or] using valid)

#print axioms cursor_incoming
end SDscan.Split.Line
