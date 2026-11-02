import CheckCost.Contract.Frames.F14.Data
set_option maxRecDepth 65536
set_option maxHeartbeats 0
open Validator.Showcase.FragmentV1 LaserFragment CheckCost.Contract
namespace CheckCost.Contract.Frames.F14
theorem names_eq : fn_941.locals.map (·.name) = ks02.map (fun x => x.value.decl.name) := by rfl
theorem locals_valid : fn_941.locals.all (·.ty.valid) = true := by decide +kernel
theorem results_valid : fn_941.results.all Ty.valid = true := by decide +kernel
def nk00 : List Nat := [1558508795464, 7895820162143274229274192096830653123469914007812378245957, 1284423493538, 1284525341097, 27408105571057557808795118153357508120955640, 1810277964862780635713108758911111782758577044975, 1284423493542, 1284525341101]
theorem keys_append00 : ks00.map KeyBinding.nameKey = [] ++ nk00 := by rfl
theorem keys_chunk00 : nk00.Nodup := by decide +kernel
theorem keys_sep00 : ([].all fun a => nk00.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd00 : (ks00.map KeyBinding.nameKey).Nodup := by
  rw [keys_append00]; exact nodup_append_checks [] nk00 (by exact List.nodup_nil) keys_chunk00 keys_sep00
def nk01 : List Nat := [27408105571057557808795118153357508120955644, 1810277964862780635713108758911111782758577044979, 1284423493546, 330123012661721, 7043883131761792356860345365412879587085599016, 465241436969734623378268951040155728168954300557855, 330096837839318, 330123012661725]
theorem keys_append01 : ks01.map KeyBinding.nameKey = (ks00.map KeyBinding.nameKey) ++ nk01 := by rfl
theorem keys_chunk01 : nk01.Nodup := by decide +kernel
theorem keys_sep01 : ((ks00.map KeyBinding.nameKey).all fun a => nk01.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd01 : (ks01.map KeyBinding.nameKey).Nodup := by
  rw [keys_append01]; exact nodup_append_checks (ks00.map KeyBinding.nameKey) nk01 keys_nd00 keys_chunk01 keys_sep01
def nk02 : List Nat := [7043883131761792356860345365412879587085599020, 465241436969734623378268951040155728168954300557859, 330096837839322, 330123012661729, 7043883131761792356860345365412879587085599024, 465241436969734623378268951040155728168954300558110, 330096837839573, 330123012661980]
theorem keys_append02 : ks02.map KeyBinding.nameKey = (ks01.map KeyBinding.nameKey) ++ nk02 := by rfl
theorem keys_chunk02 : nk02.Nodup := by decide +kernel
theorem keys_sep02 : ((ks01.map KeyBinding.nameKey).all fun a => nk02.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd02 : (ks02.map KeyBinding.nameKey).Nodup := by
  rw [keys_append02]; exact nodup_append_checks (ks01.map KeyBinding.nameKey) nk02 keys_nd01 keys_chunk02 keys_sep02
theorem keys_nodup : (ks02.map KeyBinding.nameKey).Nodup := keys_nd02
theorem names_distinct : distinct (fn_941.locals.map (·.name)) = true := names_distinct_keyed _ _ names_eq keys_nodup
def frame : Frame := frameOf program fn_941 (ks02.map KeyBinding.value)
theorem frame_eq : staticFrame program fn_941 = .ok frame :=
  staticFrame_eq_of program fn_941 (ks02.map KeyBinding.value) names_distinct locals_valid results_valid bindings_eq
theorem lookup : program.function "hex" = .ok fn_941 := by rfl
theorem preflight_ok : preflight program fn_941 frame = .ok () := by decide +kernel
theorem dag_ok : dagPart program fn_941 = .ok () := by decide +kernel
theorem get000 : frame.binding "c@429" = .ok k000.value :=
  (congrArg (fun name : Name => frame.binding name) (show "c@429" = k000.value.decl.name from rfl)).trans (binding_by_key frame ks02 rfl k000 (by rfl))
theorem get001 : frame.binding "$eagerPredicateArgument0" = .ok k001.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$eagerPredicateArgument0" = k001.value.decl.name from rfl)).trans (binding_by_key frame ks02 rfl k001 (by rfl))
theorem get002 : frame.binding "$lhs1" = .ok k002.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs1" = k002.value.decl.name from rfl)).trans (binding_by_key frame ks02 rfl k002 (by rfl))
theorem get003 : frame.binding "$rhs2" = .ok k003.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs2" = k003.value.decl.name from rfl)).trans (binding_by_key frame ks02 rfl k003 (by rfl))
theorem get004 : frame.binding "$shortCircuitLeft3" = .ok k004.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft3" = k004.value.decl.name from rfl)).trans (binding_by_key frame ks02 rfl k004 (by rfl))
theorem get005 : frame.binding "$shortCircuitResult4" = .ok k005.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult4" = k005.value.decl.name from rfl)).trans (binding_by_key frame ks02 rfl k005 (by rfl))
theorem get006 : frame.binding "$lhs5" = .ok k006.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs5" = k006.value.decl.name from rfl)).trans (binding_by_key frame ks02 rfl k006 (by rfl))
theorem get007 : frame.binding "$rhs6" = .ok k007.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs6" = k007.value.decl.name from rfl)).trans (binding_by_key frame ks02 rfl k007 (by rfl))
theorem get008 : frame.binding "$shortCircuitLeft7" = .ok k008.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft7" = k008.value.decl.name from rfl)).trans (binding_by_key frame ks02 rfl k008 (by rfl))
theorem get009 : frame.binding "$shortCircuitResult8" = .ok k009.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult8" = k009.value.decl.name from rfl)).trans (binding_by_key frame ks02 rfl k009 (by rfl))
theorem get010 : frame.binding "$lhs9" = .ok k010.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs9" = k010.value.decl.name from rfl)).trans (binding_by_key frame ks02 rfl k010 (by rfl))
theorem get011 : frame.binding "$rhs10" = .ok k011.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs10" = k011.value.decl.name from rfl)).trans (binding_by_key frame ks02 rfl k011 (by rfl))
theorem get012 : frame.binding "$shortCircuitLeft11" = .ok k012.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft11" = k012.value.decl.name from rfl)).trans (binding_by_key frame ks02 rfl k012 (by rfl))
theorem get013 : frame.binding "$shortCircuitResult12" = .ok k013.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult12" = k013.value.decl.name from rfl)).trans (binding_by_key frame ks02 rfl k013 (by rfl))
theorem get014 : frame.binding "$lhs13" = .ok k014.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs13" = k014.value.decl.name from rfl)).trans (binding_by_key frame ks02 rfl k014 (by rfl))
theorem get015 : frame.binding "$rhs14" = .ok k015.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs14" = k015.value.decl.name from rfl)).trans (binding_by_key frame ks02 rfl k015 (by rfl))
theorem get016 : frame.binding "$shortCircuitLeft15" = .ok k016.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft15" = k016.value.decl.name from rfl)).trans (binding_by_key frame ks02 rfl k016 (by rfl))
theorem get017 : frame.binding "$shortCircuitResult16" = .ok k017.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult16" = k017.value.decl.name from rfl)).trans (binding_by_key frame ks02 rfl k017 (by rfl))
theorem get018 : frame.binding "$lhs17" = .ok k018.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs17" = k018.value.decl.name from rfl)).trans (binding_by_key frame ks02 rfl k018 (by rfl))
theorem get019 : frame.binding "$rhs18" = .ok k019.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs18" = k019.value.decl.name from rfl)).trans (binding_by_key frame ks02 rfl k019 (by rfl))
theorem get020 : frame.binding "$shortCircuitLeft19" = .ok k020.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft19" = k020.value.decl.name from rfl)).trans (binding_by_key frame ks02 rfl k020 (by rfl))
theorem get021 : frame.binding "$shortCircuitResult20" = .ok k021.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult20" = k021.value.decl.name from rfl)).trans (binding_by_key frame ks02 rfl k021 (by rfl))
theorem get022 : frame.binding "$lhs21" = .ok k022.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs21" = k022.value.decl.name from rfl)).trans (binding_by_key frame ks02 rfl k022 (by rfl))
theorem get023 : frame.binding "$rhs22" = .ok k023.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs22" = k023.value.decl.name from rfl)).trans (binding_by_key frame ks02 rfl k023 (by rfl))
end CheckCost.Contract.Frames.F14
