import CheckCost.Contract.Frames.F06.Data
set_option maxRecDepth 65536
set_option maxHeartbeats 0
open Validator.Showcase.FragmentV1 LaserFragment CheckCost.Contract
namespace CheckCost.Contract.Frames.F06
theorem names_eq : fn_933.locals.map (·.name) = ks04.map (fun x => x.value.decl.name) := by rfl
theorem locals_valid : fn_933.locals.all (·.ty.valid) = true := by decide +kernel
theorem results_valid : fn_933.results.all Ty.valid = true := by decide +kernel
def nk00 : List Nat := [27059340620511945874, 6782671991685948807156, 103566003807951391, 102990886247576616, 1825586214466019963935314, 1825586214466019963800641, 469175657117767086852121260, 1825586214466019929259326]
theorem keys_append00 : ks00.map KeyBinding.nameKey = [] ++ nk00 := by rfl
theorem keys_chunk00 : nk00.Nodup := by decide +kernel
theorem keys_sep00 : ([].all fun a => nk00.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd00 : (ks00.map KeyBinding.nameKey).Nodup := by
  rw [keys_append00]; exact nodup_append_checks [] nk00 (by exact List.nodup_nil) keys_chunk00 keys_sep00
def nk01 : List Nat := [1825586214466019758986289, 1825586214466020047814977, 469175657117767095645092287, 120578143879266158138097561364, 6281543525545230574541137562290012, 1614356686065124257657079097903972561, 84831549783681398, 1614313844055124824646701262218047431]
theorem keys_append01 : ks01.map KeyBinding.nameKey = (ks00.map KeyBinding.nameKey) ++ nk01 := by rfl
theorem keys_chunk01 : nk01.Nodup := by decide +kernel
theorem keys_sep01 : ((ks00.map KeyBinding.nameKey).all fun a => nk01.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd01 : (ks01.map KeyBinding.nameKey).Nodup := by
  rw [keys_append01]; exact nodup_append_checks (ks00.map KeyBinding.nameKey) nk01 keys_nd00 keys_chunk01 keys_sep01
def nk02 : List Nat := [1614569971376331539699335871452593099, 1440151644720589315399353, 1440151644720589315399354, 1614271504015902532159105007779866833, 84831549783681404, 1614313844055124824646701262218047437, 414944482643717205702729318963316425721, 370118972693191454057632743]
theorem keys_append02 : ks02.map KeyBinding.nameKey = (ks01.map KeyBinding.nameKey) ++ nk02 := by rfl
theorem keys_chunk02 : nk02.Nodup := by decide +kernel
theorem keys_sep02 : ((ks01.map KeyBinding.nameKey).all fun a => nk02.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd02 : (ks02.map KeyBinding.nameKey).Nodup := by
  rw [keys_append02]; exact nodup_append_checks (ks01.map KeyBinding.nameKey) nk02 keys_nd01 keys_chunk02 keys_sep02
def nk03 : List Nat := [370118972693191454057632744, 414867776532086950764889986999425774591, 21801708294406119082, 414867776532086950764889986999425774593, 21801708294406119084, 414878657922167079934202224390038189309, 414944482643717205702729318963316425729, 370118972693191454057632751]
theorem keys_append03 : ks03.map KeyBinding.nameKey = (ks02.map KeyBinding.nameKey) ++ nk03 := by rfl
theorem keys_chunk03 : nk03.Nodup := by decide +kernel
theorem keys_sep03 : ((ks02.map KeyBinding.nameKey).all fun a => nk03.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd03 : (ks03.map KeyBinding.nameKey).Nodup := by
  rw [keys_append03]; exact nodup_append_checks (ks02.map KeyBinding.nameKey) nk03 keys_nd02 keys_chunk03 keys_sep03
def nk04 : List Nat := [370118972693191454057632999, 330096837839573, 330123012661980, 330096837839575, 330123012661982, 414867776532086950764889986999425774850, 414878657837218568599618539331819792103, 414867776532086950764889986999425774852]
theorem keys_append04 : ks04.map KeyBinding.nameKey = (ks03.map KeyBinding.nameKey) ++ nk04 := by rfl
theorem keys_chunk04 : nk04.Nodup := by decide +kernel
theorem keys_sep04 : ((ks03.map KeyBinding.nameKey).all fun a => nk04.all (fun b => a != b)) = true := by decide +kernel
theorem keys_nd04 : (ks04.map KeyBinding.nameKey).Nodup := by
  rw [keys_append04]; exact nodup_append_checks (ks03.map KeyBinding.nameKey) nk04 keys_nd03 keys_chunk04 keys_sep04
theorem keys_nodup : (ks04.map KeyBinding.nameKey).Nodup := keys_nd04
theorem names_distinct : distinct (fn_933.locals.map (·.name)) = true := names_distinct_keyed _ _ names_eq keys_nodup
def frame : Frame := frameOf program fn_933 (ks04.map KeyBinding.value)
theorem frame_eq : staticFrame program fn_933 = .ok frame :=
  staticFrame_eq_of program fn_933 (ks04.map KeyBinding.value) names_distinct locals_valid results_valid bindings_eq
theorem lookup : program.function "emit" = .ok fn_933 := by rfl
theorem preflight_ok : preflight program fn_933 frame = .ok () := by decide +kernel
theorem dag_ok : dagPart program fn_933 = .ok () := by decide +kernel
theorem get000 : frame.binding "kind@937" = .ok k000.value :=
  (congrArg (fun name : Name => frame.binding name) (show "kind@937" = k000.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k000 (by rfl))
theorem get001 : frame.binding "begin@948" = .ok k001.value :=
  (congrArg (fun name : Name => frame.binding name) (show "begin@948" = k001.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k001 (by rfl))
theorem get002 : frame.binding "end@961" = .ok k002.value :=
  (congrArg (fun name : Name => frame.binding name) (show "end@961" = k002.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k002 (by rfl))
theorem get003 : frame.binding "col@972" = .ok k003.value :=
  (congrArg (fun name : Name => frame.binding name) (show "col@972" = k003.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k003 (by rfl))
theorem get004 : frame.binding "s@989.ntok" = .ok k004.value :=
  (congrArg (fun name : Name => frame.binding name) (show "s@989.ntok" = k004.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k004 (by rfl))
theorem get005 : frame.binding "s@989.nref" = .ok k005.value :=
  (congrArg (fun name : Name => frame.binding name) (show "s@989.nref" = k005.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k005 (by rfl))
theorem get006 : frame.binding "s@989.depth" = .ok k006.value :=
  (congrArg (fun name : Name => frame.binding name) (show "s@989.depth" = k006.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k006 (by rfl))
theorem get007 : frame.binding "s@989.line" = .ok k007.value :=
  (congrArg (fun name : Name => frame.binding name) (show "s@989.line" = k007.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k007 (by rfl))
theorem get008 : frame.binding "s@989.base" = .ok k008.value :=
  (congrArg (fun name : Name => frame.binding name) (show "s@989.base" = k008.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k008 (by rfl))
theorem get009 : frame.binding "s@989.seen" = .ok k009.value :=
  (congrArg (fun name : Name => frame.binding name) (show "s@989.seen" = k009.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k009 (by rfl))
theorem get010 : frame.binding "s@989.first" = .ok k010.value :=
  (congrArg (fun name : Name => frame.binding name) (show "s@989.first" = k010.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k010 (by rfl))
theorem get011 : frame.binding "s@989.second" = .ok k011.value :=
  (congrArg (fun name : Name => frame.binding name) (show "s@989.second" = k011.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k011 (by rfl))
theorem get012 : frame.binding "$equalityLeft0" = .ok k012.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityLeft0" = k012.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k012 (by rfl))
theorem get013 : frame.binding "$equalityRight1" = .ok k013.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$equalityRight1" = k013.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k013 (by rfl))
theorem get014 : frame.binding "$index2" = .ok k014.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index2" = k014.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k014 (by rfl))
theorem get015 : frame.binding "$conversionArg3" = .ok k015.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$conversionArg3" = k015.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k015 (by rfl))
theorem get016 : frame.binding "$optionPayload4" = .ok k016.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$optionPayload4" = k016.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k016 (by rfl))
theorem get017 : frame.binding "$receiver5" = .ok k017.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$receiver5" = k017.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k017 (by rfl))
theorem get018 : frame.binding "$receiver6" = .ok k018.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$receiver6" = k018.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k018 (by rfl))
theorem get019 : frame.binding "$assignmentRhs7" = .ok k019.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs7" = k019.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k019 (by rfl))
theorem get020 : frame.binding "$index8" = .ok k020.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index8" = k020.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k020 (by rfl))
theorem get021 : frame.binding "$conversionArg9" = .ok k021.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$conversionArg9" = k021.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k021 (by rfl))
theorem get022 : frame.binding "$optionPayload10" = .ok k022.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$optionPayload10" = k022.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k022 (by rfl))
theorem get023 : frame.binding "$receiver11" = .ok k023.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$receiver11" = k023.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k023 (by rfl))
theorem get024 : frame.binding "$receiver12" = .ok k024.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$receiver12" = k024.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k024 (by rfl))
theorem get025 : frame.binding "$assignmentRhs13" = .ok k025.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs13" = k025.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k025 (by rfl))
theorem get026 : frame.binding "$index14" = .ok k026.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index14" = k026.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k026 (by rfl))
theorem get027 : frame.binding "$assignmentRhs15" = .ok k027.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs15" = k027.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k027 (by rfl))
theorem get028 : frame.binding "$index16" = .ok k028.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$index16" = k028.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k028 (by rfl))
theorem get029 : frame.binding "$conversionArg17" = .ok k029.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$conversionArg17" = k029.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k029 (by rfl))
theorem get030 : frame.binding "$optionPayload18" = .ok k030.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$optionPayload18" = k030.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k030 (by rfl))
theorem get031 : frame.binding "$receiver19" = .ok k031.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$receiver19" = k031.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k031 (by rfl))
theorem get032 : frame.binding "$receiver20" = .ok k032.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$receiver20" = k032.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k032 (by rfl))
theorem get033 : frame.binding "$lhs21" = .ok k033.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs21" = k033.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k033 (by rfl))
theorem get034 : frame.binding "$rhs22" = .ok k034.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs22" = k034.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k034 (by rfl))
theorem get035 : frame.binding "$lhs23" = .ok k035.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$lhs23" = k035.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k035 (by rfl))
theorem get036 : frame.binding "$rhs24" = .ok k036.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$rhs24" = k036.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k036 (by rfl))
theorem get037 : frame.binding "$assignmentRhs25" = .ok k037.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs25" = k037.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k037 (by rfl))
theorem get038 : frame.binding "$compoundPlace26" = .ok k038.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$compoundPlace26" = k038.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k038 (by rfl))
theorem get039 : frame.binding "$assignmentRhs27" = .ok k039.value :=
  (congrArg (fun name : Name => frame.binding name) (show "$assignmentRhs27" = k039.value.decl.name from rfl)).trans (binding_by_key frame ks04 rfl k039 (by rfl))
end CheckCost.Contract.Frames.F06
