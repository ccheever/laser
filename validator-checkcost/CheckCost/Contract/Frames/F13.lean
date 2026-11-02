import CheckCost.Contract.Frames.F13.Data
set_option maxRecDepth 65536
set_option maxHeartbeats 0
open Validator.Showcase.FragmentV1 LaserFragment CheckCost.Contract
namespace CheckCost.Contract.Frames.F13
theorem names_eq : fn_947.locals.map (·.name) = ks13.map (fun x => x.value.decl.name) := by rfl
theorem locals_valid : fn_947.locals.all (·.ty.valid) = true := by decide +kernel
theorem results_valid : fn_947.results.all Ty.valid = true := by decide +kernel
def nk00 : List Nat := [1826578812986540941421635, 1792133321127946059592760, 120622418041512447305196757767, 24443091956014197836610526494470, 453080124728015131106415768, 6281372299909762829041787751178563, 6281372299909762829041787751178564, 1284423493540]
theorem keys_append00 : ks00.map KeyBinding.nameKey = [] ++ nk00 := by rfl
theorem keys_chunk00 : nk00.Nodup := by decide +kernel
theorem keys_sep00 : ([].all fun a => nk00.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd00 : (ks00.map KeyBinding.nameKey).Nodup := by
  rw [keys_append00]; exact nodup_append_checks [] nk00 (by exact List.nodup_nil) keys_chunk00 keys_sep00
def nk01 : List Nat := [1284525341099, 24443091956014197836610526494475, 407263639067014, 1284423493543, 1284525341102, 84831549783681404, 370089816826026312166890989, 6281874632695648844008905309079096]
theorem keys_append01 : ks01.map KeyBinding.nameKey = (ks00.map KeyBinding.nameKey) ++ nk01 := by rfl
theorem keys_chunk01 : nk01.Nodup := by decide +kernel
theorem keys_sep01 : ((ks00.map KeyBinding.nameKey).all fun a => nk01.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd01 : (ks01.map KeyBinding.nameKey).Nodup := by
  rw [keys_append01]; exact nodup_append_checks (ks00.map KeyBinding.nameKey) nk01 keys_nd00 keys_chunk01 keys_sep01
def nk02 : List Nat := [400536709839993, 1614356686065124257657072353508533391, 414889668318736934217869328161320948228, 414878657837218568599618539331819791843, 414867776532086950764889986999425774592, 330096837839320, 330123012661727, 330096837839322]
theorem keys_append02 : ks02.map KeyBinding.nameKey = (ks01.map KeyBinding.nameKey) ++ nk02 := by rfl
theorem keys_chunk02 : nk02.Nodup := by decide +kernel
theorem keys_sep02 : ((ks01.map KeyBinding.nameKey).all fun a => nk02.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd02 : (ks02.map KeyBinding.nameKey).Nodup := by
  rw [keys_append02]; exact nodup_append_checks (ks01.map KeyBinding.nameKey) nk02 keys_nd01 keys_chunk02 keys_sep02
def nk03 : List Nat := [330123012661729, 21801708294406119087, 95113082924288762226890982423, 6281874632695648844008905309079354, 1752929381558297410726708, 1614356686065124257657072353508533649, 414889668318736934217869328161320948486, 1614356686065124257657072353508533651]
theorem keys_append03 : ks03.map KeyBinding.nameKey = (ks02.map KeyBinding.nameKey) ++ nk03 := by rfl
theorem keys_chunk03 : nk03.Nodup := by decide +kernel
theorem keys_sep03 : ((ks02.map KeyBinding.nameKey).all fun a => nk03.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd03 : (ks03.map KeyBinding.nameKey).Nodup := by
  rw [keys_append03]; exact nodup_append_checks (ks02.map KeyBinding.nameKey) nk03 keys_nd02 keys_chunk03 keys_sep03
def nk04 : List Nat := [414889668318736934217869328161320948488, 414878657837218568599618539331819792103, 414867776532086950764889986999425774852, 1614356686065124257657072353508533655, 414889668318736934217869328161320948492, 330096837839829, 330123012662236, 1614356686065124257657072353508533906]
theorem keys_append04 : ks04.map KeyBinding.nameKey = (ks03.map KeyBinding.nameKey) ++ nk04 := by rfl
theorem keys_chunk04 : nk04.Nodup := by decide +kernel
theorem keys_sep04 : ((ks03.map KeyBinding.nameKey).all fun a => nk04.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd04 : (ks04.map KeyBinding.nameKey).Nodup := by
  rw [keys_append04]; exact nodup_append_checks (ks03.map KeyBinding.nameKey) nk04 keys_nd03 keys_chunk04 keys_sep04
def nk05 : List Nat := [414889668318736934217869328161320948743, 7043883131761792356860345365412879587085599533, 465241436969734623378268951040155728168954300558372, 330096837839835, 330123012662242, 1614312681076809047063739452052891262, 24441137353735740853503286531257, 1614356686065124257657072353508534161]
theorem keys_append05 : ks05.map KeyBinding.nameKey = (ks04.map KeyBinding.nameKey) ++ nk05 := by rfl
theorem keys_chunk05 : nk05.Nodup := by decide +kernel
theorem keys_sep05 : ((ks04.map KeyBinding.nameKey).all fun a => nk05.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd05 : (ks05.map KeyBinding.nameKey).Nodup := by
  rw [keys_append05]; exact nodup_append_checks (ks04.map KeyBinding.nameKey) nk05 keys_nd04 keys_chunk05 keys_sep05
def nk06 : List Nat := [414889668318736934217869328161320948998, 330096837840088, 330123012662495, 1614312681076809047063739452052891515, 1614312681076809047063739452052891516, 414878657837218568599618539331819792617, 414867776532086950764889986999425775366, 414878657837218568599618539331819792619]
theorem keys_append06 : ks06.map KeyBinding.nameKey = (ks05.map KeyBinding.nameKey) ++ nk06 := by rfl
theorem keys_chunk06 : nk06.Nodup := by decide +kernel
theorem keys_sep06 : ((ks05.map KeyBinding.nameKey).all fun a => nk06.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd06 : (ks06.map KeyBinding.nameKey).Nodup := by
  rw [keys_append06]; exact nodup_append_checks (ks05.map KeyBinding.nameKey) nk06 keys_nd05 keys_chunk06 keys_sep06
def nk07 : List Nat := [414867776532086950764889986999425775368, 1614356686065124257657072353508534418, 414889668318736934217869328161320949255, 330096837840345, 330123012662752, 330096837840347, 330123012662754, 21801708294406120112]
theorem keys_append07 : ks07.map KeyBinding.nameKey = (ks06.map KeyBinding.nameKey) ++ nk07 := by rfl
theorem keys_chunk07 : nk07.Nodup := by decide +kernel
theorem keys_sep07 : ((ks06.map KeyBinding.nameKey).all fun a => nk07.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd07 : (ks07.map KeyBinding.nameKey).Nodup := by
  rw [keys_append07]; exact nodup_append_checks (ks06.map KeyBinding.nameKey) nk07 keys_nd06 keys_chunk07 keys_sep07
def nk08 : List Nat := [330096837840350, 330123012662757, 414867776532086950764889986999425775625, 1614356686065124257657072353508534675, 414889668318736934217869328161320949512, 1614356686065124257657072353508534677, 414889668318736934217869328161320949514, 414878657837218568599618539331819793129]
theorem keys_append08 : ks08.map KeyBinding.nameKey = (ks07.map KeyBinding.nameKey) ++ nk08 := by rfl
theorem keys_chunk08 : nk08.Nodup := by decide +kernel
theorem keys_sep08 : ((ks07.map KeyBinding.nameKey).all fun a => nk08.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd08 : (ks08.map KeyBinding.nameKey).Nodup := by
  rw [keys_append08]; exact nodup_append_checks (ks07.map KeyBinding.nameKey) nk08 keys_nd07 keys_chunk08 keys_sep08
def nk09 : List Nat := [414867776532086950764889986999425775878, 330096837840606, 330123012663013, 330096837840608, 330123012663015, 21801708294406120620, 330096837840858, 330123012663265]
theorem keys_append09 : ks09.map KeyBinding.nameKey = (ks08.map KeyBinding.nameKey) ++ nk09 := by rfl
theorem keys_chunk09 : nk09.Nodup := by decide +kernel
theorem keys_sep09 : ((ks08.map KeyBinding.nameKey).all fun a => nk09.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd09 : (ks09.map KeyBinding.nameKey).Nodup := by
  rw [keys_append09]; exact nodup_append_checks (ks08.map KeyBinding.nameKey) nk09 keys_nd08 keys_chunk09 keys_sep09
def nk10 : List Nat := [414867776532086950764889986999425776133, 1614356686065124257657072353508534936, 414889668318736934217869328161320949773, 330096837840863, 330123012663270, 1614312681076809047063739452052892290, 1614312681076809047063739452052892291, 414878657837218568599618539331819793639]
theorem keys_append10 : ks10.map KeyBinding.nameKey = (ks09.map KeyBinding.nameKey) ++ nk10 := by rfl
theorem keys_chunk10 : nk10.Nodup := by decide +kernel
theorem keys_sep10 : ((ks09.map KeyBinding.nameKey).all fun a => nk10.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd10 : (ks10.map KeyBinding.nameKey).Nodup := by
  rw [keys_append10]; exact nodup_append_checks (ks09.map KeyBinding.nameKey) nk10 keys_nd09 keys_chunk10 keys_sep10
def nk11 : List Nat := [414867776532086950764889986999425776388, 1614356686065124257657072353508535191, 414889668318736934217869328161320950028, 414878657837218568599618539331819793643, 414867776532086950764889986999425776392, 330096837841120, 330123012663527, 7043883131761792356860345365412879587085600822]
theorem keys_append11 : ks11.map KeyBinding.nameKey = (ks10.map KeyBinding.nameKey) ++ nk11 := by rfl
theorem keys_chunk11 : nk11.Nodup := by decide +kernel
theorem keys_sep11 : ((ks10.map KeyBinding.nameKey).all fun a => nk11.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd11 : (ks11.map KeyBinding.nameKey).Nodup := by
  rw [keys_append11]; exact nodup_append_checks (ks10.map KeyBinding.nameKey) nk11 keys_nd10 keys_chunk11 keys_sep11
def nk12 : List Nat := [465241436969734623378268951040155728168954300559661, 21801708294406121134, 95113082924288762226890984223, 1614356686065124257657072353508535448, 414889668318736934217869328161320950285, 414878657837218568599618539331819793900, 370074971420157871582126828, 21801708294406121140]
theorem keys_append12 : ks12.map KeyBinding.nameKey = (ks11.map KeyBinding.nameKey) ++ nk12 := by rfl
theorem keys_chunk12 : nk12.Nodup := by decide +kernel
theorem keys_sep12 : ((ks11.map KeyBinding.nameKey).all fun a => nk12.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd12 : (ks12.map KeyBinding.nameKey).Nodup := by
  rw [keys_append12]; exact nodup_append_checks (ks11.map KeyBinding.nameKey) nk12 keys_nd11 keys_chunk12 keys_sep12
def nk13 : List Nat := [95113082924288762226890984229, 1614356686065124257657072353508535454, 414889668318736934217869328161320950291, 106621018568746346346576726658852424069165, 84834887324704005, 84841614254062348, 106623815064165172130101964608277686502932, 106621018568746346346576726658852424069169]
theorem keys_append13 : ks13.map KeyBinding.nameKey = (ks12.map KeyBinding.nameKey) ++ nk13 := by rfl
theorem keys_chunk13 : nk13.Nodup := by decide +kernel
theorem keys_sep13 : ((ks12.map KeyBinding.nameKey).all fun a => nk13.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd13 : (ks13.map KeyBinding.nameKey).Nodup := by
  rw [keys_append13]; exact nodup_append_checks (ks12.map KeyBinding.nameKey) nk13 keys_nd12 keys_chunk13 keys_sep13
theorem keys_nodup : (ks13.map KeyBinding.nameKey).Nodup := keys_nd13
theorem names_distinct : distinct (fn_947.locals.map (·.name)) = true := names_distinct_keyed _ _ names_eq keys_nodup
def frame : Frame := frameOf program fn_947 (ks13.map KeyBinding.value)
theorem frame_eq : staticFrame program fn_947 = .ok frame :=
  staticFrame_eq_of program fn_947 (ks13.map KeyBinding.value) names_distinct locals_valid results_valid bindings_eq
theorem lookup : program.function "template_end" = .ok fn_947 := by rfl
theorem preflight_ok : preflight program fn_947 frame = .ok () := by decide +kernel
theorem dag_ok : dagPart program fn_947 = .ok () := by decide +kernel
theorem get000 : frame.binding "start@1450" = .ok k000.value :=
  (congrArg (fun name : Name => frame.binding name) (show "start@1450" = k000.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k000 (by rfl))
theorem get001 : frame.binding "limit@1463" = .ok k001.value :=
  (congrArg (fun name : Name => frame.binding name) (show "limit@1463" = k001.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k001 (by rfl))
theorem get002 : frame.binding "scratch@1476" = .ok k002.value :=
  (congrArg (fun name : Name => frame.binding name) (show "scratch@1476" = k002.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k002 (by rfl))
theorem get003 : frame.binding "$initializer0" = .ok k003.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$initializer0" = k003.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k003 (by rfl))
theorem get004 : frame.binding "frames@1544" = .ok k004.value :=
  (congrArg (fun name : Name => frame.binding name) (show "frames@1544" = k004.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k004 (by rfl))
theorem get005 : frame.binding "$callArgument1" = .ok k005.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$callArgument1" = k005.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k005 (by rfl))
theorem get006 : frame.binding "$callArgument2" = .ok k006.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$callArgument2" = k006.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k006 (by rfl))
theorem get007 : frame.binding "$lhs3" = .ok k007.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs3" = k007.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k007 (by rfl))
theorem get008 : frame.binding "$rhs4" = .ok k008.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs4" = k008.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k008 (by rfl))
theorem get009 : frame.binding "$initializer5" = .ok k009.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$initializer5" = k009.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k009 (by rfl))
theorem get010 : frame.binding "i@1597" = .ok k010.value :=
  (congrArg (fun name : Name => frame.binding name) (show "i@1597" = k010.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k010 (by rfl))
theorem get011 : frame.binding "$lhs6" = .ok k011.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs6" = k011.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k011 (by rfl))
theorem get012 : frame.binding "$rhs7" = .ok k012.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs7" = k012.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k012 (by rfl))
theorem get013 : frame.binding "$index8" = .ok k013.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index8" = k013.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k013 (by rfl))
theorem get014 : frame.binding "$loadField9" = .ok k014.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField9" = k014.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k014 (by rfl))
theorem get015 : frame.binding "$initializer10" = .ok k015.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$initializer10" = k015.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k015 (by rfl))
theorem get016 : frame.binding "c@1761" = .ok k016.value :=
  (congrArg (fun name : Name => frame.binding name) (show "c@1761" = k016.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k016 (by rfl))
theorem get017 : frame.binding "$equalityLeft11" = .ok k017.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft11" = k017.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k017 (by rfl))
theorem get018 : frame.binding "$equalityRight12" = .ok k018.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight12" = k018.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k018 (by rfl))
theorem get019 : frame.binding "$compoundPlace13" = .ok k019.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$compoundPlace13" = k019.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k019 (by rfl))
theorem get020 : frame.binding "$assignmentRhs14" = .ok k020.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs14" = k020.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k020 (by rfl))
theorem get021 : frame.binding "$lhs15" = .ok k021.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs15" = k021.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k021 (by rfl))
theorem get022 : frame.binding "$rhs16" = .ok k022.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs16" = k022.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k022 (by rfl))
theorem get023 : frame.binding "$lhs17" = .ok k023.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs17" = k023.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k023 (by rfl))
theorem get024 : frame.binding "$rhs18" = .ok k024.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs18" = k024.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k024 (by rfl))
theorem get025 : frame.binding "$index19" = .ok k025.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index19" = k025.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k025 (by rfl))
theorem get026 : frame.binding "$loadField20" = .ok k026.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField20" = k026.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k026 (by rfl))
theorem get027 : frame.binding "$initializer21" = .ok k027.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$initializer21" = k027.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k027 (by rfl))
theorem get028 : frame.binding "depth@1829" = .ok k028.value :=
  (congrArg (fun name : Name => frame.binding name) (show "depth@1829" = k028.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k028 (by rfl))
theorem get029 : frame.binding "$equalityLeft22" = .ok k029.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft22" = k029.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k029 (by rfl))
theorem get030 : frame.binding "$equalityRight23" = .ok k030.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight23" = k030.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k030 (by rfl))
theorem get031 : frame.binding "$equalityLeft24" = .ok k031.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft24" = k031.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k031 (by rfl))
theorem get032 : frame.binding "$equalityRight25" = .ok k032.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight25" = k032.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k032 (by rfl))
theorem get033 : frame.binding "$compoundPlace26" = .ok k033.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$compoundPlace26" = k033.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k033 (by rfl))
theorem get034 : frame.binding "$assignmentRhs27" = .ok k034.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs27" = k034.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k034 (by rfl))
theorem get035 : frame.binding "$equalityLeft28" = .ok k035.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft28" = k035.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k035 (by rfl))
theorem get036 : frame.binding "$equalityRight29" = .ok k036.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight29" = k036.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k036 (by rfl))
theorem get037 : frame.binding "$lhs30" = .ok k037.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs30" = k037.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k037 (by rfl))
theorem get038 : frame.binding "$rhs31" = .ok k038.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs31" = k038.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k038 (by rfl))
theorem get039 : frame.binding "$equalityLeft32" = .ok k039.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft32" = k039.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k039 (by rfl))
theorem get040 : frame.binding "$equalityRight33" = .ok k040.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight33" = k040.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k040 (by rfl))
theorem get041 : frame.binding "$shortCircuitLeft34" = .ok k041.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft34" = k041.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k041 (by rfl))
theorem get042 : frame.binding "$shortCircuitResult35" = .ok k042.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult35" = k042.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k042 (by rfl))
theorem get043 : frame.binding "$lhs36" = .ok k043.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs36" = k043.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k043 (by rfl))
theorem get044 : frame.binding "$rhs37" = .ok k044.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs37" = k044.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k044 (by rfl))
theorem get045 : frame.binding "$callArgument38" = .ok k045.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$callArgument38" = k045.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k045 (by rfl))
theorem get046 : frame.binding "$callResult39" = .ok k046.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$callResult39" = k046.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k046 (by rfl))
theorem get047 : frame.binding "$equalityLeft40" = .ok k047.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft40" = k047.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k047 (by rfl))
theorem get048 : frame.binding "$equalityRight41" = .ok k048.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight41" = k048.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k048 (by rfl))
theorem get049 : frame.binding "$lhs42" = .ok k049.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs42" = k049.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k049 (by rfl))
theorem get050 : frame.binding "$rhs43" = .ok k050.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs43" = k050.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k050 (by rfl))
theorem get051 : frame.binding "$callArgument44" = .ok k051.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$callArgument44" = k051.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k051 (by rfl))
theorem get052 : frame.binding "$callArgument45" = .ok k052.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$callArgument45" = k052.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k052 (by rfl))
theorem get053 : frame.binding "$compoundPlace46" = .ok k053.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$compoundPlace46" = k053.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k053 (by rfl))
theorem get054 : frame.binding "$assignmentRhs47" = .ok k054.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs47" = k054.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k054 (by rfl))
theorem get055 : frame.binding "$compoundPlace48" = .ok k055.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$compoundPlace48" = k055.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k055 (by rfl))
theorem get056 : frame.binding "$assignmentRhs49" = .ok k056.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs49" = k056.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k056 (by rfl))
theorem get057 : frame.binding "$equalityLeft50" = .ok k057.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft50" = k057.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k057 (by rfl))
theorem get058 : frame.binding "$equalityRight51" = .ok k058.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight51" = k058.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k058 (by rfl))
theorem get059 : frame.binding "$lhs52" = .ok k059.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs52" = k059.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k059 (by rfl))
theorem get060 : frame.binding "$rhs53" = .ok k060.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs53" = k060.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k060 (by rfl))
theorem get061 : frame.binding "$lhs54" = .ok k061.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs54" = k061.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k061 (by rfl))
theorem get062 : frame.binding "$rhs55" = .ok k062.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs55" = k062.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k062 (by rfl))
theorem get063 : frame.binding "$index56" = .ok k063.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index56" = k063.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k063 (by rfl))
theorem get064 : frame.binding "$lhs57" = .ok k064.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs57" = k064.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k064 (by rfl))
theorem get065 : frame.binding "$rhs58" = .ok k065.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs58" = k065.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k065 (by rfl))
theorem get066 : frame.binding "$assignmentRhs59" = .ok k066.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs59" = k066.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k066 (by rfl))
theorem get067 : frame.binding "$equalityLeft60" = .ok k067.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft60" = k067.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k067 (by rfl))
theorem get068 : frame.binding "$equalityRight61" = .ok k068.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight61" = k068.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k068 (by rfl))
theorem get069 : frame.binding "$equalityLeft62" = .ok k069.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft62" = k069.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k069 (by rfl))
theorem get070 : frame.binding "$equalityRight63" = .ok k070.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight63" = k070.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k070 (by rfl))
theorem get071 : frame.binding "$compoundPlace64" = .ok k071.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$compoundPlace64" = k071.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k071 (by rfl))
theorem get072 : frame.binding "$assignmentRhs65" = .ok k072.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs65" = k072.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k072 (by rfl))
theorem get073 : frame.binding "$lhs66" = .ok k073.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs66" = k073.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k073 (by rfl))
theorem get074 : frame.binding "$rhs67" = .ok k074.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs67" = k074.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k074 (by rfl))
theorem get075 : frame.binding "$lhs68" = .ok k075.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs68" = k075.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k075 (by rfl))
theorem get076 : frame.binding "$rhs69" = .ok k076.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs69" = k076.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k076 (by rfl))
theorem get077 : frame.binding "$index70" = .ok k077.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index70" = k077.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k077 (by rfl))
theorem get078 : frame.binding "$lhs71" = .ok k078.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs71" = k078.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k078 (by rfl))
theorem get079 : frame.binding "$rhs72" = .ok k079.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs72" = k079.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k079 (by rfl))
theorem get080 : frame.binding "$assignmentRhs73" = .ok k080.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs73" = k080.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k080 (by rfl))
theorem get081 : frame.binding "$equalityLeft74" = .ok k081.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft74" = k081.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k081 (by rfl))
theorem get082 : frame.binding "$equalityRight75" = .ok k082.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight75" = k082.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k082 (by rfl))
theorem get083 : frame.binding "$lhs76" = .ok k083.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs76" = k083.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k083 (by rfl))
theorem get084 : frame.binding "$rhs77" = .ok k084.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs77" = k084.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k084 (by rfl))
theorem get085 : frame.binding "$callArgument78" = .ok k085.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$callArgument78" = k085.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k085 (by rfl))
theorem get086 : frame.binding "$callArgument79" = .ok k086.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$callArgument79" = k086.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k086 (by rfl))
theorem get087 : frame.binding "$compoundPlace80" = .ok k087.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$compoundPlace80" = k087.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k087 (by rfl))
theorem get088 : frame.binding "$assignmentRhs81" = .ok k088.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs81" = k088.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k088 (by rfl))
theorem get089 : frame.binding "$equalityLeft82" = .ok k089.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft82" = k089.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k089 (by rfl))
theorem get090 : frame.binding "$equalityRight83" = .ok k090.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight83" = k090.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k090 (by rfl))
theorem get091 : frame.binding "$compoundPlace84" = .ok k091.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$compoundPlace84" = k091.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k091 (by rfl))
theorem get092 : frame.binding "$assignmentRhs85" = .ok k092.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs85" = k092.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k092 (by rfl))
theorem get093 : frame.binding "$lhs86" = .ok k093.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs86" = k093.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k093 (by rfl))
theorem get094 : frame.binding "$rhs87" = .ok k094.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs87" = k094.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k094 (by rfl))
theorem get095 : frame.binding "$shortCircuitLeft88" = .ok k095.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft88" = k095.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k095 (by rfl))
theorem get096 : frame.binding "$shortCircuitResult89" = .ok k096.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult89" = k096.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k096 (by rfl))
theorem get097 : frame.binding "$index90" = .ok k097.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index90" = k097.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k097 (by rfl))
theorem get098 : frame.binding "$loadField91" = .ok k098.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField91" = k098.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k098 (by rfl))
theorem get099 : frame.binding "$equalityLeft92" = .ok k099.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft92" = k099.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k099 (by rfl))
theorem get100 : frame.binding "$equalityRight93" = .ok k100.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight93" = k100.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k100 (by rfl))
theorem get101 : frame.binding "$compoundPlace94" = .ok k101.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$compoundPlace94" = k101.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k101 (by rfl))
theorem get102 : frame.binding "$ifResult95" = .ok k102.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$ifResult95" = k102.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k102 (by rfl))
theorem get103 : frame.binding "$index96" = .ok k103.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index96" = k103.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k103 (by rfl))
theorem get104 : frame.binding "$loadField97" = .ok k104.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField97" = k104.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k104 (by rfl))
theorem get105 : frame.binding "$equalityLeft98" = .ok k105.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft98" = k105.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k105 (by rfl))
theorem get106 : frame.binding "$equalityRight99" = .ok k106.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight99" = k106.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k106 (by rfl))
theorem get107 : frame.binding "$assignmentRhs100" = .ok k107.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs100" = k107.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k107 (by rfl))
theorem get108 : frame.binding "$lhs101" = .ok k108.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs101" = k108.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k108 (by rfl))
theorem get109 : frame.binding "$rhs102" = .ok k109.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs102" = k109.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k109 (by rfl))
theorem get110 : frame.binding "$compoundPlace103" = .ok k110.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$compoundPlace103" = k110.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k110 (by rfl))
theorem get111 : frame.binding "$assignmentRhs104" = .ok k111.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs104" = k111.value.decl.name from rfl)).trans (binding_by_key frame ks13 rfl k111 (by rfl))
end CheckCost.Contract.Frames.F13
