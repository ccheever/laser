import SDscan.Split.Line.Prior.ReturnChecks.G09

-- @ref LLP 0002.003#34-producers — expose the checked return-mask constraints.
namespace SDscan.Split.Line.Prior.Returns
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem chunks_checked : (List.range 70).all chunk = true := by
  simp only [List.range_succ,List.range_zero,List.all_append,List.all_cons,List.all_nil,
return_chunk_0,return_chunk_1,return_chunk_2,return_chunk_3,return_chunk_4,return_chunk_5,return_chunk_6,return_chunk_7,return_chunk_8,return_chunk_9,return_chunk_10,return_chunk_11,return_chunk_12,return_chunk_13,return_chunk_14,return_chunk_15,return_chunk_16,return_chunk_17,return_chunk_18,return_chunk_19,return_chunk_20,return_chunk_21,return_chunk_22,return_chunk_23,return_chunk_24,return_chunk_25,return_chunk_26,return_chunk_27,return_chunk_28,return_chunk_29,return_chunk_30,return_chunk_31,return_chunk_32,return_chunk_33,return_chunk_34,return_chunk_35,return_chunk_36,return_chunk_37,return_chunk_38,return_chunk_39,return_chunk_40,return_chunk_41,return_chunk_42,return_chunk_43,return_chunk_44,return_chunk_45,return_chunk_46,return_chunk_47,return_chunk_48,return_chunk_49,return_chunk_50,return_chunk_51,return_chunk_52,return_chunk_53,return_chunk_54,return_chunk_55,return_chunk_56,return_chunk_57,return_chunk_58,return_chunk_59,return_chunk_60,return_chunk_61,return_chunk_62,return_chunk_63,return_chunk_64,return_chunk_65,return_chunk_66,return_chunk_67,return_chunk_68,return_chunk_69,Bool.and_true]
attribute [local irreducible] demandData

theorem at_checked (i : Nat) (bound : i < 4423) : check i = true := by
  have part := List.all_eq_true.mp chunks_checked (i/64) (List.mem_range.mpr (by omega))
  have cell := List.all_eq_true.mp part (i%64) (List.mem_range.mpr (by omega))
  have numeric : 64*(i/64)+i%64 = i := by omega
  simpa only [numeric] using cell

theorem carried (i j : Nat) (bound : i < 4423) (instruction : Instr) (actual : codeAt i = some instruction)
    (edge : j ∈ outgoing i instruction) (active : row i ≠ 0) : post data.homes (row i) i instruction &&& row j = post data.homes (row i) i instruction := by
  have cert := at_checked i bound
  simp only [check,actual,active,↓reduceIte,Bool.and_eq_true] at cert
  exact (of_decide_eq_true (List.all_eq_true.mp cert.1 j edge)).2

theorem stored (i : Nat) (bound : i < 4423) (off : Addr)
    (actual : codeAt i = some (.memory false .x 30 6 (.offset off))) (active : row i ≠ 0) : row i &&& home off.toNat = row i := by
  have cert := at_checked i bound
  simp only [check,actual,active,↓reduceIte,Bool.and_eq_true,decide_eq_true_eq] at cert
  simpa +decide using cert.2
#print axioms carried
#print axioms stored
end SDscan.Split.Line.Prior.Returns
