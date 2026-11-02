import CheckCost.Contract.Frames.F15.Data
set_option maxRecDepth 65536
set_option maxHeartbeats 0
open Validator.Showcase.FragmentV1 LaserFragment CheckCost.Contract
namespace CheckCost.Contract.Frames.F15
theorem names_eq : fn_951.locals.map (·.name) = ks03.map (fun x => x.value.decl.name) := by rfl
theorem locals_valid : fn_951.locals.all (·.ty.valid) = true := by decide +kernel
theorem results_valid : fn_951.results.all Ty.valid = true := by decide +kernel
def nk00 : List Nat := [400536777737597, 7011050678138733115354, 6281543525545230574541137562290012, 1614356686065124257657079097903972561, 6281543525545230574541137562290014, 1614356686065124257657079097903972563, 6281543525545230574541137562290016, 1614356686065124257657079097903972565]
theorem keys_append00 : ks00.map KeyBinding.nameKey = [] ++ nk00 := by rfl
theorem keys_chunk00 : nk00.Nodup := by decide +kernel
theorem keys_sep00 : ([].all fun a => nk00.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd00 : (ks00.map KeyBinding.nameKey).Nodup := by
  rw [keys_append00]; exact nodup_append_checks [] nk00 (by exact List.nodup_nil) keys_chunk00 keys_sep00
def nk01 : List Nat := [6281543525545230574541137562290018, 1614356686065124257657079097903972567, 6281543525545230574541137562290020, 1614356686065124257657079097903972569, 1614356686065124257657072353508533390, 414889668318736934217869328161320948227, 7043883131761792356860345365412879587085599017, 465241436969734623378268951040155728168954300557856]
theorem keys_append01 : ks01.map KeyBinding.nameKey = (ks00.map KeyBinding.nameKey) ++ nk01 := by rfl
theorem keys_chunk01 : nk01.Nodup := by decide +kernel
theorem keys_sep01 : ((ks00.map KeyBinding.nameKey).all fun a => nk01.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd01 : (ks01.map KeyBinding.nameKey).Nodup := by
  rw [keys_append01]; exact nodup_append_checks (ks00.map KeyBinding.nameKey) nk01 keys_nd00 keys_chunk01 keys_sep01
def nk02 : List Nat := [1614356686065124257657072353508533394, 414889668318736934217869328161320948231, 1614356686065124257657072353508533396, 414889668318736934217869328161320948233, 7043883131761792356860345365412879587085599023, 465241436969734623378268951040155728168954300557862, 1614356686065124257657072353508533647, 414889668318736934217869328161320948484]
theorem keys_append02 : ks02.map KeyBinding.nameKey = (ks01.map KeyBinding.nameKey) ++ nk02 := by rfl
theorem keys_chunk02 : nk02.Nodup := by decide +kernel
theorem keys_sep02 : ((ks01.map KeyBinding.nameKey).all fun a => nk02.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd02 : (ks02.map KeyBinding.nameKey).Nodup := by
  rw [keys_append02]; exact nodup_append_checks (ks01.map KeyBinding.nameKey) nk02 keys_nd01 keys_chunk02 keys_sep02
def nk03 : List Nat := [1614356686065124257657072353508533649, 414889668318736934217869328161320948486, 7043883131761792356860345365412879587085599276, 465241436969734623378268951040155728168954300558115, 1614356686065124257657072353508533653, 414889668318736934217869328161320948490, 106637831228168297409874076839182995272799, 6282202538120843083700847586761002]
theorem keys_append03 : ks03.map KeyBinding.nameKey = (ks02.map KeyBinding.nameKey) ++ nk03 := by rfl
theorem keys_chunk03 : nk03.Nodup := by decide +kernel
theorem keys_sep03 : ((ks02.map KeyBinding.nameKey).all fun a => nk03.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd03 : (ks03.map KeyBinding.nameKey).Nodup := by
  rw [keys_append03]; exact nodup_append_checks (ks02.map KeyBinding.nameKey) nk03 keys_nd02 keys_chunk03 keys_sep03
theorem keys_nodup : (ks03.map KeyBinding.nameKey).Nodup := keys_nd03
theorem names_distinct : distinct (fn_951.locals.map (·.name)) = true := names_distinct_keyed _ _ names_eq keys_nodup
def frame : Frame := frameOf program fn_951 (ks03.map KeyBinding.value)
theorem frame_eq : staticFrame program fn_951 = .ok frame :=
  staticFrame_eq_of program fn_951 (ks03.map KeyBinding.value) names_distinct locals_valid results_valid bindings_eq
theorem lookup : program.function "punct" = .ok fn_951 := by rfl
theorem preflight_ok : preflight program fn_951 frame = .ok () := by decide +kernel
theorem dag_ok : dagPart program fn_951 = .ok () := by decide +kernel
theorem get000 : frame.binding "c@5734" = .ok k000.value :=
  (congrArg (fun name : Name => frame.binding name) (show "c@5734" = k000.value.decl.name from rfl)).trans (binding_by_key frame ks03 rfl k000 (by rfl))
theorem get001 : frame.binding "next@5741" = .ok k001.value :=
  (congrArg (fun name : Name => frame.binding name) (show "next@5741" = k001.value.decl.name from rfl)).trans (binding_by_key frame ks03 rfl k001 (by rfl))
theorem get002 : frame.binding "$equalityLeft0" = .ok k002.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft0" = k002.value.decl.name from rfl)).trans (binding_by_key frame ks03 rfl k002 (by rfl))
theorem get003 : frame.binding "$equalityRight1" = .ok k003.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight1" = k003.value.decl.name from rfl)).trans (binding_by_key frame ks03 rfl k003 (by rfl))
theorem get004 : frame.binding "$equalityLeft2" = .ok k004.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft2" = k004.value.decl.name from rfl)).trans (binding_by_key frame ks03 rfl k004 (by rfl))
theorem get005 : frame.binding "$equalityRight3" = .ok k005.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight3" = k005.value.decl.name from rfl)).trans (binding_by_key frame ks03 rfl k005 (by rfl))
theorem get006 : frame.binding "$equalityLeft4" = .ok k006.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft4" = k006.value.decl.name from rfl)).trans (binding_by_key frame ks03 rfl k006 (by rfl))
theorem get007 : frame.binding "$equalityRight5" = .ok k007.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight5" = k007.value.decl.name from rfl)).trans (binding_by_key frame ks03 rfl k007 (by rfl))
theorem get008 : frame.binding "$equalityLeft6" = .ok k008.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft6" = k008.value.decl.name from rfl)).trans (binding_by_key frame ks03 rfl k008 (by rfl))
theorem get009 : frame.binding "$equalityRight7" = .ok k009.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight7" = k009.value.decl.name from rfl)).trans (binding_by_key frame ks03 rfl k009 (by rfl))
theorem get010 : frame.binding "$equalityLeft8" = .ok k010.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft8" = k010.value.decl.name from rfl)).trans (binding_by_key frame ks03 rfl k010 (by rfl))
theorem get011 : frame.binding "$equalityRight9" = .ok k011.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight9" = k011.value.decl.name from rfl)).trans (binding_by_key frame ks03 rfl k011 (by rfl))
theorem get012 : frame.binding "$equalityLeft10" = .ok k012.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft10" = k012.value.decl.name from rfl)).trans (binding_by_key frame ks03 rfl k012 (by rfl))
theorem get013 : frame.binding "$equalityRight11" = .ok k013.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight11" = k013.value.decl.name from rfl)).trans (binding_by_key frame ks03 rfl k013 (by rfl))
theorem get014 : frame.binding "$shortCircuitLeft12" = .ok k014.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft12" = k014.value.decl.name from rfl)).trans (binding_by_key frame ks03 rfl k014 (by rfl))
theorem get015 : frame.binding "$shortCircuitResult13" = .ok k015.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult13" = k015.value.decl.name from rfl)).trans (binding_by_key frame ks03 rfl k015 (by rfl))
theorem get016 : frame.binding "$equalityLeft14" = .ok k016.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft14" = k016.value.decl.name from rfl)).trans (binding_by_key frame ks03 rfl k016 (by rfl))
theorem get017 : frame.binding "$equalityRight15" = .ok k017.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight15" = k017.value.decl.name from rfl)).trans (binding_by_key frame ks03 rfl k017 (by rfl))
theorem get018 : frame.binding "$equalityLeft16" = .ok k018.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft16" = k018.value.decl.name from rfl)).trans (binding_by_key frame ks03 rfl k018 (by rfl))
theorem get019 : frame.binding "$equalityRight17" = .ok k019.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight17" = k019.value.decl.name from rfl)).trans (binding_by_key frame ks03 rfl k019 (by rfl))
theorem get020 : frame.binding "$shortCircuitLeft18" = .ok k020.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft18" = k020.value.decl.name from rfl)).trans (binding_by_key frame ks03 rfl k020 (by rfl))
theorem get021 : frame.binding "$shortCircuitResult19" = .ok k021.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult19" = k021.value.decl.name from rfl)).trans (binding_by_key frame ks03 rfl k021 (by rfl))
theorem get022 : frame.binding "$equalityLeft20" = .ok k022.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft20" = k022.value.decl.name from rfl)).trans (binding_by_key frame ks03 rfl k022 (by rfl))
theorem get023 : frame.binding "$equalityRight21" = .ok k023.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight21" = k023.value.decl.name from rfl)).trans (binding_by_key frame ks03 rfl k023 (by rfl))
theorem get024 : frame.binding "$equalityLeft22" = .ok k024.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft22" = k024.value.decl.name from rfl)).trans (binding_by_key frame ks03 rfl k024 (by rfl))
theorem get025 : frame.binding "$equalityRight23" = .ok k025.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight23" = k025.value.decl.name from rfl)).trans (binding_by_key frame ks03 rfl k025 (by rfl))
theorem get026 : frame.binding "$shortCircuitLeft24" = .ok k026.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft24" = k026.value.decl.name from rfl)).trans (binding_by_key frame ks03 rfl k026 (by rfl))
theorem get027 : frame.binding "$shortCircuitResult25" = .ok k027.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult25" = k027.value.decl.name from rfl)).trans (binding_by_key frame ks03 rfl k027 (by rfl))
theorem get028 : frame.binding "$equalityLeft26" = .ok k028.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft26" = k028.value.decl.name from rfl)).trans (binding_by_key frame ks03 rfl k028 (by rfl))
theorem get029 : frame.binding "$equalityRight27" = .ok k029.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight27" = k029.value.decl.name from rfl)).trans (binding_by_key frame ks03 rfl k029 (by rfl))
theorem get030 : frame.binding "$matchScrutinee28" = .ok k030.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$matchScrutinee28" = k030.value.decl.name from rfl)).trans (binding_by_key frame ks03 rfl k030 (by rfl))
theorem get031 : frame.binding "$matchResult29" = .ok k031.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$matchResult29" = k031.value.decl.name from rfl)).trans (binding_by_key frame ks03 rfl k031 (by rfl))
end CheckCost.Contract.Frames.F15
