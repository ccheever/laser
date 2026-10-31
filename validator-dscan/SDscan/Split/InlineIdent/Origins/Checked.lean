import SDscan.Split.InlineIdent.Origins.Kernel00
import SDscan.Split.InlineIdent.Origins.Kernel01
import SDscan.Split.InlineIdent.Origins.Kernel02
import SDscan.Split.InlineIdent.Origins.Kernel03
import SDscan.Split.InlineIdent.Origins.Kernel04
import SDscan.Split.InlineIdent.Origins.Kernel05
import SDscan.Split.InlineIdent.Origins.Kernel06
import SDscan.Split.InlineIdent.Origins.Kernel07
import SDscan.Split.InlineIdent.Origins.Kernel08
import SDscan.Split.InlineIdent.Origins.Kernel09
import SDscan.Split.InlineIdent.Origins.Kernel10
import SDscan.Split.InlineIdent.Origins.Kernel11
import SDscan.Split.InlineIdent.Origins.Kernel12
import SDscan.Split.InlineIdent.Origins.Kernel13
import SDscan.Split.InlineIdent.Origins.Kernel14
import SDscan.Split.InlineIdent.Origins.Kernel15
import SDscan.Split.InlineIdent.Origins.Kernel16
import SDscan.Split.InlineIdent.Origins.Kernel17
import SDscan.Split.InlineIdent.Origins.Kernel18
import SDscan.Split.InlineIdent.Origins.Kernel19
import SDscan.Split.InlineIdent.Origins.Kernel20
import SDscan.Split.InlineIdent.Origins.Kernel21
import SDscan.Split.InlineIdent.Origins.Kernel22
import SDscan.Split.InlineIdent.Origins.Kernel23
import SDscan.Split.InlineIdent.Origins.Kernel24
import SDscan.Split.InlineIdent.Origins.Kernel25
import SDscan.Split.InlineIdent.Origins.Kernel26
import SDscan.Split.InlineIdent.Origins.Kernel27
import SDscan.Split.InlineIdent.Origins.Kernel28
import SDscan.Split.InlineIdent.Origins.Kernel29
import SDscan.Split.InlineIdent.Origins.Kernel30
import SDscan.Split.InlineIdent.Origins.Kernel31
import SDscan.Split.InlineIdent.Origins.Kernel32
import SDscan.Split.InlineIdent.Origins.Kernel33
import SDscan.Split.InlineIdent.Origins.Kernel34
import SDscan.Split.InlineIdent.Origins.Kernel35
import SDscan.Split.InlineIdent.Origins.Kernel36
import SDscan.Split.InlineIdent.Origins.Kernel37
import SDscan.Split.InlineIdent.Origins.Kernel38
import SDscan.Split.InlineIdent.Origins.Kernel39
import SDscan.Split.InlineIdent.Origins.Kernel40
import SDscan.Split.InlineIdent.Origins.Kernel41
import SDscan.Split.InlineIdent.Origins.Kernel42
import SDscan.Split.InlineIdent.Origins.Kernel43
import SDscan.Split.InlineIdent.Origins.Kernel44
import SDscan.Split.InlineIdent.Origins.Kernel45
import SDscan.Split.InlineIdent.Origins.Kernel46
import SDscan.Split.InlineIdent.Origins.Kernel47
import SDscan.Split.InlineIdent.Origins.Kernel48
import SDscan.Split.InlineIdent.Origins.Kernel49
import SDscan.Split.InlineIdent.Origins.Kernel50
import SDscan.Split.InlineIdent.Origins.Kernel51
import SDscan.Split.InlineIdent.Origins.Kernel52
import SDscan.Split.InlineIdent.Origins.Kernel53
import SDscan.Split.InlineIdent.Origins.Kernel54
import SDscan.Split.InlineIdent.Origins.Kernel55
import SDscan.Split.InlineIdent.Origins.Kernel56
import SDscan.Split.InlineIdent.Origins.Kernel57
import SDscan.Split.InlineIdent.Origins.Kernel58
import SDscan.Split.InlineIdent.Origins.Kernel59
import SDscan.Split.InlineIdent.Origins.Kernel60
import SDscan.Split.InlineIdent.Origins.Kernel61
import SDscan.Split.InlineIdent.Origins.Kernel62
import SDscan.Split.InlineIdent.Origins.Kernel63
import SDscan.Split.InlineIdent.Origins.Kernel64
import SDscan.Split.InlineIdent.Origins.Kernel65
import SDscan.Split.InlineIdent.Origins.Kernel66
import SDscan.Split.InlineIdent.Origins.Kernel67
import SDscan.Split.InlineIdent.Origins.Kernel68
import SDscan.Split.InlineIdent.Origins.Kernel69
import SDscan.Split.InlineIdent.Origins.Kernel70
import SDscan.Split.InlineIdent.Origins.Kernel71
import SDscan.Split.InlineIdent.Origins.Kernel72
import SDscan.Split.InlineIdent.Origins.Kernel73
import SDscan.Split.InlineIdent.Origins.Kernel74
import SDscan.Split.InlineIdent.Origins.Kernel75
import SDscan.Split.InlineIdent.Origins.Kernel76
import SDscan.Split.InlineIdent.Origins.Kernel77

