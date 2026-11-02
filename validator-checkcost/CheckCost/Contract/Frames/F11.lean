import CheckCost.Contract.Frames.F11.Data
set_option maxRecDepth 65536
set_option maxHeartbeats 0
open Validator.Showcase.FragmentV1 LaserFragment CheckCost.Contract
namespace CheckCost.Contract.Frames.F11
theorem names_eq : fn_938.locals.map (·.name) = ks16.map (fun x => x.value.decl.name) := by rfl
theorem locals_valid : fn_938.locals.all (·.ty.valid) = true := by decide +kernel
theorem results_valid : fn_938.results.all Ty.valid = true := by decide +kernel
def nk00 : List Nat := [1743146701863288758830633, 26616462978558832468, 24443091956014197836610526494470, 8694035244641019641883857465726748718069168381, 24443091956014197836610526494471, 1860531639022009814935892, 24443091956014197836610526494472, 526244396218749443902330253736539546027]
theorem keys_append00 : ks00.map KeyBinding.nameKey = [] ++ nk00 := by rfl
theorem keys_chunk00 : nk00.Nodup := by decide +kernel
theorem keys_sep00 : ([].all fun a => nk00.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd00 : (ks00.map KeyBinding.nameKey).Nodup := by
  rw [keys_append00]; exact nodup_append_checks [] nk00 (by exact List.nodup_nil) keys_chunk00 keys_sep00
def nk01 : List Nat := [24443091956014197836610526494473, 29925489109535361354739932906356, 24443091956014197836610526494474, 1960034897367308837686142963711976539, 24443091956014197836610526494475, 27431330687552866158, 1284423493543, 1284525341102]
theorem keys_append01 : ks01.map KeyBinding.nameKey = (ks00.map KeyBinding.nameKey) ++ nk01 := by rfl
theorem keys_chunk01 : nk01.Nodup := by decide +kernel
theorem keys_sep01 : ((ks00.map KeyBinding.nameKey).all fun a => nk01.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd01 : (ks01.map KeyBinding.nameKey).Nodup := by
  rw [keys_append01]; exact nodup_append_checks (ks00.map KeyBinding.nameKey) nk01 keys_nd00 keys_chunk01 keys_sep01
def nk02 : List Nat := [27408105571057557808795118153357508120955645, 1810277964862780635713108758911111782758577044980, 21801708294406119078, 95113082924288762226890982167, 1614356686065124257657072353508533392, 414889668318736934217869328161320948229, 7043883131761792356860345365412879587085599019, 465241436969734623378268951040155728168954300557858]
theorem keys_append02 : ks02.map KeyBinding.nameKey = (ks01.map KeyBinding.nameKey) ++ nk02 := by rfl
theorem keys_chunk02 : nk02.Nodup := by decide +kernel
theorem keys_sep02 : ((ks01.map KeyBinding.nameKey).all fun a => nk02.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd02 : (ks02.map KeyBinding.nameKey).Nodup := by
  rw [keys_append02]; exact nodup_append_checks (ks01.map KeyBinding.nameKey) nk02 keys_nd01 keys_chunk02 keys_sep02
def nk03 : List Nat := [21801708294406119084, 95113082924288762226890982173, 1614356686065124257657072353508533398, 414889668318736934217869328161320948235, 21801708294406119335, 95113082924288762226890982424, 6281874632695648844008905309079355, 401657932300155]
theorem keys_append03 : ks03.map KeyBinding.nameKey = (ks02.map KeyBinding.nameKey) ++ nk03 := by rfl
theorem keys_chunk03 : nk03.Nodup := by decide +kernel
theorem keys_sep03 : ((ks02.map KeyBinding.nameKey).all fun a => nk03.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd03 : (ks03.map KeyBinding.nameKey).Nodup := by
  rw [keys_append03]; exact nodup_append_checks (ks02.map KeyBinding.nameKey) nk03 keys_nd02 keys_chunk03 keys_sep03
def nk04 : List Nat := [414878657837218568599618539331819792100, 414867776532086950764889986999425774849, 1614356686065124257657072353508533652, 414889668318736934217869328161320948489, 414867776532086950764889986999425774852, 414878657837218568599618539331819792105, 414867776532086950764889986999425774854, 1614356686065124257657072353508533904]
theorem keys_append04 : ks04.map KeyBinding.nameKey = (ks03.map KeyBinding.nameKey) ++ nk04 := by rfl
theorem keys_chunk04 : nk04.Nodup := by decide +kernel
theorem keys_sep04 : ((ks03.map KeyBinding.nameKey).all fun a => nk04.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd04 : (ks04.map KeyBinding.nameKey).Nodup := by
  rw [keys_append04]; exact nodup_append_checks (ks03.map KeyBinding.nameKey) nk04 keys_nd03 keys_chunk04 keys_sep04
def nk05 : List Nat := [414889668318736934217869328161320948741, 7043883131761792356860345365412879587085599531, 465241436969734623378268951040155728168954300558370, 1614356686065124257657072353508533908, 414889668318736934217869328161320948745, 414878657837218568599618539331819792360, 414867776532086950764889986999425775109, 1614356686065124257657072353508533912]
theorem keys_append05 : ks05.map KeyBinding.nameKey = (ks04.map KeyBinding.nameKey) ++ nk05 := by rfl
theorem keys_chunk05 : nk05.Nodup := by decide +kernel
theorem keys_sep05 : ((ks04.map KeyBinding.nameKey).all fun a => nk05.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd05 : (ks05.map KeyBinding.nameKey).Nodup := by
  rw [keys_append05]; exact nodup_append_checks (ks04.map KeyBinding.nameKey) nk05 keys_nd04 keys_chunk05 keys_sep05
def nk06 : List Nat := [414889668318736934217869328161320948749, 1614312681076809047063739452052891511, 24441137353735740853503286531506, 6281874632695648844008905309079869, 419596410722445, 330096837840089, 330123012662496, 414867776532086950764889986999425775364]
theorem keys_append06 : ks06.map KeyBinding.nameKey = (ks05.map KeyBinding.nameKey) ++ nk06 := by rfl
theorem keys_chunk06 : nk06.Nodup := by decide +kernel
theorem keys_sep06 : ((ks05.map KeyBinding.nameKey).all fun a => nk06.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd06 : (ks06.map KeyBinding.nameKey).Nodup := by
  rw [keys_append06]; exact nodup_append_checks (ks05.map KeyBinding.nameKey) nk06 keys_nd05 keys_chunk06 keys_sep06
def nk07 : List Nat := [330096837840092, 330123012662499, 414867776532086950764889986999425775367, 414878657837218568599618539331819792620, 414867776532086950764889986999425775616, 1614356686065124257657072353508534419, 414889668318736934217869328161320949256, 6281874632695648844008905309080127]
theorem keys_append07 : ks07.map KeyBinding.nameKey = (ks06.map KeyBinding.nameKey) ++ nk07 := by rfl
theorem keys_chunk07 : nk07.Nodup := by decide +kernel
theorem keys_sep07 : ((ks06.map KeyBinding.nameKey).all fun a => nk07.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd07 : (ks07.map KeyBinding.nameKey).Nodup := by
  rw [keys_append07]; exact nodup_append_checks (ks06.map KeyBinding.nameKey) nk07 keys_nd06 keys_chunk07 keys_sep07
def nk08 : List Nat := [29844423479041737591300033337745, 330096837840347, 330123012662754, 414878657837218568599618539331819792874, 414867776532086950764889986999425775623, 21801708294406120114, 95113082924288762226890983203, 1614356686065124257657072353508534675]
theorem keys_append08 : ks08.map KeyBinding.nameKey = (ks07.map KeyBinding.nameKey) ++ nk08 := by rfl
theorem keys_chunk08 : nk08.Nodup := by decide +kernel
theorem keys_sep08 : ((ks07.map KeyBinding.nameKey).all fun a => nk08.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd08 : (ks08.map KeyBinding.nameKey).Nodup := by
  rw [keys_append08]; exact nodup_append_checks (ks07.map KeyBinding.nameKey) nk08 keys_nd07 keys_chunk08 keys_sep08
def nk09 : List Nat := [414889668318736934217869328161320949512, 6281874632695648844008905309080383, 30585479602554592033112069884533, 21801708294406120366, 95113082924288762226890983455, 1614356686065124257657072353508534680, 414889668318736934217869328161320949517, 7043883131761792356860345365412879587085600307]
theorem keys_append09 : ks09.map KeyBinding.nameKey = (ks08.map KeyBinding.nameKey) ++ nk09 := by rfl
theorem keys_chunk09 : nk09.Nodup := by decide +kernel
theorem keys_sep09 : ((ks08.map KeyBinding.nameKey).all fun a => nk09.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd09 : (ks09.map KeyBinding.nameKey).Nodup := by
  rw [keys_append09]; exact nodup_append_checks (ks08.map KeyBinding.nameKey) nk09 keys_nd08 keys_chunk09 keys_sep09
def nk10 : List Nat := [465241436969734623378268951040155728168954300559146, 21801708294406120372, 95113082924288762226890983708, 1614356686065124257657072353508534933, 414889668318736934217869328161320949770, 414878657837218568599618539331819793385, 414867776532086950764889986999425776134, 330096837840862]
theorem keys_append10 : ks10.map KeyBinding.nameKey = (ks09.map KeyBinding.nameKey) ++ nk10 := by rfl
theorem keys_chunk10 : nk10.Nodup := by decide +kernel
theorem keys_sep10 : ((ks09.map KeyBinding.nameKey).all fun a => nk10.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd10 : (ks10.map KeyBinding.nameKey).Nodup := by
  rw [keys_append10]; exact nodup_append_checks (ks09.map KeyBinding.nameKey) nk10 keys_nd09 keys_chunk10 keys_sep10
def nk11 : List Nat := [330123012663269, 330096837840864, 330123012663271, 330096837840866, 330123012663520, 330096837841115, 21801708294406120879, 95113082924288762226890983968]
theorem keys_append11 : ks11.map KeyBinding.nameKey = (ks10.map KeyBinding.nameKey) ++ nk11 := by rfl
theorem keys_chunk11 : nk11.Nodup := by decide +kernel
theorem keys_sep11 : ((ks10.map KeyBinding.nameKey).all fun a => nk11.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd11 : (ks11.map KeyBinding.nameKey).Nodup := by
  rw [keys_append11]; exact nodup_append_checks (ks10.map KeyBinding.nameKey) nk11 keys_nd10 keys_chunk11 keys_sep11
def nk12 : List Nat := [330096837841118, 330123012663525, 1439865885922788849849186, 330123012663527, 414867776532086950764889986999425776395, 414878657837218568599618539331819793648, 414867776532086950764889986999425776644, 5603406697435080037356]
theorem keys_append12 : ks12.map KeyBinding.nameKey = (ks11.map KeyBinding.nameKey) ++ nk12 := by rfl
theorem keys_chunk12 : nk12.Nodup := by decide +kernel
theorem keys_sep12 : ((ks11.map KeyBinding.nameKey).all fun a => nk12.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd12 : (ks12.map KeyBinding.nameKey).Nodup := by
  rw [keys_append12]; exact nodup_append_checks (ks11.map KeyBinding.nameKey) nk12 keys_nd11 keys_chunk12 keys_sep12
def nk13 : List Nat := [414867776532086950764889986999425776646, 330096837841374, 330123012663781, 330096837841376, 330123012663783, 6281874632695648844008905309081159, 1806976948952409679413047, 1614356686065124257657072353508535454]
theorem keys_append13 : ks13.map KeyBinding.nameKey = (ks12.map KeyBinding.nameKey) ++ nk13 := by rfl
theorem keys_chunk13 : nk13.Nodup := by decide +kernel
theorem keys_sep13 : ((ks12.map KeyBinding.nameKey).all fun a => nk13.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd13 : (ks13.map KeyBinding.nameKey).Nodup := by
  rw [keys_append13]; exact nodup_append_checks (ks12.map KeyBinding.nameKey) nk13 keys_nd12 keys_chunk13 keys_sep13
def nk14 : List Nat := [414889668318736934217869328161320950291, 84834887324704004, 84841614254062347, 414889668318736934217867594851693081281, 106626644757915392093992417337459483694134, 1810277964862780635713108758911110053880998946908, 119567049301221798208215120417320022139421255243368275, 84834887324704010]
theorem keys_append14 : ks14.map KeyBinding.nameKey = (ks13.map KeyBinding.nameKey) ++ nk14 := by rfl
theorem keys_chunk14 : nk14.Nodup := by decide +kernel
theorem keys_sep14 : ((ks13.map KeyBinding.nameKey).all fun a => nk14.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd14 : (ks14.map KeyBinding.nameKey).Nodup := by
  rw [keys_append14]; exact nodup_append_checks (ks13.map KeyBinding.nameKey) nk14 keys_nd13 keys_chunk14 keys_sep14
def nk15 : List Nat := [84841614254062353, 84834887324704012, 84841614254062355, 414878359036739925095381039177592920486, 6281372299910085399350344638398945, 414889668318736934217867594851693081538, 106626644757915392093992417337459483694391, 106623815064165172130101964608277686503190]
theorem keys_append15 : ks15.map KeyBinding.nameKey = (ks14.map KeyBinding.nameKey) ++ nk15 := by rfl
theorem keys_chunk15 : nk15.Nodup := by decide +kernel
theorem keys_sep15 : ((ks14.map KeyBinding.nameKey).all fun a => nk15.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd15 : (ks15.map KeyBinding.nameKey).Nodup := by
  rw [keys_append15]; exact nodup_append_checks (ks14.map KeyBinding.nameKey) nk15 keys_nd14 keys_chunk15 keys_sep15
def nk16 : List Nat := [106621018568746346346576726658852424069427, 84834887324704267, 84841614254062610]
theorem keys_append16 : ks16.map KeyBinding.nameKey = (ks15.map KeyBinding.nameKey) ++ nk16 := by rfl
theorem keys_chunk16 : nk16.Nodup := by decide +kernel
theorem keys_sep16 : ((ks15.map KeyBinding.nameKey).all fun a => nk16.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd16 : (ks16.map KeyBinding.nameKey).Nodup := by
  rw [keys_append16]; exact nodup_append_checks (ks15.map KeyBinding.nameKey) nk16 keys_nd15 keys_chunk16 keys_sep16
theorem keys_nodup : (ks16.map KeyBinding.nameKey).Nodup := keys_nd16
theorem names_distinct : distinct (fn_938.locals.map (·.name)) = true := names_distinct_keyed _ _ names_eq keys_nodup
def frame : Frame := frameOf program fn_938 (ks16.map KeyBinding.value)
theorem frame_eq : staticFrame program fn_938 = .ok frame :=
  staticFrame_eq_of program fn_938 (ks16.map KeyBinding.value) names_distinct locals_valid results_valid bindings_eq
theorem lookup : program.function "number_overflows" = .ok fn_938 := by rfl
theorem preflight_ok : preflight program fn_938 frame = .ok () := by decide +kernel
theorem dag_ok : dagPart program fn_938 = .ok () := by decide +kernel
theorem get000 : frame.binding "begin@4894" = .ok k000.value :=
  (congrArg (fun name : Name => frame.binding name) (show "begin@4894" = k000.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k000 (by rfl))
theorem get001 : frame.binding "end@4907" = .ok k001.value :=
  (congrArg (fun name : Name => frame.binding name) (show "end@4907" = k001.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k001 (by rfl))
theorem get002 : frame.binding "$initializer0" = .ok k002.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$initializer0" = k002.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k002 (by rfl))
theorem get003 : frame.binding "integer_digits@4947" = .ok k003.value :=
  (congrArg (fun name : Name => frame.binding name) (show "integer_digits@4947" = k003.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k003 (by rfl))
theorem get004 : frame.binding "$initializer1" = .ok k004.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$initializer1" = k004.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k004 (by rfl))
theorem get005 : frame.binding "zeros@4981" = .ok k005.value :=
  (congrArg (fun name : Name => frame.binding name) (show "zeros@4981" = k005.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k005 (by rfl))
theorem get006 : frame.binding "$initializer2" = .ok k006.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$initializer2" = k006.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k006 (by rfl))
theorem get007 : frame.binding "significant@5006" = .ok k007.value :=
  (congrArg (fun name : Name => frame.binding name) (show "significant@5006" = k007.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k007 (by rfl))
theorem get008 : frame.binding "$initializer3" = .ok k008.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$initializer3" = k008.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k008 (by rfl))
theorem get009 : frame.binding "fraction@5038" = .ok k009.value :=
  (congrArg (fun name : Name => frame.binding name) (show "fraction@5038" = k009.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k009 (by rfl))
theorem get010 : frame.binding "$initializer4" = .ok k010.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$initializer4" = k010.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k010 (by rfl))
theorem get011 : frame.binding "comparison@5065" = .ok k011.value :=
  (congrArg (fun name : Name => frame.binding name) (show "comparison@5065" = k011.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k011 (by rfl))
theorem get012 : frame.binding "$initializer5" = .ok k012.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$initializer5" = k012.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k012 (by rfl))
theorem get013 : frame.binding "pos@5095" = .ok k013.value :=
  (congrArg (fun name : Name => frame.binding name) (show "pos@5095" = k013.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k013 (by rfl))
theorem get014 : frame.binding "$lhs6" = .ok k014.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs6" = k014.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k014 (by rfl))
theorem get015 : frame.binding "$rhs7" = .ok k015.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs7" = k015.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k015 (by rfl))
theorem get016 : frame.binding "$shortCircuitLeft8" = .ok k016.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft8" = k016.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k016 (by rfl))
theorem get017 : frame.binding "$shortCircuitResult9" = .ok k017.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult9" = k017.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k017 (by rfl))
theorem get018 : frame.binding "$index10" = .ok k018.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index10" = k018.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k018 (by rfl))
theorem get019 : frame.binding "$loadField11" = .ok k019.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField11" = k019.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k019 (by rfl))
theorem get020 : frame.binding "$equalityLeft12" = .ok k020.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft12" = k020.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k020 (by rfl))
theorem get021 : frame.binding "$equalityRight13" = .ok k021.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight13" = k021.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k021 (by rfl))
theorem get022 : frame.binding "$shortCircuitLeft14" = .ok k022.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft14" = k022.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k022 (by rfl))
theorem get023 : frame.binding "$shortCircuitResult15" = .ok k023.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult15" = k023.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k023 (by rfl))
theorem get024 : frame.binding "$index16" = .ok k024.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index16" = k024.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k024 (by rfl))
theorem get025 : frame.binding "$loadField17" = .ok k025.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField17" = k025.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k025 (by rfl))
theorem get026 : frame.binding "$equalityLeft18" = .ok k026.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft18" = k026.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k026 (by rfl))
theorem get027 : frame.binding "$equalityRight19" = .ok k027.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight19" = k027.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k027 (by rfl))
theorem get028 : frame.binding "$index20" = .ok k028.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index20" = k028.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k028 (by rfl))
theorem get029 : frame.binding "$loadField21" = .ok k029.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField21" = k029.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k029 (by rfl))
theorem get030 : frame.binding "$initializer22" = .ok k030.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$initializer22" = k030.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k030 (by rfl))
theorem get031 : frame.binding "d@5227" = .ok k031.value :=
  (congrArg (fun name : Name => frame.binding name) (show "d@5227" = k031.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k031 (by rfl))
theorem get032 : frame.binding "$compoundPlace23" = .ok k032.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$compoundPlace23" = k032.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k032 (by rfl))
theorem get033 : frame.binding "$assignmentRhs24" = .ok k033.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs24" = k033.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k033 (by rfl))
theorem get034 : frame.binding "$equalityLeft25" = .ok k034.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft25" = k034.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k034 (by rfl))
theorem get035 : frame.binding "$equalityRight26" = .ok k035.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight26" = k035.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k035 (by rfl))
theorem get036 : frame.binding "$assignmentRhs27" = .ok k036.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs27" = k036.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k036 (by rfl))
theorem get037 : frame.binding "$compoundPlace28" = .ok k037.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$compoundPlace28" = k037.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k037 (by rfl))
theorem get038 : frame.binding "$assignmentRhs29" = .ok k038.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs29" = k038.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k038 (by rfl))
theorem get039 : frame.binding "$equalityLeft30" = .ok k039.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft30" = k039.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k039 (by rfl))
theorem get040 : frame.binding "$equalityRight31" = .ok k040.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight31" = k040.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k040 (by rfl))
theorem get041 : frame.binding "$shortCircuitLeft32" = .ok k041.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft32" = k041.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k041 (by rfl))
theorem get042 : frame.binding "$shortCircuitResult33" = .ok k042.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult33" = k042.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k042 (by rfl))
theorem get043 : frame.binding "$equalityLeft34" = .ok k043.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft34" = k043.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k043 (by rfl))
theorem get044 : frame.binding "$equalityRight35" = .ok k044.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight35" = k044.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k044 (by rfl))
theorem get045 : frame.binding "$compoundPlace36" = .ok k045.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$compoundPlace36" = k045.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k045 (by rfl))
theorem get046 : frame.binding "$assignmentRhs37" = .ok k046.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs37" = k046.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k046 (by rfl))
theorem get047 : frame.binding "$equalityLeft38" = .ok k047.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft38" = k047.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k047 (by rfl))
theorem get048 : frame.binding "$equalityRight39" = .ok k048.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight39" = k048.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k048 (by rfl))
theorem get049 : frame.binding "$callArgument40" = .ok k049.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$callArgument40" = k049.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k049 (by rfl))
theorem get050 : frame.binding "$callResult41" = .ok k050.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$callResult41" = k050.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k050 (by rfl))
theorem get051 : frame.binding "$initializer42" = .ok k051.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$initializer42" = k051.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k051 (by rfl))
theorem get052 : frame.binding "t@5472" = .ok k052.value :=
  (congrArg (fun name : Name => frame.binding name) (show "t@5472" = k052.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k052 (by rfl))
theorem get053 : frame.binding "$lhs43" = .ok k053.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs43" = k053.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k053 (by rfl))
theorem get054 : frame.binding "$rhs44" = .ok k054.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs44" = k054.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k054 (by rfl))
theorem get055 : frame.binding "$assignmentRhs45" = .ok k055.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs45" = k055.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k055 (by rfl))
theorem get056 : frame.binding "$lhs46" = .ok k056.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs46" = k056.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k056 (by rfl))
theorem get057 : frame.binding "$rhs47" = .ok k057.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs47" = k057.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k057 (by rfl))
theorem get058 : frame.binding "$assignmentRhs48" = .ok k058.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs48" = k058.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k058 (by rfl))
theorem get059 : frame.binding "$compoundPlace49" = .ok k059.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$compoundPlace49" = k059.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k059 (by rfl))
theorem get060 : frame.binding "$assignmentRhs50" = .ok k060.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs50" = k060.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k060 (by rfl))
theorem get061 : frame.binding "$equalityLeft51" = .ok k061.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft51" = k061.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k061 (by rfl))
theorem get062 : frame.binding "$equalityRight52" = .ok k062.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight52" = k062.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k062 (by rfl))
theorem get063 : frame.binding "$initializer53" = .ok k063.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$initializer53" = k063.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k063 (by rfl))
theorem get064 : frame.binding "exponent@5850" = .ok k064.value :=
  (congrArg (fun name : Name => frame.binding name) (show "exponent@5850" = k064.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k064 (by rfl))
theorem get065 : frame.binding "$lhs54" = .ok k065.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs54" = k065.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k065 (by rfl))
theorem get066 : frame.binding "$rhs55" = .ok k066.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs55" = k066.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k066 (by rfl))
theorem get067 : frame.binding "$compoundPlace56" = .ok k067.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$compoundPlace56" = k067.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k067 (by rfl))
theorem get068 : frame.binding "$assignmentRhs57" = .ok k068.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs57" = k068.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k068 (by rfl))
theorem get069 : frame.binding "$index58" = .ok k069.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index58" = k069.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k069 (by rfl))
theorem get070 : frame.binding "$loadField59" = .ok k070.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField59" = k070.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k070 (by rfl))
theorem get071 : frame.binding "$equalityLeft60" = .ok k071.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft60" = k071.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k071 (by rfl))
theorem get072 : frame.binding "$equalityRight61" = .ok k072.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight61" = k072.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k072 (by rfl))
theorem get073 : frame.binding "$initializer62" = .ok k073.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$initializer62" = k073.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k073 (by rfl))
theorem get074 : frame.binding "negative@5906" = .ok k074.value :=
  (congrArg (fun name : Name => frame.binding name) (show "negative@5906" = k074.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k074 (by rfl))
theorem get075 : frame.binding "$index63" = .ok k075.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index63" = k075.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k075 (by rfl))
theorem get076 : frame.binding "$loadField64" = .ok k076.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField64" = k076.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k076 (by rfl))
theorem get077 : frame.binding "$equalityLeft65" = .ok k077.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft65" = k077.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k077 (by rfl))
theorem get078 : frame.binding "$equalityRight66" = .ok k078.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight66" = k078.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k078 (by rfl))
theorem get079 : frame.binding "$shortCircuitLeft67" = .ok k079.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft67" = k079.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k079 (by rfl))
theorem get080 : frame.binding "$shortCircuitResult68" = .ok k080.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult68" = k080.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k080 (by rfl))
theorem get081 : frame.binding "$index69" = .ok k081.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index69" = k081.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k081 (by rfl))
theorem get082 : frame.binding "$loadField70" = .ok k082.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField70" = k082.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k082 (by rfl))
theorem get083 : frame.binding "$equalityLeft71" = .ok k083.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft71" = k083.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k083 (by rfl))
theorem get084 : frame.binding "$equalityRight72" = .ok k084.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight72" = k084.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k084 (by rfl))
theorem get085 : frame.binding "$compoundPlace73" = .ok k085.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$compoundPlace73" = k085.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k085 (by rfl))
theorem get086 : frame.binding "$assignmentRhs74" = .ok k086.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs74" = k086.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k086 (by rfl))
theorem get087 : frame.binding "$lhs75" = .ok k087.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs75" = k087.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k087 (by rfl))
theorem get088 : frame.binding "$rhs76" = .ok k088.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs76" = k088.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k088 (by rfl))
theorem get089 : frame.binding "$lhs77" = .ok k089.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs77" = k089.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k089 (by rfl))
theorem get090 : frame.binding "$rhs78" = .ok k090.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs78" = k090.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k090 (by rfl))
theorem get091 : frame.binding "$lhs79" = .ok k091.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs79" = k091.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k091 (by rfl))
theorem get092 : frame.binding "$rhs80" = .ok k092.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs80" = k092.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k092 (by rfl))
theorem get093 : frame.binding "$lhs81" = .ok k093.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs81" = k093.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k093 (by rfl))
theorem get094 : frame.binding "$index82" = .ok k094.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index82" = k094.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k094 (by rfl))
theorem get095 : frame.binding "$loadField83" = .ok k095.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField83" = k095.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k095 (by rfl))
theorem get096 : frame.binding "$lhs84" = .ok k096.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs84" = k096.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k096 (by rfl))
theorem get097 : frame.binding "$rhs85" = .ok k097.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs85" = k097.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k097 (by rfl))
theorem get098 : frame.binding "$castArg86" = .ok k098.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$castArg86" = k098.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k098 (by rfl))
theorem get099 : frame.binding "$rhs87" = .ok k099.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs87" = k099.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k099 (by rfl))
theorem get100 : frame.binding "$assignmentRhs88" = .ok k100.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs88" = k100.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k100 (by rfl))
theorem get101 : frame.binding "$compoundPlace89" = .ok k101.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$compoundPlace89" = k101.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k101 (by rfl))
theorem get102 : frame.binding "$assignmentRhs90" = .ok k102.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs90" = k102.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k102 (by rfl))
theorem get103 : frame.binding "$negArg91" = .ok k103.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$negArg91" = k103.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k103 (by rfl))
theorem get104 : frame.binding "$assignmentRhs92" = .ok k104.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs92" = k104.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k104 (by rfl))
theorem get105 : frame.binding "$lhs93" = .ok k105.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs93" = k105.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k105 (by rfl))
theorem get106 : frame.binding "$rhs94" = .ok k106.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs94" = k106.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k106 (by rfl))
theorem get107 : frame.binding "$lhs95" = .ok k107.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs95" = k107.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k107 (by rfl))
theorem get108 : frame.binding "$rhs96" = .ok k108.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs96" = k108.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k108 (by rfl))
theorem get109 : frame.binding "$initializer97" = .ok k109.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$initializer97" = k109.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k109 (by rfl))
theorem get110 : frame.binding "order@6244" = .ok k110.value :=
  (congrArg (fun name : Name => frame.binding name) (show "order@6244" = k110.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k110 (by rfl))
theorem get111 : frame.binding "$equalityLeft98" = .ok k111.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft98" = k111.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k111 (by rfl))
theorem get112 : frame.binding "$equalityRight99" = .ok k112.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight99" = k112.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k112 (by rfl))
theorem get113 : frame.binding "$lhs100" = .ok k113.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs100" = k113.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k113 (by rfl))
theorem get114 : frame.binding "$rhs101" = .ok k114.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs101" = k114.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k114 (by rfl))
theorem get115 : frame.binding "$equalityLeft102" = .ok k115.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft102" = k115.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k115 (by rfl))
theorem get116 : frame.binding "$equalityRight103" = .ok k116.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight103" = k116.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k116 (by rfl))
theorem get117 : frame.binding "$shortCircuitLeft104" = .ok k117.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft104" = k117.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k117 (by rfl))
theorem get118 : frame.binding "$shortCircuitResult105" = .ok k118.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult105" = k118.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k118 (by rfl))
theorem get119 : frame.binding "$lhs106" = .ok k119.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs106" = k119.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k119 (by rfl))
theorem get120 : frame.binding "$rhs107" = .ok k120.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs107" = k120.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k120 (by rfl))
theorem get121 : frame.binding "$lhs108" = .ok k121.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs108" = k121.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k121 (by rfl))
theorem get122 : frame.binding "$rhs109" = .ok k122.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs109" = k122.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k122 (by rfl))
theorem get123 : frame.binding "$callArgument110" = .ok k123.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$callArgument110" = k123.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k123 (by rfl))
theorem get124 : frame.binding "$callResult111" = .ok k124.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$callResult111" = k124.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k124 (by rfl))
theorem get125 : frame.binding "$equalityLeft112" = .ok k125.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft112" = k125.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k125 (by rfl))
theorem get126 : frame.binding "$equalityRight113" = .ok k126.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight113" = k126.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k126 (by rfl))
theorem get127 : frame.binding "$compoundPlace114" = .ok k127.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$compoundPlace114" = k127.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k127 (by rfl))
theorem get128 : frame.binding "$assignmentRhs115" = .ok k128.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs115" = k128.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k128 (by rfl))
theorem get129 : frame.binding "$lhs116" = .ok k129.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs116" = k129.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k129 (by rfl))
theorem get130 : frame.binding "$rhs117" = .ok k130.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs117" = k130.value.decl.name from rfl)).trans (binding_by_key frame ks16 rfl k130 (by rfl))
end CheckCost.Contract.Frames.F11
