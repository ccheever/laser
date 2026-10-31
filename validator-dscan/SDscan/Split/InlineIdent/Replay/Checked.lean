import SDscan.Split.InlineIdent.Replay.Checks08

-- [observed] Checked finite call-context and live-demand table.
-- @ref LLP 0002.003#34-producers — expose only kernel-validated lookup facts.
namespace SDscan.Split.InlineIdent
open Validator
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem replay_all : (List.range 73).all replayCheckChunk = true := by
  simp only [List.range_succ,List.range_zero,List.all_append,List.all_cons,List.all_nil,
    replay_checked_00,replay_checked_01,replay_checked_02,replay_checked_03,replay_checked_04,replay_checked_05,replay_checked_06,replay_checked_07,replay_checked_08,
    replay_checked_09,replay_checked_10,replay_checked_11,replay_checked_12,replay_checked_13,replay_checked_14,replay_checked_15,replay_checked_16,replay_checked_17,
    replay_checked_18,replay_checked_19,replay_checked_20,replay_checked_21,replay_checked_22,replay_checked_23,replay_checked_24,replay_checked_25,replay_checked_26,
    replay_checked_27,replay_checked_28,replay_checked_29,replay_checked_30,replay_checked_31,replay_checked_32,replay_checked_33,replay_checked_34,replay_checked_35,
    replay_checked_36,replay_checked_37,replay_checked_38,replay_checked_39,replay_checked_40,replay_checked_41,replay_checked_42,replay_checked_43,replay_checked_44,
    replay_checked_45,replay_checked_46,replay_checked_47,replay_checked_48,replay_checked_49,replay_checked_50,replay_checked_51,replay_checked_52,replay_checked_53,
    replay_checked_54,replay_checked_55,replay_checked_56,replay_checked_57,replay_checked_58,replay_checked_59,replay_checked_60,replay_checked_61,replay_checked_62,
    replay_checked_63,replay_checked_64,replay_checked_65,replay_checked_66,replay_checked_67,replay_checked_68,replay_checked_69,replay_checked_70,replay_checked_71,
    replay_checked_72,
    Bool.true_and,Bool.and_true]

theorem replay_checked (number : Nat) (bound : number < 4669) : replayCheck number = true := by
  have chunk := List.all_eq_true.mp replay_all (number/64) (List.mem_range.mpr (by omega))
  have row := List.all_eq_true.mp chunk (number%64) (List.mem_range.mpr (by omega))
  simpa only [show 64*(number/64)+number%64 = number by omega] using row

theorem replay_homes_not_taken : replayData.homes.all (fun offset => !SPromote.Context.proposal.taken.contains offset) = true := by
  decide +kernel

#print axioms replay_checked
end SDscan.Split.InlineIdent