/-! [inferred] Every proposed scalar prefix edge passes the finite check.
This statement is deliberately separate from semantic transfer soundness.
-- @ref LLP 0002.003#34-producers — only the checked candidate is consumed by interpretation.
-/
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem origin_chunks_checked : (List.range 78).all originCheckChunk = true := by
  simp only [List.range_succ,List.range_zero,List.all_append,List.all_cons,List.all_nil,
    origin_checked_00,origin_checked_01,origin_checked_02,origin_checked_03,origin_checked_04,origin_checked_05,origin_checked_06,origin_checked_07,origin_checked_08,origin_checked_09,origin_checked_10,origin_checked_11,origin_checked_12,origin_checked_13,origin_checked_14,origin_checked_15,origin_checked_16,origin_checked_17,origin_checked_18,origin_checked_19,origin_checked_20,origin_checked_21,origin_checked_22,origin_checked_23,origin_checked_24,origin_checked_25,origin_checked_26,origin_checked_27,origin_checked_28,origin_checked_29,origin_checked_30,origin_checked_31,origin_checked_32,origin_checked_33,origin_checked_34,origin_checked_35,origin_checked_36,origin_checked_37,origin_checked_38,origin_checked_39,origin_checked_40,origin_checked_41,origin_checked_42,origin_checked_43,origin_checked_44,origin_checked_45,origin_checked_46,origin_checked_47,origin_checked_48,origin_checked_49,origin_checked_50,origin_checked_51,origin_checked_52,origin_checked_53,origin_checked_54,origin_checked_55,origin_checked_56,origin_checked_57,origin_checked_58,origin_checked_59,origin_checked_60,origin_checked_61,origin_checked_62,origin_checked_63,origin_checked_64,origin_checked_65,origin_checked_66,origin_checked_67,origin_checked_68,origin_checked_69,origin_checked_70,origin_checked_71,origin_checked_72,origin_checked_73,origin_checked_74,origin_checked_75,origin_checked_76,origin_checked_77,Bool.true_and]

theorem origin_checked (number : Nat) (bound : number < 4938) : originCheck number = true := by
  have chunkBound : number/64 < 78 := by omega
  have checked := List.all_eq_true.mp origin_chunks_checked (number/64) (List.mem_range.mpr chunkBound)
  have offsetBound : number%64 < min 64 (4938-64*(number/64)) := by omega
  have result := List.all_eq_true.mp checked (number%64) (List.mem_range.mpr offsetBound)
  have position : 64*(number/64)+number%64 = number := by omega
  simpa only [position] using result

theorem origin_incoming_chunks_checked : (List.range 78).all originIncomingChunk = true := by
  simp only [List.range_succ,List.range_zero,List.all_append,List.all_cons,List.all_nil,
    origin_incoming_checked_00,origin_incoming_checked_01,origin_incoming_checked_02,origin_incoming_checked_03,origin_incoming_checked_04,origin_incoming_checked_05,origin_incoming_checked_06,origin_incoming_checked_07,origin_incoming_checked_08,origin_incoming_checked_09,origin_incoming_checked_10,origin_incoming_checked_11,origin_incoming_checked_12,origin_incoming_checked_13,origin_incoming_checked_14,origin_incoming_checked_15,origin_incoming_checked_16,origin_incoming_checked_17,origin_incoming_checked_18,origin_incoming_checked_19,origin_incoming_checked_20,origin_incoming_checked_21,origin_incoming_checked_22,origin_incoming_checked_23,origin_incoming_checked_24,origin_incoming_checked_25,origin_incoming_checked_26,origin_incoming_checked_27,origin_incoming_checked_28,origin_incoming_checked_29,origin_incoming_checked_30,origin_incoming_checked_31,origin_incoming_checked_32,origin_incoming_checked_33,origin_incoming_checked_34,origin_incoming_checked_35,origin_incoming_checked_36,origin_incoming_checked_37,origin_incoming_checked_38,origin_incoming_checked_39,origin_incoming_checked_40,origin_incoming_checked_41,origin_incoming_checked_42,origin_incoming_checked_43,origin_incoming_checked_44,origin_incoming_checked_45,origin_incoming_checked_46,origin_incoming_checked_47,origin_incoming_checked_48,origin_incoming_checked_49,origin_incoming_checked_50,origin_incoming_checked_51,origin_incoming_checked_52,origin_incoming_checked_53,origin_incoming_checked_54,origin_incoming_checked_55,origin_incoming_checked_56,origin_incoming_checked_57,origin_incoming_checked_58,origin_incoming_checked_59,origin_incoming_checked_60,origin_incoming_checked_61,origin_incoming_checked_62,origin_incoming_checked_63,origin_incoming_checked_64,origin_incoming_checked_65,origin_incoming_checked_66,origin_incoming_checked_67,origin_incoming_checked_68,origin_incoming_checked_69,origin_incoming_checked_70,origin_incoming_checked_71,origin_incoming_checked_72,origin_incoming_checked_73,origin_incoming_checked_74,origin_incoming_checked_75,origin_incoming_checked_76,origin_incoming_checked_77,Bool.true_and]

