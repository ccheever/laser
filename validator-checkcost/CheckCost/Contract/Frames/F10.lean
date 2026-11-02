import CheckCost.Contract.Frames.F10.Data
set_option maxRecDepth 65536
set_option maxHeartbeats 0
open Validator.Showcase.FragmentV1 LaserFragment CheckCost.Contract
namespace CheckCost.Contract.Frames.F10
theorem names_eq : fn_937.locals.map (·.name) = ks00.map (fun x => x.value.decl.name) := by rfl
theorem locals_valid : fn_937.locals.all (·.ty.valid) = true := by decide +kernel
theorem results_valid : fn_937.results.all Ty.valid = true := by decide +kernel
def nk00 : List Nat := [1584683486796, 30729137753576703426778990882579162451165399230040226557]
theorem keys_append00 : ks00.map KeyBinding.nameKey = [] ++ nk00 := by rfl
theorem keys_chunk00 : nk00.Nodup := by decide +kernel
theorem keys_sep00 : ([].all fun a => nk00.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd00 : (ks00.map KeyBinding.nameKey).Nodup := by
  rw [keys_append00]; exact nodup_append_checks [] nk00 (by exact List.nodup_nil) keys_chunk00 keys_sep00
theorem keys_nodup : (ks00.map KeyBinding.nameKey).Nodup := keys_nd00
theorem names_distinct : distinct (fn_937.locals.map (·.name)) = true := names_distinct_keyed _ _ names_eq keys_nodup
def frame : Frame := frameOf program fn_937 (ks00.map KeyBinding.value)
theorem frame_eq : staticFrame program fn_937 = .ok frame :=
  staticFrame_eq_of program fn_937 (ks00.map KeyBinding.value) names_distinct locals_valid results_valid bindings_eq
theorem lookup : program.function "threshold_digit" = .ok fn_937 := by rfl
theorem preflight_ok : preflight program fn_937 frame = .ok () := by decide +kernel
theorem dag_ok : dagPart program fn_937 = .ok () := by decide +kernel
theorem get000 : frame.binding "i@265" = .ok k000.value :=
  (congrArg (fun name : Name => frame.binding name) (show "i@265" = k000.value.decl.name from rfl)).trans (binding_by_key frame ks00 rfl k000 (by rfl))
theorem get001 : frame.binding "$thresholdNumericDigit0" = .ok k001.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$thresholdNumericDigit0" = k001.value.decl.name from rfl)).trans (binding_by_key frame ks00 rfl k001 (by rfl))
end CheckCost.Contract.Frames.F10
