import SDscan.Split.InlineIdent.Replay.Forms.Check08
import STune.Split.Control.MemoryOps

/-! [inferred] Interpret checked original memory forms for ordinary replay.
-- @ref LLP 0002.003#34-producers — bounded frame words and physical scalar registers are checked before use.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem replay_source_memory_all : (List.range 69).all replaySourceMemoryChunk = true := by
  simp only [List.range_succ,List.range_zero,List.all_append,List.all_cons,List.all_nil,
    replay_source_memory_chunk_00,replay_source_memory_chunk_01,replay_source_memory_chunk_02,replay_source_memory_chunk_03,replay_source_memory_chunk_04,replay_source_memory_chunk_05,replay_source_memory_chunk_06,replay_source_memory_chunk_07,
    replay_source_memory_chunk_08,replay_source_memory_chunk_09,replay_source_memory_chunk_10,replay_source_memory_chunk_11,replay_source_memory_chunk_12,replay_source_memory_chunk_13,replay_source_memory_chunk_14,replay_source_memory_chunk_15,
    replay_source_memory_chunk_16,replay_source_memory_chunk_17,replay_source_memory_chunk_18,replay_source_memory_chunk_19,replay_source_memory_chunk_20,replay_source_memory_chunk_21,replay_source_memory_chunk_22,replay_source_memory_chunk_23,
    replay_source_memory_chunk_24,replay_source_memory_chunk_25,replay_source_memory_chunk_26,replay_source_memory_chunk_27,replay_source_memory_chunk_28,replay_source_memory_chunk_29,replay_source_memory_chunk_30,replay_source_memory_chunk_31,
    replay_source_memory_chunk_32,replay_source_memory_chunk_33,replay_source_memory_chunk_34,replay_source_memory_chunk_35,replay_source_memory_chunk_36,replay_source_memory_chunk_37,replay_source_memory_chunk_38,replay_source_memory_chunk_39,
    replay_source_memory_chunk_40,replay_source_memory_chunk_41,replay_source_memory_chunk_42,replay_source_memory_chunk_43,replay_source_memory_chunk_44,replay_source_memory_chunk_45,replay_source_memory_chunk_46,replay_source_memory_chunk_47,
    replay_source_memory_chunk_48,replay_source_memory_chunk_49,replay_source_memory_chunk_50,replay_source_memory_chunk_51,replay_source_memory_chunk_52,replay_source_memory_chunk_53,replay_source_memory_chunk_54,replay_source_memory_chunk_55,
    replay_source_memory_chunk_56,replay_source_memory_chunk_57,replay_source_memory_chunk_58,replay_source_memory_chunk_59,replay_source_memory_chunk_60,replay_source_memory_chunk_61,replay_source_memory_chunk_62,replay_source_memory_chunk_63,
    replay_source_memory_chunk_64,replay_source_memory_chunk_65,replay_source_memory_chunk_66,replay_source_memory_chunk_67,replay_source_memory_chunk_68,
    Bool.true_and,Bool.and_true]

theorem replay_source_memory_form (index : Nat) (bound : index < 4359) : replaySourceMemoryForm (sourceInstruction index) = true := by
  have chunk := List.all_eq_true.mp replay_source_memory_all (index/64) (List.mem_range.mpr (by omega))
  have row := List.all_eq_true.mp chunk (index%64) (List.mem_range.mpr (by omega))
  simpa only [show 64*(index/64)+index%64 = index by omega] using row

theorem replay_memory_registers (load : Bool) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (checked : replaySourceMemoryForm (.memory load size rt rn mode) = true) :
    size ≠ .q ∧ rt.toNat < 31 ∧ rn.toNat < 31 ∧ STune.Split.Control.plainMode mode := by
  delta replaySourceMemoryForm at checked
  dsimp only at checked
  simp only [Bool.and_eq_true] at checked
  have numbers := of_decide_eq_true checked.1.1
  refine ⟨numbers.1,numbers.2.1,numbers.2.2,?_⟩
  have modeCheck := checked.1.2
  cases mode <;> simp_all only [STune.Split.Control.plainMode,Bool.false_eq_true]

theorem replay_frame_memory_form (load : Bool) (size : Arm64.Size) (rt : Reg) (mode : Address)
    (checked : replaySourceMemoryForm (.memory load size rt (6#5) mode) = true) :
    ∃ off, size = .x ∧ mode = .offset off ∧ off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904 := by
  delta replaySourceMemoryForm at checked
  dsimp only at checked
  simp only [Bool.and_eq_true] at checked
  have home := checked.2
  change (if (6#5 : Reg) == 6 then _ else true) = true at home
  try simp only [beq_self_eq_true,ite_true] at home
  cases size <;> cases mode <;> simp only at home <;> try contradiction
  rename_i off
  have numbers := of_decide_eq_true home
  exact ⟨off,rfl,rfl,numbers⟩

#print axioms replay_memory_registers
#print axioms replay_frame_memory_form
end SDscan.Split.InlineIdent
