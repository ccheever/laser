import CheckCost.Contract.Frames.F02.Data
set_option maxRecDepth 65536
set_option maxHeartbeats 0
open Validator.Showcase.FragmentV1 LaserFragment CheckCost.Contract
namespace CheckCost.Contract.Frames.F02
theorem names_eq : fn_944.locals.map (·.name) = ks00.map (fun x => x.value.decl.name) := by rfl
theorem locals_valid : fn_944.locals.all (·.ty.valid) = true := by decide +kernel
theorem results_valid : fn_944.results.all Ty.valid = true := by decide +kernel
def nk00 : List Nat := [1584683751766, 1439980433541470317440173, 1284423493538, 1284525341097, 84831549783681399, 370089816826026312166890984]
theorem keys_append00 : ks00.map KeyBinding.nameKey = [] ++ nk00 := by rfl
theorem keys_chunk00 : nk00.Nodup := by decide +kernel
theorem keys_sep00 : ([].all fun a => nk00.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd00 : (ks00.map KeyBinding.nameKey).Nodup := by
  rw [keys_append00]; exact nodup_append_checks [] nk00 (by exact List.nodup_nil) keys_chunk00 keys_sep00
theorem keys_nodup : (ks00.map KeyBinding.nameKey).Nodup := keys_nd00
theorem names_distinct : distinct (fn_944.locals.map (·.name)) = true := names_distinct_keyed _ _ names_eq keys_nodup
def frame : Frame := frameOf program fn_944 (ks00.map KeyBinding.value)
theorem frame_eq : staticFrame program fn_944 = .ok frame :=
  staticFrame_eq_of program fn_944 (ks00.map KeyBinding.value) names_distinct locals_valid results_valid bindings_eq
theorem lookup : program.function "at" = .ok fn_944 := by rfl
theorem preflight_ok : preflight program fn_944 frame = .ok () := by decide +kernel
theorem dag_ok : dagPart program fn_944 = .ok () := by decide +kernel
theorem get000 : frame.binding "i@698" = .ok k000.value :=
  (congrArg (fun name : Name => frame.binding name) (show "i@698" = k000.value.decl.name from rfl)).trans (binding_by_key frame ks00 rfl k000 (by rfl))
theorem get001 : frame.binding "$ifResult0" = .ok k001.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$ifResult0" = k001.value.decl.name from rfl)).trans (binding_by_key frame ks00 rfl k001 (by rfl))
theorem get002 : frame.binding "$lhs1" = .ok k002.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs1" = k002.value.decl.name from rfl)).trans (binding_by_key frame ks00 rfl k002 (by rfl))
theorem get003 : frame.binding "$rhs2" = .ok k003.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs2" = k003.value.decl.name from rfl)).trans (binding_by_key frame ks00 rfl k003 (by rfl))
theorem get004 : frame.binding "$index3" = .ok k004.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index3" = k004.value.decl.name from rfl)).trans (binding_by_key frame ks00 rfl k004 (by rfl))
theorem get005 : frame.binding "$loadField4" = .ok k005.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField4" = k005.value.decl.name from rfl)).trans (binding_by_key frame ks00 rfl k005 (by rfl))
end CheckCost.Contract.Frames.F02
