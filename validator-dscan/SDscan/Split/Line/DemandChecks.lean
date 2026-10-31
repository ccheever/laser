import SDscan.Split.Line.DemandChecks.G09

-- @ref LLP 0002.003#34-producers — extract all per-visit demand constraints from bounded checks.
namespace SDscan.Split.Line
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem demand_chunks : (List.range 70).all demandChunk = true := by
  simp only [List.range_succ,List.range_zero,List.all_append,List.all_cons,List.all_nil,
demand_chunk_0,demand_chunk_1,demand_chunk_2,demand_chunk_3,demand_chunk_4,demand_chunk_5,demand_chunk_6,demand_chunk_7,demand_chunk_8,demand_chunk_9,demand_chunk_10,demand_chunk_11,demand_chunk_12,demand_chunk_13,demand_chunk_14,demand_chunk_15,demand_chunk_16,demand_chunk_17,demand_chunk_18,demand_chunk_19,demand_chunk_20,demand_chunk_21,demand_chunk_22,demand_chunk_23,demand_chunk_24,demand_chunk_25,demand_chunk_26,demand_chunk_27,demand_chunk_28,demand_chunk_29,demand_chunk_30,demand_chunk_31,demand_chunk_32,demand_chunk_33,demand_chunk_34,demand_chunk_35,demand_chunk_36,demand_chunk_37,demand_chunk_38,demand_chunk_39,demand_chunk_40,demand_chunk_41,demand_chunk_42,demand_chunk_43,demand_chunk_44,demand_chunk_45,demand_chunk_46,demand_chunk_47,demand_chunk_48,demand_chunk_49,demand_chunk_50,demand_chunk_51,demand_chunk_52,demand_chunk_53,demand_chunk_54,demand_chunk_55,demand_chunk_56,demand_chunk_57,demand_chunk_58,demand_chunk_59,demand_chunk_60,demand_chunk_61,demand_chunk_62,demand_chunk_63,demand_chunk_64,demand_chunk_65,demand_chunk_66,demand_chunk_67,demand_chunk_68,demand_chunk_69,Bool.true_and,Bool.and_true]

attribute [local irreducible] demandData

theorem demand_checked (index : Nat) (bound : index < 4423) : demandCheck index = true := by
  have chunk := List.all_eq_true.mp demand_chunks (index/64) (List.mem_range.mpr (by omega))
  have cell := List.all_eq_true.mp chunk (index%64) (List.mem_range.mpr (by omega))
  have position : 64*(index/64)+index%64 = index := by omega
  simpa only [position] using cell

theorem join_dead : ∀ key ∈ [0,1,8,32,64,65], key ∉ live 84 := by
  have checked : [0,1,8,32,64,65].all (fun key => decide (key ∉ live 84)) = true := by decide +kernel
  intro key member
  exact of_decide_eq_true (List.all_eq_true.mp checked key member)

theorem exit_live : live 4423 = exitLive := by decide +kernel

#print axioms demand_checked
#print axioms join_dead
end SDscan.Split.Line
