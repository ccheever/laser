import CheckCost.Contract.Frames.F12.Data
set_option maxRecDepth 65536
set_option maxHeartbeats 0
open Validator.Showcase.FragmentV1 LaserFragment CheckCost.Contract
namespace CheckCost.Contract.Frames.F12
theorem names_eq : fn_946.locals.map (·.name) = ks01.map (fun x => x.value.decl.name) := by rfl
theorem locals_valid : fn_946.locals.all (·.ty.valid) = true := by decide +kernel
theorem results_valid : fn_946.results.all Ty.valid = true := by decide +kernel
def nk00 : List Nat := [102420026203231984, 1752929381558297410332212, 84831549783681396, 1614271504015902532159105007779866827, 84831549783681398, 1614271504015902532159105007779866829, 84831549783681400, 1614271504015902532159105007779866831]
theorem keys_append00 : ks00.map KeyBinding.nameKey = [] ++ nk00 := by rfl
theorem keys_chunk00 : nk00.Nodup := by decide +kernel
theorem keys_sep00 : ([].all fun a => nk00.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd00 : (ks00.map KeyBinding.nameKey).Nodup := by
  rw [keys_append00]; exact nodup_append_checks [] nk00 (by exact List.nodup_nil) keys_chunk00 keys_sep00
def nk01 : List Nat := [84831549783681402, 1614271504015902532159105007779866833]
theorem keys_append01 : ks01.map KeyBinding.nameKey = (ks00.map KeyBinding.nameKey) ++ nk01 := by rfl
theorem keys_chunk01 : nk01.Nodup := by decide +kernel
theorem keys_sep01 : ((ks00.map KeyBinding.nameKey).all fun a => nk01.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd01 : (ks01.map KeyBinding.nameKey).Nodup := by
  rw [keys_append01]; exact nodup_append_checks (ks00.map KeyBinding.nameKey) nk01 keys_nd00 keys_chunk01 keys_sep01
theorem keys_nodup : (ks01.map KeyBinding.nameKey).Nodup := keys_nd01
theorem names_distinct : distinct (fn_946.locals.map (·.name)) = true := names_distinct_keyed _ _ names_eq keys_nodup
def frame : Frame := frameOf program fn_946 (ks01.map KeyBinding.value)
theorem frame_eq : staticFrame program fn_946 = .ok frame :=
  staticFrame_eq_of program fn_946 (ks01.map KeyBinding.value) names_distinct locals_valid results_valid bindings_eq
theorem lookup : program.function "frame" = .ok fn_946 := by rfl
theorem preflight_ok : preflight program fn_946 frame = .ok () := by decide +kernel
theorem dag_ok : dagPart program fn_946 = .ok () := by decide +kernel
theorem get000 : frame.binding "at@1288" = .ok k000.value :=
  (congrArg (fun name : Name => frame.binding name) (show "at@1288" = k000.value.decl.name from rfl)).trans (binding_by_key frame ks01 rfl k000 (by rfl))
theorem get001 : frame.binding "depth@1298" = .ok k001.value :=
  (congrArg (fun name : Name => frame.binding name) (show "depth@1298" = k001.value.decl.name from rfl)).trans (binding_by_key frame ks01 rfl k001 (by rfl))
theorem get002 : frame.binding "$index0" = .ok k002.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index0" = k002.value.decl.name from rfl)).trans (binding_by_key frame ks01 rfl k002 (by rfl))
theorem get003 : frame.binding "$assignmentRhs1" = .ok k003.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs1" = k003.value.decl.name from rfl)).trans (binding_by_key frame ks01 rfl k003 (by rfl))
theorem get004 : frame.binding "$index2" = .ok k004.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index2" = k004.value.decl.name from rfl)).trans (binding_by_key frame ks01 rfl k004 (by rfl))
theorem get005 : frame.binding "$assignmentRhs3" = .ok k005.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs3" = k005.value.decl.name from rfl)).trans (binding_by_key frame ks01 rfl k005 (by rfl))
theorem get006 : frame.binding "$index4" = .ok k006.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index4" = k006.value.decl.name from rfl)).trans (binding_by_key frame ks01 rfl k006 (by rfl))
theorem get007 : frame.binding "$assignmentRhs5" = .ok k007.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs5" = k007.value.decl.name from rfl)).trans (binding_by_key frame ks01 rfl k007 (by rfl))
theorem get008 : frame.binding "$index6" = .ok k008.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index6" = k008.value.decl.name from rfl)).trans (binding_by_key frame ks01 rfl k008 (by rfl))
theorem get009 : frame.binding "$assignmentRhs7" = .ok k009.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs7" = k009.value.decl.name from rfl)).trans (binding_by_key frame ks01 rfl k009 (by rfl))
end CheckCost.Contract.Frames.F12
