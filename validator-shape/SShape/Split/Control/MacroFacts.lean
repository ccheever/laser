import SShape.Split.Control.MacroFrame
import SShape.Split.Control.Invariant

/-! [inferred] Small finite facts connect the selected replacement lists,
source emissions, allowed scratch writes and demanded exit registers.
-- @ref LLP 0002.003#34-producers — recheck every static premise of whole-macro replay.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def emissionCheck (start count : Nat) (code : List Instr) : Bool :=
  (List.range count).all (fun j => decide (emitted (start+j) = if j = 0 then code else []))

 theorem region_emission (start count : Nat) (code : List Instr) (checked : emissionCheck start count code = true)
    (offset : Nat) (bound : offset < count) : emitted (start+offset) = if offset = 0 then code else [] :=
  of_decide_eq_true (List.all_eq_true.mp checked offset (List.mem_range.mpr bound))

 theorem pure0_emission : emissionCheck 3362 14 pureTarget0.toList = true := by decide +kernel
 theorem pure1_emission : emissionCheck 3390 23 pureTarget1.toList = true := by decide +kernel
 theorem pure2_emission : emissionCheck 1844 23 pureTarget2.toList = true := by decide +kernel
 theorem pure3_emission : emissionCheck 3934 33 pureTarget3.toList = true := by decide +kernel

 theorem pure0_source_frame : regionFrame [0] pureSource0 = true := by decide +kernel
 theorem pure1_source_frame : regionFrame [0] pureSource1 = true := by decide +kernel
 theorem pure2_source_frame : regionFrame [0] pureSource2 = true := by decide +kernel
 theorem pure3_source_frame : regionFrame [5,7] pureSource3 = true := by decide +kernel
 theorem pure0_target_frame : regionFrame [0,17] pureTarget0 = true := by decide +kernel
 theorem pure1_target_frame : regionFrame [0,17] pureTarget1 = true := by decide +kernel
 theorem pure2_target_frame : regionFrame [0,17] pureTarget2 = true := by decide +kernel
 theorem pure3_target_frame : regionFrame [7,17] pureTarget3 = true := by decide +kernel

 theorem pure0_exit_dead : (live 3376).all (fun q => q ∉ [17,32]) = true := by decide +kernel
 theorem pure1_exit_dead : (live 3413).all (fun q => q ∉ [17,32]) = true := by decide +kernel
 theorem pure2_exit_dead : (live 1867).all (fun q => q ∉ [17,32]) = true := by decide +kernel
 theorem pure3_exit_dead : (live 3967).all (fun q => q ∉ [5,17,32]) = true := by decide +kernel

end SShape.Split.Control
