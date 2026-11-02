import CheckCost.Contract.Frames.F01.Data
set_option maxRecDepth 65536
set_option maxHeartbeats 0
open Validator.Showcase.FragmentV1 LaserFragment CheckCost.Contract
namespace CheckCost.Contract.Frames.F01
theorem names_eq : fn_942.locals.map (·.name) = ks00.map (fun x => x.value.decl.name) := by rfl
theorem locals_valid : fn_942.locals.all (·.ty.valid) = true := by decide +kernel
theorem results_valid : fn_942.results.all Ty.valid = true := by decide +kernel
def nk00 : List Nat := [1558508861767, 6281543525545230574541137562290012, 1614356686065124257657079097903972561, 27408105571057557808795118153357508120955639, 1810277964862780635713108758911111782758577044974, 6281543525545230574541137562290016, 1614356686065124257657079097903972565]
theorem keys_append00 : ks00.map KeyBinding.nameKey = [] ++ nk00 := by rfl
theorem keys_chunk00 : nk00.Nodup := by decide +kernel
theorem keys_sep00 : ([].all fun a => nk00.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd00 : (ks00.map KeyBinding.nameKey).Nodup := by
  rw [keys_append00]; exact nodup_append_checks [] nk00 (by exact List.nodup_nil) keys_chunk00 keys_sep00
theorem keys_nodup : (ks00.map KeyBinding.nameKey).Nodup := keys_nd00
theorem names_distinct : distinct (fn_942.locals.map (·.name)) = true := names_distinct_keyed _ _ names_eq keys_nodup
def frame : Frame := frameOf program fn_942 (ks00.map KeyBinding.value)
theorem frame_eq : staticFrame program fn_942 = .ok frame :=
  staticFrame_eq_of program fn_942 (ks00.map KeyBinding.value) names_distinct locals_valid results_valid bindings_eq
theorem lookup : program.function "space" = .ok fn_942 := by rfl
theorem preflight_ok : preflight program fn_942 frame = .ok () := by decide +kernel
theorem dag_ok : dagPart program fn_942 = .ok () := by decide +kernel
theorem get000 : frame.binding "c@536" = .ok k000.value :=
  (congrArg (fun name : Name => frame.binding name) (show "c@536" = k000.value.decl.name from rfl)).trans (binding_by_key frame ks00 rfl k000 (by rfl))
theorem get001 : frame.binding "$equalityLeft0" = .ok k001.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft0" = k001.value.decl.name from rfl)).trans (binding_by_key frame ks00 rfl k001 (by rfl))
theorem get002 : frame.binding "$equalityRight1" = .ok k002.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight1" = k002.value.decl.name from rfl)).trans (binding_by_key frame ks00 rfl k002 (by rfl))
theorem get003 : frame.binding "$shortCircuitLeft2" = .ok k003.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft2" = k003.value.decl.name from rfl)).trans (binding_by_key frame ks00 rfl k003 (by rfl))
theorem get004 : frame.binding "$shortCircuitResult3" = .ok k004.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult3" = k004.value.decl.name from rfl)).trans (binding_by_key frame ks00 rfl k004 (by rfl))
theorem get005 : frame.binding "$equalityLeft4" = .ok k005.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft4" = k005.value.decl.name from rfl)).trans (binding_by_key frame ks00 rfl k005 (by rfl))
theorem get006 : frame.binding "$equalityRight5" = .ok k006.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight5" = k006.value.decl.name from rfl)).trans (binding_by_key frame ks00 rfl k006 (by rfl))
end CheckCost.Contract.Frames.F01
