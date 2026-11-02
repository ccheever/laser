import CheckCost.Contract.Frames.F00.Data
set_option maxRecDepth 65536
set_option maxHeartbeats 0
open Validator.Showcase.FragmentV1 LaserFragment CheckCost.Contract
namespace CheckCost.Contract.Frames.F00
theorem names_eq : fn_950.locals.map (·.name) = ks15.map (fun x => x.value.decl.name) := by rfl
theorem locals_valid : fn_950.locals.all (·.ty.valid) = true := by decide +kernel
theorem results_valid : fn_950.results.all Ty.valid = true := by decide +kernel
def nk00 : List Nat := [1743146701863288758895914, 453036352795432993101070754, 24443091956014197836610526494470, 26616462978575212874, 1284423493538, 1284525341097, 1284423493540, 1284525341099]
theorem keys_append00 : ks00.map KeyBinding.nameKey = [] ++ nk00 := by rfl
theorem keys_chunk00 : nk00.Nodup := by decide +kernel
theorem keys_sep00 : ([].all fun a => nk00.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd00 : (ks00.map KeyBinding.nameKey).Nodup := by
  rw [keys_append00]; exact nodup_append_checks [] nk00 (by exact List.nodup_nil) keys_chunk00 keys_sep00
def nk01 : List Nat := [84831549783681401, 370089816826026312166890986, 24443091956014197836610526494477, 400536777341556, 6281543525545230574541137562290020, 1614356686065124257657079097903972569, 7043883131761792356860345365412879587085599015, 465241436969734623378268951040155728168954300557854]
theorem keys_append01 : ks01.map KeyBinding.nameKey = (ks00.map KeyBinding.nameKey) ++ nk01 := by rfl
theorem keys_chunk01 : nk01.Nodup := by decide +kernel
theorem keys_sep01 : ((ks00.map KeyBinding.nameKey).all fun a => nk01.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd01 : (ks01.map KeyBinding.nameKey).Nodup := by
  rw [keys_append01]; exact nodup_append_checks (ks00.map KeyBinding.nameKey) nk01 keys_nd00 keys_chunk01 keys_sep01
def nk02 : List Nat := [330096837839317, 330123012661724, 7043883131761792356860345365412879587085599019, 465241436969734623378268951040155728168954300557858, 330096837839321, 330123012661728, 414878657837218568599618539331819791848, 414867776532086950764889986999425774597]
theorem keys_append02 : ks02.map KeyBinding.nameKey = (ks01.map KeyBinding.nameKey) ++ nk02 := by rfl
theorem keys_chunk02 : nk02.Nodup := by decide +kernel
theorem keys_sep02 : ((ks01.map KeyBinding.nameKey).all fun a => nk02.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd02 : (ks02.map KeyBinding.nameKey).Nodup := by
  rw [keys_append02]; exact nodup_append_checks (ks01.map KeyBinding.nameKey) nk02 keys_nd01 keys_chunk02 keys_sep02
def nk03 : List Nat := [330096837839572, 330096837839573, 330123012661980, 330123012661981, 7043883131761792356860345365412879587085599276, 465241436969734623378268951040155728168954300558115, 330096837839578, 330123012661985]
theorem keys_append03 : ks03.map KeyBinding.nameKey = (ks02.map KeyBinding.nameKey) ++ nk03 := by rfl
theorem keys_chunk03 : nk03.Nodup := by decide +kernel
theorem keys_sep03 : ((ks02.map KeyBinding.nameKey).all fun a => nk03.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd03 : (ks03.map KeyBinding.nameKey).Nodup := by
  rw [keys_append03]; exact nodup_append_checks (ks02.map KeyBinding.nameKey) nk03 keys_nd02 keys_chunk03 keys_sep03
def nk04 : List Nat := [21801708294406119343, 95113082924288762226890982432, 1614356686065124257657072353508533904, 414889668318736934217869328161320948741, 7043883131761792356860345365412879587085599531, 465241436969734623378268951040155728168954300558370, 1614356686065124257657072353508533908, 414889668318736934217869328161320948745]
theorem keys_append04 : ks04.map KeyBinding.nameKey = (ks03.map KeyBinding.nameKey) ++ nk04 := by rfl
theorem keys_chunk04 : nk04.Nodup := by decide +kernel
theorem keys_sep04 : ((ks03.map KeyBinding.nameKey).all fun a => nk04.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd04 : (ks04.map KeyBinding.nameKey).Nodup := by
  rw [keys_append04]; exact nodup_append_checks (ks03.map KeyBinding.nameKey) nk04 keys_nd03 keys_chunk04 keys_sep04
def nk05 : List Nat := [7043883131761792356860345365412879587085599535, 465241436969734623378268951040155728168954300558374, 1614356686065124257657072353508533912, 414889668318736934217869328161320948749, 414878657837218568599618539331819792611, 414867776532086950764889986999425775360, 330096837840088, 330096837840089]
theorem keys_append05 : ks05.map KeyBinding.nameKey = (ks04.map KeyBinding.nameKey) ++ nk05 := by rfl
theorem keys_chunk05 : nk05.Nodup := by decide +kernel
theorem keys_sep05 : ((ks04.map KeyBinding.nameKey).all fun a => nk05.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd05 : (ks05.map KeyBinding.nameKey).Nodup := by
  rw [keys_append05]; exact nodup_append_checks (ks04.map KeyBinding.nameKey) nk05 keys_nd04 keys_chunk05 keys_sep05
def nk06 : List Nat := [330123012662496, 330123012662497, 330096837840092, 330123012662499, 21801708294406119857, 95113082924288762226890982946, 6281874632695648844008905309080124, 398294467688315]
theorem keys_append06 : ks06.map KeyBinding.nameKey = (ks05.map KeyBinding.nameKey) ++ nk06 := by rfl
theorem keys_chunk06 : nk06.Nodup := by decide +kernel
theorem keys_sep06 : ((ks05.map KeyBinding.nameKey).all fun a => nk06.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd06 : (ks06.map KeyBinding.nameKey).Nodup := by
  rw [keys_append06]; exact nodup_append_checks (ks05.map KeyBinding.nameKey) nk06 keys_nd05 keys_chunk06 keys_sep06
def nk07 : List Nat := [330096837840344, 330123012662751, 21801708294406120109, 95113082924288762226890983198, 6281874632695648844008905309080129, 401657932368005, 1614356686065124257657072353508534424, 414889668318736934217869328161320949261]
theorem keys_append07 : ks07.map KeyBinding.nameKey = (ks06.map KeyBinding.nameKey) ++ nk07 := by rfl
theorem keys_chunk07 : nk07.Nodup := by decide +kernel
theorem keys_sep07 : ((ks06.map KeyBinding.nameKey).all fun a => nk07.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd07 : (ks07.map KeyBinding.nameKey).Nodup := by
  rw [keys_append07]; exact nodup_append_checks (ks06.map KeyBinding.nameKey) nk07 keys_nd06 keys_chunk07 keys_sep07
def nk08 : List Nat := [7043883131761792356860345365412879587085600051, 465241436969734623378268951040155728168954300558890, 1614356686065124257657072353508534675, 414889668318736934217869328161320949512, 7043883131761792356860345365412879587085600302, 465241436969734623378268951040155728168954300559141, 1614356686065124257657072353508534679, 414889668318736934217869328161320949516]
theorem keys_append08 : ks08.map KeyBinding.nameKey = (ks07.map KeyBinding.nameKey) ++ nk08 := by rfl
theorem keys_chunk08 : nk08.Nodup := by decide +kernel
theorem keys_sep08 : ((ks07.map KeyBinding.nameKey).all fun a => nk08.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd08 : (ks08.map KeyBinding.nameKey).Nodup := by
  rw [keys_append08]; exact nodup_append_checks (ks07.map KeyBinding.nameKey) nk08 keys_nd07 keys_chunk08 keys_sep08
def nk09 : List Nat := [7043883131761792356860345365412879587085600306, 465241436969734623378268951040155728168954300559145, 1614356686065124257657072353508534683, 414889668318736934217869328161320949520, 7043883131761792356860345365412879587085600557, 465241436969734623378268951040155728168954300559396, 1614356686065124257657072353508534934, 414889668318736934217869328161320949771]
theorem keys_append09 : ks09.map KeyBinding.nameKey = (ks08.map KeyBinding.nameKey) ++ nk09 := by rfl
theorem keys_chunk09 : nk09.Nodup := by decide +kernel
theorem keys_sep09 : ((ks08.map KeyBinding.nameKey).all fun a => nk09.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd09 : (ks09.map KeyBinding.nameKey).Nodup := by
  rw [keys_append09]; exact nodup_append_checks (ks08.map KeyBinding.nameKey) nk09 keys_nd08 keys_chunk09 keys_sep09
def nk10 : List Nat := [7043883131761792356860345365412879587085600561, 465241436969734623378268951040155728168954300559400, 330096837840863, 330123012663270, 7043883131761792356860345365412879587085600565, 465241436969734623378268951040155728168954300559404, 330096837841114, 330123012663521]
theorem keys_append10 : ks10.map KeyBinding.nameKey = (ks09.map KeyBinding.nameKey) ++ nk10 := by rfl
theorem keys_chunk10 : nk10.Nodup := by decide +kernel
theorem keys_sep10 : ((ks09.map KeyBinding.nameKey).all fun a => nk10.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd10 : (ks10.map KeyBinding.nameKey).Nodup := by
  rw [keys_append10]; exact nodup_append_checks (ks09.map KeyBinding.nameKey) nk10 keys_nd09 keys_chunk10 keys_sep10
def nk11 : List Nat := [7043883131761792356860345365412879587085600816, 465241436969734623378268951040155728168954300559655, 1614356686065124257657072353508535193, 414889668318736934217869328161320950030, 7043883131761792356860345365412879587085600820, 465241436969734623378268951040155728168954300559659, 1614356686065124257657072353508535197, 414889668318736934217869328161320950034]
theorem keys_append11 : ks11.map KeyBinding.nameKey = (ks10.map KeyBinding.nameKey) ++ nk11 := by rfl
theorem keys_chunk11 : nk11.Nodup := by decide +kernel
theorem keys_sep11 : ((ks10.map KeyBinding.nameKey).all fun a => nk11.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd11 : (ks11.map KeyBinding.nameKey).Nodup := by
  rw [keys_append11]; exact nodup_append_checks (ks10.map KeyBinding.nameKey) nk11 keys_nd10 keys_chunk11 keys_sep11
def nk12 : List Nat := [7043883131761792356860345365412879587085601071, 465241436969734623378268951040155728168954300559910, 1614356686065124257657072353508535448, 414889668318736934217869328161320950285, 7043883131761792356860345365412879587085601075, 465241436969734623378268951040155728168954300559914, 1614356686065124257657072353508535452, 414889668318736934217869328161320950289]
theorem keys_append12 : ks12.map KeyBinding.nameKey = (ks11.map KeyBinding.nameKey) ++ nk12 := by rfl
theorem keys_chunk12 : nk12.Nodup := by decide +kernel
theorem keys_sep12 : ((ks11.map KeyBinding.nameKey).all fun a => nk12.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd12 : (ks12.map KeyBinding.nameKey).Nodup := by
  rw [keys_append12]; exact nodup_append_checks (ks11.map KeyBinding.nameKey) nk12 keys_nd11 keys_chunk12 keys_sep12
def nk13 : List Nat := [7043883131761792356860345365412879587085601079, 465241436969734623378268951040155728168954300559918, 414889668318736934217867594851693081279, 106626644757915392093992417337459483694132, 1810277964862780635713108758911110053880998946906, 119567049301221798208215120417320022139421255243368273, 414889668318736934217867594851693081283, 106626644757915392093992417337459483694136]
theorem keys_append13 : ks13.map KeyBinding.nameKey = (ks12.map KeyBinding.nameKey) ++ nk13 := by rfl
theorem keys_chunk13 : nk13.Nodup := by decide +kernel
theorem keys_sep13 : ((ks12.map KeyBinding.nameKey).all fun a => nk13.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd13 : (ks13.map KeyBinding.nameKey).Nodup := by
  rw [keys_append13]; exact nodup_append_checks (ks12.map KeyBinding.nameKey) nk13 keys_nd12 keys_chunk13 keys_sep13
def nk14 : List Nat := [1810277964862780635713108758911110053880998946910, 119567049301221798208215120417320022139421255243368277, 414889668318736934217867594851693081287, 106626644757915392093992417337459483694140, 1810277964862780635713108758911110053880998947161, 119567049301221798208215120417320022139421255243368528, 414889668318736934217867594851693081538, 106626644757915392093992417337459483694391]
theorem keys_append14 : ks14.map KeyBinding.nameKey = (ks13.map KeyBinding.nameKey) ++ nk14 := by rfl
theorem keys_chunk14 : nk14.Nodup := by decide +kernel
theorem keys_sep14 : ((ks13.map KeyBinding.nameKey).all fun a => nk14.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd14 : (ks14.map KeyBinding.nameKey).Nodup := by
  rw [keys_append14]; exact nodup_append_checks (ks13.map KeyBinding.nameKey) nk14 keys_nd13 keys_chunk14 keys_sep14
def nk15 : List Nat := [1810277964862780635713108758911110053880998947165, 119567049301221798208215120417320022139421255243368532, 414889668318736934217867594851693081542, 106626644757915392093992417337459483694395, 106623815064165172130101964608277686503194, 106621018568746346346576726658852424069431]
theorem keys_append15 : ks15.map KeyBinding.nameKey = (ks14.map KeyBinding.nameKey) ++ nk15 := by rfl
theorem keys_chunk15 : nk15.Nodup := by decide +kernel
theorem keys_sep15 : ((ks14.map KeyBinding.nameKey).all fun a => nk15.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd15 : (ks15.map KeyBinding.nameKey).Nodup := by
  rw [keys_append15]; exact nodup_append_checks (ks14.map KeyBinding.nameKey) nk15 keys_nd14 keys_chunk15 keys_sep15
theorem keys_nodup : (ks15.map KeyBinding.nameKey).Nodup := keys_nd15
theorem names_distinct : distinct (fn_950.locals.map (·.name)) = true := names_distinct_keyed _ _ names_eq keys_nodup
def frame : Frame := frameOf program fn_950 (ks15.map KeyBinding.value)
theorem frame_eq : staticFrame program fn_950 = .ok frame :=
  staticFrame_eq_of program fn_950 (ks15.map KeyBinding.value) names_distinct locals_valid results_valid bindings_eq
theorem lookup : program.function "trimmed_end" = .ok fn_950 := by rfl
theorem preflight_ok : preflight program fn_950 frame = .ok () := by decide +kernel
theorem dag_ok : dagPart program fn_950 = .ok () := by decide +kernel
theorem get000 : frame.binding "begin@4967" = .ok k000.value :=
  (congrArg (fun name : Name => frame.binding name) (show "begin@4967" = k000.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k000 (by rfl))
theorem get001 : frame.binding "finish@4980" = .ok k001.value :=
  (congrArg (fun name : Name => frame.binding name) (show "finish@4980" = k001.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k001 (by rfl))
theorem get002 : frame.binding "$initializer0" = .ok k002.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$initializer0" = k002.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k002 (by rfl))
theorem get003 : frame.binding "end@5014" = .ok k003.value :=
  (congrArg (fun name : Name => frame.binding name) (show "end@5014" = k003.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k003 (by rfl))
theorem get004 : frame.binding "$lhs1" = .ok k004.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs1" = k004.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k004 (by rfl))
theorem get005 : frame.binding "$rhs2" = .ok k005.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs2" = k005.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k005 (by rfl))
theorem get006 : frame.binding "$lhs3" = .ok k006.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs3" = k006.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k006 (by rfl))
theorem get007 : frame.binding "$rhs4" = .ok k007.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs4" = k007.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k007 (by rfl))
theorem get008 : frame.binding "$index5" = .ok k008.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index5" = k008.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k008 (by rfl))
theorem get009 : frame.binding "$loadField6" = .ok k009.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField6" = k009.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k009 (by rfl))
theorem get010 : frame.binding "$initializer7" = .ok k010.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$initializer7" = k010.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k010 (by rfl))
theorem get011 : frame.binding "c@5140" = .ok k011.value :=
  (congrArg (fun name : Name => frame.binding name) (show "c@5140" = k011.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k011 (by rfl))
theorem get012 : frame.binding "$equalityLeft8" = .ok k012.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft8" = k012.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k012 (by rfl))
theorem get013 : frame.binding "$equalityRight9" = .ok k013.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight9" = k013.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k013 (by rfl))
theorem get014 : frame.binding "$shortCircuitLeft10" = .ok k014.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft10" = k014.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k014 (by rfl))
theorem get015 : frame.binding "$shortCircuitResult11" = .ok k015.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult11" = k015.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k015 (by rfl))
theorem get016 : frame.binding "$lhs12" = .ok k016.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs12" = k016.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k016 (by rfl))
theorem get017 : frame.binding "$rhs13" = .ok k017.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs13" = k017.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k017 (by rfl))
theorem get018 : frame.binding "$shortCircuitLeft14" = .ok k018.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft14" = k018.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k018 (by rfl))
theorem get019 : frame.binding "$shortCircuitResult15" = .ok k019.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult15" = k019.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k019 (by rfl))
theorem get020 : frame.binding "$lhs16" = .ok k020.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs16" = k020.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k020 (by rfl))
theorem get021 : frame.binding "$rhs17" = .ok k021.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs17" = k021.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k021 (by rfl))
theorem get022 : frame.binding "$compoundPlace18" = .ok k022.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$compoundPlace18" = k022.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k022 (by rfl))
theorem get023 : frame.binding "$assignmentRhs19" = .ok k023.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs19" = k023.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k023 (by rfl))
theorem get024 : frame.binding "$lhs20" = .ok k024.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs20" = k024.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k024 (by rfl))
theorem get025 : frame.binding "$lhs21" = .ok k025.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs21" = k025.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k025 (by rfl))
theorem get026 : frame.binding "$rhs22" = .ok k026.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs22" = k026.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k026 (by rfl))
theorem get027 : frame.binding "$rhs23" = .ok k027.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs23" = k027.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k027 (by rfl))
theorem get028 : frame.binding "$shortCircuitLeft24" = .ok k028.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft24" = k028.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k028 (by rfl))
theorem get029 : frame.binding "$shortCircuitResult25" = .ok k029.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult25" = k029.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k029 (by rfl))
theorem get030 : frame.binding "$lhs26" = .ok k030.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs26" = k030.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k030 (by rfl))
theorem get031 : frame.binding "$rhs27" = .ok k031.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs27" = k031.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k031 (by rfl))
theorem get032 : frame.binding "$index28" = .ok k032.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index28" = k032.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k032 (by rfl))
theorem get033 : frame.binding "$loadField29" = .ok k033.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField29" = k033.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k033 (by rfl))
theorem get034 : frame.binding "$equalityLeft30" = .ok k034.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft30" = k034.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k034 (by rfl))
theorem get035 : frame.binding "$equalityRight31" = .ok k035.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight31" = k035.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k035 (by rfl))
theorem get036 : frame.binding "$shortCircuitLeft32" = .ok k036.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft32" = k036.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k036 (by rfl))
theorem get037 : frame.binding "$shortCircuitResult33" = .ok k037.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult33" = k037.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k037 (by rfl))
theorem get038 : frame.binding "$equalityLeft34" = .ok k038.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft34" = k038.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k038 (by rfl))
theorem get039 : frame.binding "$equalityRight35" = .ok k039.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight35" = k039.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k039 (by rfl))
theorem get040 : frame.binding "$shortCircuitLeft36" = .ok k040.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft36" = k040.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k040 (by rfl))
theorem get041 : frame.binding "$shortCircuitResult37" = .ok k041.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult37" = k041.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k041 (by rfl))
theorem get042 : frame.binding "$equalityLeft38" = .ok k042.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft38" = k042.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k042 (by rfl))
theorem get043 : frame.binding "$equalityRight39" = .ok k043.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight39" = k043.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k043 (by rfl))
theorem get044 : frame.binding "$compoundPlace40" = .ok k044.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$compoundPlace40" = k044.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k044 (by rfl))
theorem get045 : frame.binding "$assignmentRhs41" = .ok k045.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs41" = k045.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k045 (by rfl))
theorem get046 : frame.binding "$lhs42" = .ok k046.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs42" = k046.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k046 (by rfl))
theorem get047 : frame.binding "$lhs43" = .ok k047.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs43" = k047.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k047 (by rfl))
theorem get048 : frame.binding "$rhs44" = .ok k048.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs44" = k048.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k048 (by rfl))
theorem get049 : frame.binding "$rhs45" = .ok k049.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs45" = k049.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k049 (by rfl))
theorem get050 : frame.binding "$lhs46" = .ok k050.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs46" = k050.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k050 (by rfl))
theorem get051 : frame.binding "$rhs47" = .ok k051.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs47" = k051.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k051 (by rfl))
theorem get052 : frame.binding "$index48" = .ok k052.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index48" = k052.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k052 (by rfl))
theorem get053 : frame.binding "$loadField49" = .ok k053.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField49" = k053.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k053 (by rfl))
theorem get054 : frame.binding "$initializer50" = .ok k054.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$initializer50" = k054.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k054 (by rfl))
theorem get055 : frame.binding "a@5374" = .ok k055.value :=
  (congrArg (fun name : Name => frame.binding name) (show "a@5374" = k055.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k055 (by rfl))
theorem get056 : frame.binding "$lhs51" = .ok k056.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs51" = k056.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k056 (by rfl))
theorem get057 : frame.binding "$rhs52" = .ok k057.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs52" = k057.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k057 (by rfl))
theorem get058 : frame.binding "$index53" = .ok k058.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index53" = k058.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k058 (by rfl))
theorem get059 : frame.binding "$loadField54" = .ok k059.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField54" = k059.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k059 (by rfl))
theorem get060 : frame.binding "$initializer55" = .ok k060.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$initializer55" = k060.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k060 (by rfl))
theorem get061 : frame.binding "d@5399" = .ok k061.value :=
  (congrArg (fun name : Name => frame.binding name) (show "d@5399" = k061.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k061 (by rfl))
theorem get062 : frame.binding "$equalityLeft56" = .ok k062.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft56" = k062.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k062 (by rfl))
theorem get063 : frame.binding "$equalityRight57" = .ok k063.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight57" = k063.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k063 (by rfl))
theorem get064 : frame.binding "$shortCircuitLeft58" = .ok k064.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft58" = k064.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k064 (by rfl))
theorem get065 : frame.binding "$shortCircuitResult59" = .ok k065.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult59" = k065.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k065 (by rfl))
theorem get066 : frame.binding "$equalityLeft60" = .ok k066.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft60" = k066.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k066 (by rfl))
theorem get067 : frame.binding "$equalityRight61" = .ok k067.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight61" = k067.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k067 (by rfl))
theorem get068 : frame.binding "$shortCircuitLeft62" = .ok k068.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft62" = k068.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k068 (by rfl))
theorem get069 : frame.binding "$shortCircuitResult63" = .ok k069.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult63" = k069.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k069 (by rfl))
theorem get070 : frame.binding "$equalityLeft64" = .ok k070.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft64" = k070.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k070 (by rfl))
theorem get071 : frame.binding "$equalityRight65" = .ok k071.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight65" = k071.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k071 (by rfl))
theorem get072 : frame.binding "$shortCircuitLeft66" = .ok k072.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft66" = k072.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k072 (by rfl))
theorem get073 : frame.binding "$shortCircuitResult67" = .ok k073.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult67" = k073.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k073 (by rfl))
theorem get074 : frame.binding "$equalityLeft68" = .ok k074.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft68" = k074.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k074 (by rfl))
theorem get075 : frame.binding "$equalityRight69" = .ok k075.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight69" = k075.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k075 (by rfl))
theorem get076 : frame.binding "$shortCircuitLeft70" = .ok k076.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft70" = k076.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k076 (by rfl))
theorem get077 : frame.binding "$shortCircuitResult71" = .ok k077.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult71" = k077.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k077 (by rfl))
theorem get078 : frame.binding "$equalityLeft72" = .ok k078.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft72" = k078.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k078 (by rfl))
theorem get079 : frame.binding "$equalityRight73" = .ok k079.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight73" = k079.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k079 (by rfl))
theorem get080 : frame.binding "$shortCircuitLeft74" = .ok k080.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft74" = k080.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k080 (by rfl))
theorem get081 : frame.binding "$shortCircuitResult75" = .ok k081.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult75" = k081.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k081 (by rfl))
theorem get082 : frame.binding "$lhs76" = .ok k082.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs76" = k082.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k082 (by rfl))
theorem get083 : frame.binding "$rhs77" = .ok k083.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs77" = k083.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k083 (by rfl))
theorem get084 : frame.binding "$shortCircuitLeft78" = .ok k084.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft78" = k084.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k084 (by rfl))
theorem get085 : frame.binding "$shortCircuitResult79" = .ok k085.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult79" = k085.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k085 (by rfl))
theorem get086 : frame.binding "$lhs80" = .ok k086.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs80" = k086.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k086 (by rfl))
theorem get087 : frame.binding "$rhs81" = .ok k087.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs81" = k087.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k087 (by rfl))
theorem get088 : frame.binding "$shortCircuitLeft82" = .ok k088.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft82" = k088.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k088 (by rfl))
theorem get089 : frame.binding "$shortCircuitResult83" = .ok k089.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult83" = k089.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k089 (by rfl))
theorem get090 : frame.binding "$equalityLeft84" = .ok k090.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft84" = k090.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k090 (by rfl))
theorem get091 : frame.binding "$equalityRight85" = .ok k091.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight85" = k091.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k091 (by rfl))
theorem get092 : frame.binding "$shortCircuitLeft86" = .ok k092.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft86" = k092.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k092 (by rfl))
theorem get093 : frame.binding "$shortCircuitResult87" = .ok k093.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult87" = k093.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k093 (by rfl))
theorem get094 : frame.binding "$equalityLeft88" = .ok k094.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft88" = k094.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k094 (by rfl))
theorem get095 : frame.binding "$equalityRight89" = .ok k095.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight89" = k095.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k095 (by rfl))
theorem get096 : frame.binding "$shortCircuitLeft90" = .ok k096.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft90" = k096.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k096 (by rfl))
theorem get097 : frame.binding "$shortCircuitResult91" = .ok k097.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult91" = k097.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k097 (by rfl))
theorem get098 : frame.binding "$equalityLeft92" = .ok k098.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft92" = k098.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k098 (by rfl))
theorem get099 : frame.binding "$equalityRight93" = .ok k099.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight93" = k099.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k099 (by rfl))
theorem get100 : frame.binding "$shortCircuitLeft94" = .ok k100.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft94" = k100.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k100 (by rfl))
theorem get101 : frame.binding "$shortCircuitResult95" = .ok k101.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult95" = k101.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k101 (by rfl))
theorem get102 : frame.binding "$equalityLeft96" = .ok k102.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft96" = k102.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k102 (by rfl))
theorem get103 : frame.binding "$equalityRight97" = .ok k103.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight97" = k103.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k103 (by rfl))
theorem get104 : frame.binding "$shortCircuitLeft98" = .ok k104.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft98" = k104.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k104 (by rfl))
theorem get105 : frame.binding "$shortCircuitResult99" = .ok k105.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult99" = k105.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k105 (by rfl))
theorem get106 : frame.binding "$equalityLeft100" = .ok k106.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft100" = k106.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k106 (by rfl))
theorem get107 : frame.binding "$equalityRight101" = .ok k107.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight101" = k107.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k107 (by rfl))
theorem get108 : frame.binding "$shortCircuitLeft102" = .ok k108.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft102" = k108.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k108 (by rfl))
theorem get109 : frame.binding "$shortCircuitResult103" = .ok k109.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult103" = k109.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k109 (by rfl))
theorem get110 : frame.binding "$equalityLeft104" = .ok k110.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft104" = k110.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k110 (by rfl))
theorem get111 : frame.binding "$equalityRight105" = .ok k111.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight105" = k111.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k111 (by rfl))
theorem get112 : frame.binding "$shortCircuitLeft106" = .ok k112.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft106" = k112.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k112 (by rfl))
theorem get113 : frame.binding "$shortCircuitResult107" = .ok k113.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult107" = k113.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k113 (by rfl))
theorem get114 : frame.binding "$equalityLeft108" = .ok k114.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft108" = k114.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k114 (by rfl))
theorem get115 : frame.binding "$equalityRight109" = .ok k115.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight109" = k115.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k115 (by rfl))
theorem get116 : frame.binding "$shortCircuitLeft110" = .ok k116.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft110" = k116.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k116 (by rfl))
theorem get117 : frame.binding "$shortCircuitResult111" = .ok k117.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult111" = k117.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k117 (by rfl))
theorem get118 : frame.binding "$equalityLeft112" = .ok k118.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft112" = k118.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k118 (by rfl))
theorem get119 : frame.binding "$equalityRight113" = .ok k119.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight113" = k119.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k119 (by rfl))
theorem get120 : frame.binding "$shortCircuitLeft114" = .ok k120.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft114" = k120.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k120 (by rfl))
theorem get121 : frame.binding "$shortCircuitResult115" = .ok k121.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult115" = k121.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k121 (by rfl))
theorem get122 : frame.binding "$equalityLeft116" = .ok k122.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft116" = k122.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k122 (by rfl))
theorem get123 : frame.binding "$equalityRight117" = .ok k123.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight117" = k123.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k123 (by rfl))
theorem get124 : frame.binding "$compoundPlace118" = .ok k124.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$compoundPlace118" = k124.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k124 (by rfl))
theorem get125 : frame.binding "$assignmentRhs119" = .ok k125.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs119" = k125.value.decl.name from rfl)).trans (binding_by_key frame ks15 rfl k125 (by rfl))
end CheckCost.Contract.Frames.F00