theorem origin_incoming_checked (number : Nat) (bound : number < 4938) : originIncomingCheck number = true := by
  have chunkBound : number/64 < 78 := by omega
  have checked := List.all_eq_true.mp origin_incoming_chunks_checked (number/64) (List.mem_range.mpr chunkBound)
  have offsetBound : number%64 < min 64 (4938-64*(number/64)) := by omega
  have result := List.all_eq_true.mp checked (number%64) (List.mem_range.mpr offsetBound)
  have position : 64*(number/64)+number%64 = number := by omega
  simpa only [position] using result

theorem origin_form_chunks_checked : (List.range 78).all originFormChunk = true := by
  simp only [List.range_succ,List.range_zero,List.all_append,List.all_cons,List.all_nil,
    origin_forms_checked_00,origin_forms_checked_01,origin_forms_checked_02,origin_forms_checked_03,origin_forms_checked_04,origin_forms_checked_05,origin_forms_checked_06,origin_forms_checked_07,origin_forms_checked_08,origin_forms_checked_09,origin_forms_checked_10,origin_forms_checked_11,origin_forms_checked_12,origin_forms_checked_13,origin_forms_checked_14,origin_forms_checked_15,origin_forms_checked_16,origin_forms_checked_17,origin_forms_checked_18,origin_forms_checked_19,origin_forms_checked_20,origin_forms_checked_21,origin_forms_checked_22,origin_forms_checked_23,origin_forms_checked_24,origin_forms_checked_25,origin_forms_checked_26,origin_forms_checked_27,origin_forms_checked_28,origin_forms_checked_29,origin_forms_checked_30,origin_forms_checked_31,origin_forms_checked_32,origin_forms_checked_33,origin_forms_checked_34,origin_forms_checked_35,origin_forms_checked_36,origin_forms_checked_37,origin_forms_checked_38,origin_forms_checked_39,origin_forms_checked_40,origin_forms_checked_41,origin_forms_checked_42,origin_forms_checked_43,origin_forms_checked_44,origin_forms_checked_45,origin_forms_checked_46,origin_forms_checked_47,origin_forms_checked_48,origin_forms_checked_49,origin_forms_checked_50,origin_forms_checked_51,origin_forms_checked_52,origin_forms_checked_53,origin_forms_checked_54,origin_forms_checked_55,origin_forms_checked_56,origin_forms_checked_57,origin_forms_checked_58,origin_forms_checked_59,origin_forms_checked_60,origin_forms_checked_61,origin_forms_checked_62,origin_forms_checked_63,origin_forms_checked_64,origin_forms_checked_65,origin_forms_checked_66,origin_forms_checked_67,origin_forms_checked_68,origin_forms_checked_69,origin_forms_checked_70,origin_forms_checked_71,origin_forms_checked_72,origin_forms_checked_73,origin_forms_checked_74,origin_forms_checked_75,origin_forms_checked_76,origin_forms_checked_77,Bool.true_and]

theorem origin_form_checked (index : Nat) (bound : index < 4359) :
    originTransferForm (SShape.Certificate.target index) = true := by
  have chunkBound : index/64 < 78 := by omega
  have checked := List.all_eq_true.mp origin_form_chunks_checked (index/64) (List.mem_range.mpr chunkBound)
  have offsetBound : index%64 < min 64 (4359-64*(index/64)) := by omega
  have result := List.all_eq_true.mp checked (index%64) (List.mem_range.mpr offsetBound)
  have position : 64*(index/64)+index%64 = index := by omega
  simpa only [position] using result

#print axioms origin_incoming_checked
#print axioms origin_form_checked

#print axioms origin_checked
end SDscan.Split.InlineIdent
