import CheckCost.Contract.Frames.F08.Data
set_option maxRecDepth 65536
set_option maxHeartbeats 0
open Validator.Showcase.FragmentV1 LaserFragment CheckCost.Contract
namespace CheckCost.Contract.Frames.F08
theorem names_eq : fn_945.locals.map (·.name) = ks08.map (fun x => x.value.decl.name) := by rfl
theorem locals_valid : fn_945.locals.all (·.ty.valid) = true := by decide +kernel
theorem results_valid : fn_945.results.all Ty.valid = true := by decide +kernel
def nk00 : List Nat := [7107310556367864046866, 6973281405167105752071, 24443091956014197836610526494470, 1584683882835, 1284423493538, 1284525341097, 27408105571057557808795118153357508120955640, 1810277964862780635713108758911111782758577044975]
theorem keys_append00 : ks00.map KeyBinding.nameKey = [] ++ nk00 := by rfl
theorem keys_chunk00 : nk00.Nodup := by decide +kernel
theorem keys_sep00 : ([].all fun a => nk00.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd00 : (ks00.map KeyBinding.nameKey).Nodup := by
  rw [keys_append00]; exact nodup_append_checks [] nk00 (by exact List.nodup_nil) keys_chunk00 keys_sep00
def nk01 : List Nat := [84831549783681401, 370089816826026312166890986, 7895820162143274229274192096830653123469914007812378245964, 7895820162143274229274192096830653123469914007812378245965, 1284423493546, 330123012661721, 7043883131761792356860345365412879587085599016, 465241436969734623378268951040155728168954300557855]
theorem keys_append01 : ks01.map KeyBinding.nameKey = (ks00.map KeyBinding.nameKey) ++ nk01 := by rfl
theorem keys_chunk01 : nk01.Nodup := by decide +kernel
theorem keys_sep01 : ((ks00.map KeyBinding.nameKey).all fun a => nk01.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd01 : (ks01.map KeyBinding.nameKey).Nodup := by
  rw [keys_append01]; exact nodup_append_checks (ks00.map KeyBinding.nameKey) nk01 keys_nd00 keys_chunk01 keys_sep01
def nk02 : List Nat := [330096837839318, 330123012661725, 7043883131761792356860345365412879587085599020, 465241436969734623378268951040155728168954300557859, 330096837839322, 330123012661729, 7043883131761792356860345365412879587085599024, 465241436969734623378268951040155728168954300558110]
theorem keys_append02 : ks02.map KeyBinding.nameKey = (ks01.map KeyBinding.nameKey) ++ nk02 := by rfl
theorem keys_chunk02 : nk02.Nodup := by decide +kernel
theorem keys_sep02 : ((ks01.map KeyBinding.nameKey).all fun a => nk02.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd02 : (ks02.map KeyBinding.nameKey).Nodup := by
  rw [keys_append02]; exact nodup_append_checks (ks01.map KeyBinding.nameKey) nk02 keys_nd01 keys_chunk02 keys_sep02
def nk03 : List Nat := [330096837839573, 330123012661980, 7043883131761792356860345365412879587085599275, 465241436969734623378268951040155728168954300558114, 2029225781670821476923467368885477852731767900007781209211517, 330096837839578, 330123012661985, 7043883131761792356860345365412879587085599280]
theorem keys_append03 : ks03.map KeyBinding.nameKey = (ks02.map KeyBinding.nameKey) ++ nk03 := by rfl
theorem keys_chunk03 : nk03.Nodup := by decide +kernel
theorem keys_sep03 : ((ks02.map KeyBinding.nameKey).all fun a => nk03.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd03 : (ks03.map KeyBinding.nameKey).Nodup := by
  rw [keys_append03]; exact nodup_append_checks (ks02.map KeyBinding.nameKey) nk03 keys_nd02 keys_chunk03 keys_sep03
def nk04 : List Nat := [465241436969734623378268951040155728168954300558119, 330096837839829, 330123012662236, 7043883131761792356860345365412879587085599531, 465241436969734623378268951040155728168954300558370, 1614356686065124257657072353508533908, 414889668318736934217869328161320948745, 7043883131761792356860345365412879587085599535]
theorem keys_append04 : ks04.map KeyBinding.nameKey = (ks03.map KeyBinding.nameKey) ++ nk04 := by rfl
theorem keys_chunk04 : nk04.Nodup := by decide +kernel
theorem keys_sep04 : ((ks03.map KeyBinding.nameKey).all fun a => nk04.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd04 : (ks04.map KeyBinding.nameKey).Nodup := by
  rw [keys_append04]; exact nodup_append_checks (ks03.map KeyBinding.nameKey) nk04 keys_nd03 keys_chunk04 keys_sep04
def nk05 : List Nat := [465241436969734623378268951040155728168954300558374, 21801708294406119600, 95113082924288762226890982689, 1614356686065124257657072353508534161, 414889668318736934217869328161320948998, 7043883131761792356860345365412879587085599788, 465241436969734623378268951040155728168954300558627, 330096837840090]
theorem keys_append05 : ks05.map KeyBinding.nameKey = (ks04.map KeyBinding.nameKey) ++ nk05 := by rfl
theorem keys_chunk05 : nk05.Nodup := by decide +kernel
theorem keys_sep05 : ((ks04.map KeyBinding.nameKey).all fun a => nk05.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd05 : (ks05.map KeyBinding.nameKey).Nodup := by
  rw [keys_append05]; exact nodup_append_checks (ks04.map KeyBinding.nameKey) nk05 keys_nd04 keys_chunk05 keys_sep05
def nk06 : List Nat := [330123012662497, 1614312681076809047063739452052891517, 24441137353735740853503286531512, 2029225781670821476923467368885477852731767900007781209212034, 330096837840095, 330123012662749, 7043883131761792356860345365412879587085600044, 465241436969734623378268951040155728168954300558883]
theorem keys_append06 : ks06.map KeyBinding.nameKey = (ks05.map KeyBinding.nameKey) ++ nk06 := by rfl
theorem keys_chunk06 : nk06.Nodup := by decide +kernel
theorem keys_sep06 : ((ks05.map KeyBinding.nameKey).all fun a => nk06.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd06 : (ks06.map KeyBinding.nameKey).Nodup := by
  rw [keys_append06]; exact nodup_append_checks (ks05.map KeyBinding.nameKey) nk06 keys_nd05 keys_chunk06 keys_sep06
def nk07 : List Nat := [330096837840346, 330123012662753, 7043883131761792356860345365412879587085600048, 465241436969734623378268951040155728168954300558887, 330096837840350, 330123012662757, 7043883131761792356860345365412879587085600052, 465241436969734623378268951040155728168954300559138]
theorem keys_append07 : ks07.map KeyBinding.nameKey = (ks06.map KeyBinding.nameKey) ++ nk07 := by rfl
theorem keys_chunk07 : nk07.Nodup := by decide +kernel
theorem keys_sep07 : ((ks06.map KeyBinding.nameKey).all fun a => nk07.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd07 : (ks07.map KeyBinding.nameKey).Nodup := by
  rw [keys_append07]; exact nodup_append_checks (ks06.map KeyBinding.nameKey) nk07 keys_nd06 keys_chunk07 keys_sep07
def nk08 : List Nat := [330096837840601, 330123012663008, 414878657837218568599618539331819793128, 414867776532086950764889986999425775877]
theorem keys_append08 : ks08.map KeyBinding.nameKey = (ks07.map KeyBinding.nameKey) ++ nk08 := by rfl
theorem keys_chunk08 : nk08.Nodup := by decide +kernel
theorem keys_sep08 : ((ks07.map KeyBinding.nameKey).all fun a => nk08.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd08 : (ks08.map KeyBinding.nameKey).Nodup := by
  rw [keys_append08]; exact nodup_append_checks (ks07.map KeyBinding.nameKey) nk08 keys_nd07 keys_chunk08 keys_sep08
theorem keys_nodup : (ks08.map KeyBinding.nameKey).Nodup := keys_nd08
theorem names_distinct : distinct (fn_945.locals.map (·.name)) = true := names_distinct_keyed _ _ names_eq keys_nodup
def frame : Frame := frameOf program fn_945 (ks08.map KeyBinding.value)
theorem frame_eq : staticFrame program fn_945 = .ok frame :=
  staticFrame_eq_of program fn_945 (ks08.map KeyBinding.value) names_distinct locals_valid results_valid bindings_eq
theorem lookup : program.function "ident_end" = .ok fn_945 := by rfl
theorem preflight_ok : preflight program fn_945 frame = .ok () := by decide +kernel
theorem dag_ok : dagPart program fn_945 = .ok () := by decide +kernel
theorem get000 : frame.binding "start@811" = .ok k000.value :=
  (congrArg (fun name : Name => frame.binding name) (show "start@811" = k000.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k000 (by rfl))
theorem get001 : frame.binding "limit@824" = .ok k001.value :=
  (congrArg (fun name : Name => frame.binding name) (show "limit@824" = k001.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k001 (by rfl))
theorem get002 : frame.binding "$initializer0" = .ok k002.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$initializer0" = k002.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k002 (by rfl))
theorem get003 : frame.binding "i@857" = .ok k003.value :=
  (congrArg (fun name : Name => frame.binding name) (show "i@857" = k003.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k003 (by rfl))
theorem get004 : frame.binding "$lhs1" = .ok k004.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs1" = k004.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k004 (by rfl))
theorem get005 : frame.binding "$rhs2" = .ok k005.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs2" = k005.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k005 (by rfl))
theorem get006 : frame.binding "$shortCircuitLeft3" = .ok k006.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft3" = k006.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k006 (by rfl))
theorem get007 : frame.binding "$shortCircuitResult4" = .ok k007.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult4" = k007.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k007 (by rfl))
theorem get008 : frame.binding "$index5" = .ok k008.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index5" = k008.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k008 (by rfl))
theorem get009 : frame.binding "$loadField6" = .ok k009.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField6" = k009.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k009 (by rfl))
theorem get010 : frame.binding "$eagerPredicateArgument7" = .ok k010.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$eagerPredicateArgument7" = k010.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k010 (by rfl))
theorem get011 : frame.binding "$eagerPredicateArgument8" = .ok k011.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$eagerPredicateArgument8" = k011.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k011 (by rfl))
theorem get012 : frame.binding "$lhs9" = .ok k012.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs9" = k012.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k012 (by rfl))
theorem get013 : frame.binding "$rhs10" = .ok k013.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs10" = k013.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k013 (by rfl))
theorem get014 : frame.binding "$shortCircuitLeft11" = .ok k014.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft11" = k014.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k014 (by rfl))
theorem get015 : frame.binding "$shortCircuitResult12" = .ok k015.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult12" = k015.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k015 (by rfl))
theorem get016 : frame.binding "$lhs13" = .ok k016.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs13" = k016.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k016 (by rfl))
theorem get017 : frame.binding "$rhs14" = .ok k017.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs14" = k017.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k017 (by rfl))
theorem get018 : frame.binding "$shortCircuitLeft15" = .ok k018.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft15" = k018.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k018 (by rfl))
theorem get019 : frame.binding "$shortCircuitResult16" = .ok k019.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult16" = k019.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k019 (by rfl))
theorem get020 : frame.binding "$lhs17" = .ok k020.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs17" = k020.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k020 (by rfl))
theorem get021 : frame.binding "$rhs18" = .ok k021.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs18" = k021.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k021 (by rfl))
theorem get022 : frame.binding "$shortCircuitLeft19" = .ok k022.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft19" = k022.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k022 (by rfl))
theorem get023 : frame.binding "$shortCircuitResult20" = .ok k023.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult20" = k023.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k023 (by rfl))
theorem get024 : frame.binding "$lhs21" = .ok k024.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs21" = k024.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k024 (by rfl))
theorem get025 : frame.binding "$rhs22" = .ok k025.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs22" = k025.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k025 (by rfl))
theorem get026 : frame.binding "$shortCircuitLeft23" = .ok k026.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft23" = k026.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k026 (by rfl))
theorem get027 : frame.binding "$shortCircuitResult24" = .ok k027.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult24" = k027.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k027 (by rfl))
theorem get028 : frame.binding "$eagerPredicateArgument25" = .ok k028.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$eagerPredicateArgument25" = k028.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k028 (by rfl))
theorem get029 : frame.binding "$lhs26" = .ok k029.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs26" = k029.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k029 (by rfl))
theorem get030 : frame.binding "$rhs27" = .ok k030.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs27" = k030.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k030 (by rfl))
theorem get031 : frame.binding "$shortCircuitLeft28" = .ok k031.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft28" = k031.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k031 (by rfl))
theorem get032 : frame.binding "$shortCircuitResult29" = .ok k032.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult29" = k032.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k032 (by rfl))
theorem get033 : frame.binding "$lhs30" = .ok k033.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs30" = k033.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k033 (by rfl))
theorem get034 : frame.binding "$rhs31" = .ok k034.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs31" = k034.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k034 (by rfl))
theorem get035 : frame.binding "$shortCircuitLeft32" = .ok k035.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft32" = k035.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k035 (by rfl))
theorem get036 : frame.binding "$shortCircuitResult33" = .ok k036.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult33" = k036.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k036 (by rfl))
theorem get037 : frame.binding "$equalityLeft34" = .ok k037.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft34" = k037.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k037 (by rfl))
theorem get038 : frame.binding "$equalityRight35" = .ok k038.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight35" = k038.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k038 (by rfl))
theorem get039 : frame.binding "$shortCircuitLeft36" = .ok k039.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft36" = k039.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k039 (by rfl))
theorem get040 : frame.binding "$shortCircuitResult37" = .ok k040.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult37" = k040.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k040 (by rfl))
theorem get041 : frame.binding "$index38" = .ok k041.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index38" = k041.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k041 (by rfl))
theorem get042 : frame.binding "$loadField39" = .ok k042.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$loadField39" = k042.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k042 (by rfl))
theorem get043 : frame.binding "$equalityLeft40" = .ok k043.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft40" = k043.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k043 (by rfl))
theorem get044 : frame.binding "$equalityRight41" = .ok k044.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight41" = k044.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k044 (by rfl))
theorem get045 : frame.binding "$shortCircuitLeft42" = .ok k045.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft42" = k045.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k045 (by rfl))
theorem get046 : frame.binding "$shortCircuitResult43" = .ok k046.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult43" = k046.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k046 (by rfl))
theorem get047 : frame.binding "$lhs44" = .ok k047.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs44" = k047.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k047 (by rfl))
theorem get048 : frame.binding "$rhs45" = .ok k048.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs45" = k048.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k048 (by rfl))
theorem get049 : frame.binding "$callArgument46" = .ok k049.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$callArgument46" = k049.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k049 (by rfl))
theorem get050 : frame.binding "$callResult47" = .ok k050.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$callResult47" = k050.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k050 (by rfl))
theorem get051 : frame.binding "$eagerPredicateArgument48" = .ok k051.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$eagerPredicateArgument48" = k051.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k051 (by rfl))
theorem get052 : frame.binding "$lhs49" = .ok k052.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs49" = k052.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k052 (by rfl))
theorem get053 : frame.binding "$rhs50" = .ok k053.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs50" = k053.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k053 (by rfl))
theorem get054 : frame.binding "$shortCircuitLeft51" = .ok k054.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft51" = k054.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k054 (by rfl))
theorem get055 : frame.binding "$shortCircuitResult52" = .ok k055.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult52" = k055.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k055 (by rfl))
theorem get056 : frame.binding "$lhs53" = .ok k056.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs53" = k056.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k056 (by rfl))
theorem get057 : frame.binding "$rhs54" = .ok k057.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs54" = k057.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k057 (by rfl))
theorem get058 : frame.binding "$shortCircuitLeft55" = .ok k058.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft55" = k058.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k058 (by rfl))
theorem get059 : frame.binding "$shortCircuitResult56" = .ok k059.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult56" = k059.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k059 (by rfl))
theorem get060 : frame.binding "$lhs57" = .ok k060.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs57" = k060.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k060 (by rfl))
theorem get061 : frame.binding "$rhs58" = .ok k061.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs58" = k061.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k061 (by rfl))
theorem get062 : frame.binding "$shortCircuitLeft59" = .ok k062.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitLeft59" = k062.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k062 (by rfl))
theorem get063 : frame.binding "$shortCircuitResult60" = .ok k063.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$shortCircuitResult60" = k063.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k063 (by rfl))
theorem get064 : frame.binding "$lhs61" = .ok k064.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs61" = k064.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k064 (by rfl))
theorem get065 : frame.binding "$rhs62" = .ok k065.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs62" = k065.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k065 (by rfl))
theorem get066 : frame.binding "$compoundPlace63" = .ok k066.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$compoundPlace63" = k066.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k066 (by rfl))
theorem get067 : frame.binding "$assignmentRhs64" = .ok k067.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs64" = k067.value.decl.name from rfl)).trans (binding_by_key frame ks08 rfl k067 (by rfl))
end CheckCost.Contract.Frames.F08
