import SShape.Split.Control.Checks.G09

-- @ref LLP 0002.003#34-producers — expose the complete checked live-demand relation.
namespace SShape.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem statics : (List.range 70).all staticChunk = true := by
  simp only [List.range_succ,List.range_zero,List.all_append,List.all_cons,List.all_nil,
static_0,static_1,static_2,static_3,static_4,static_5,static_6,static_7,static_8,static_9,static_10,static_11,static_12,static_13,static_14,static_15,static_16,static_17,static_18,static_19,static_20,static_21,static_22,static_23,static_24,static_25,static_26,static_27,static_28,static_29,static_30,static_31,static_32,static_33,static_34,static_35,static_36,static_37,static_38,static_39,static_40,static_41,static_42,static_43,static_44,static_45,static_46,static_47,static_48,static_49,static_50,static_51,static_52,static_53,static_54,static_55,static_56,static_57,static_58,static_59,static_60,static_61,static_62,static_63,static_64,static_65,static_66,static_67,static_68,static_69,Bool.true_and,Bool.and_true]

attribute [local irreducible] liveData Certificate.proposal STune.bundle

 theorem static_checked (index : Nat) (bound : index < 4419) : staticCheck index = true := by
  have group := List.all_eq_true.mp statics (index/64) (List.mem_range.mpr (by omega))
  have offset := List.all_eq_true.mp group (index%64) (List.mem_range.mpr (by omega))
  have restore : 64*(index/64)+index%64 = index := by omega
  simpa only [restore] using offset

end SShape.Split.Control
