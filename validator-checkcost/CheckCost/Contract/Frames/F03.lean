import CheckCost.Contract.Frames.F03.Data
set_option maxRecDepth 65536
set_option maxHeartbeats 0
open Validator.Showcase.FragmentV1 LaserFragment CheckCost.Contract
namespace CheckCost.Contract.Frames.F03
theorem names_eq : fn_939.locals.map (·.name) = ks01.map (fun x => x.value.decl.name) := by rfl
theorem locals_valid : fn_939.locals.all (·.ty.valid) = true := by decide +kernel
theorem results_valid : fn_939.results.all Ty.valid = true := by decide +kernel
def nk00 : List Nat := [1558508664389, 1284423493537, 1284525341096, 27408105571057557808795118153357508120955639, 1810277964862780635713108758911111782758577044974, 1284423493541, 1284525341100, 27408105571057557808795118153357508120955643]
theorem keys_append00 : ks00.map KeyBinding.nameKey = [] ++ nk00 := by rfl
theorem keys_chunk00 : nk00.Nodup := by decide +kernel
theorem keys_sep00 : ([].all fun a => nk00.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd00 : (ks00.map KeyBinding.nameKey).Nodup := by
  rw [keys_append00]; exact nodup_append_checks [] nk00 (by exact List.nodup_nil) keys_chunk00 keys_sep00
def nk01 : List Nat := [1810277964862780635713108758911111782758577044978, 1284423493545, 1284525341104, 7043883131761792356860345365412879587085599015, 465241436969734623378268951040155728168954300557854, 330096837839317, 330123012661724]
theorem keys_append01 : ks01.map KeyBinding.nameKey = (ks00.map KeyBinding.nameKey) ++ nk01 := by rfl
theorem keys_chunk01 : nk01.Nodup := by decide +kernel
theorem keys_sep01 : ((ks00.map KeyBinding.nameKey).all fun a => nk01.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd01 : (ks01.map KeyBinding.nameKey).Nodup := by
  rw [keys_append01]; exact nodup_append_checks (ks00.map KeyBinding.nameKey) nk01 keys_nd00 keys_chunk01 keys_sep01
theorem keys_nodup : (ks01.map KeyBinding.nameKey).Nodup := keys_nd01
theorem names_distinct : distinct (fn_939.locals.map (·.name)) = true := names_distinct_keyed _ _ names_eq keys_nodup
def frame : Frame := frameOf program fn_939 (ks01.map KeyBinding.value)
theorem frame_eq : staticFrame program fn_939 = .ok frame :=
  staticFrame_eq_of program fn_939 (ks01.map KeyBinding.value) names_distinct locals_valid results_valid bindings_eq
theorem lookup : program.function "letter" = .ok fn_939 := by rfl
theorem preflight_ok : preflight program fn_939 frame = .ok () := by decide +kernel
theorem dag_ok : dagPart program fn_939 = .ok () := by decide +kernel
theorem get000 : frame.binding "c@264" = .ok k000.value :=
  (congrArg (fun name : Name => frame.binding name) (show "c@264" = k000.value.decl.name from rfl)).trans (binding_by_key frame ks01 rfl k000 (by rfl))
theorem get001 : frame.binding "$lhs0" = .ok k001.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs0" = k001.value.decl.name from rfl)).trans (binding_by_key frame ks01 rfl k001 (by rfl))
theorem get002 : frame.binding "$rhs1" = .ok k002.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs1" = k002.value.decl.name from rfl)).trans (binding_by_key frame ks01 rfl k002 (by rfl))
theorem get003 : frame.binding "$shortCircuitLeft2" = .ok k003.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft2" = k003.value.decl.name from rfl)).trans (binding_by_key frame ks01 rfl k003 (by rfl))
theorem get004 : frame.binding "$shortCircuitResult3" = .ok k004.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult3" = k004.value.decl.name from rfl)).trans (binding_by_key frame ks01 rfl k004 (by rfl))
theorem get005 : frame.binding "$lhs4" = .ok k005.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs4" = k005.value.decl.name from rfl)).trans (binding_by_key frame ks01 rfl k005 (by rfl))
theorem get006 : frame.binding "$rhs5" = .ok k006.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs5" = k006.value.decl.name from rfl)).trans (binding_by_key frame ks01 rfl k006 (by rfl))
theorem get007 : frame.binding "$shortCircuitLeft6" = .ok k007.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft6" = k007.value.decl.name from rfl)).trans (binding_by_key frame ks01 rfl k007 (by rfl))
theorem get008 : frame.binding "$shortCircuitResult7" = .ok k008.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult7" = k008.value.decl.name from rfl)).trans (binding_by_key frame ks01 rfl k008 (by rfl))
theorem get009 : frame.binding "$lhs8" = .ok k009.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs8" = k009.value.decl.name from rfl)).trans (binding_by_key frame ks01 rfl k009 (by rfl))
theorem get010 : frame.binding "$rhs9" = .ok k010.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs9" = k010.value.decl.name from rfl)).trans (binding_by_key frame ks01 rfl k010 (by rfl))
theorem get011 : frame.binding "$shortCircuitLeft10" = .ok k011.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft10" = k011.value.decl.name from rfl)).trans (binding_by_key frame ks01 rfl k011 (by rfl))
theorem get012 : frame.binding "$shortCircuitResult11" = .ok k012.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult11" = k012.value.decl.name from rfl)).trans (binding_by_key frame ks01 rfl k012 (by rfl))
theorem get013 : frame.binding "$lhs12" = .ok k013.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs12" = k013.value.decl.name from rfl)).trans (binding_by_key frame ks01 rfl k013 (by rfl))
theorem get014 : frame.binding "$rhs13" = .ok k014.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs13" = k014.value.decl.name from rfl)).trans (binding_by_key frame ks01 rfl k014 (by rfl))
end CheckCost.Contract.Frames.F03
