import CheckCost.Contract.Keyed
set_option maxRecDepth 65536
set_option maxHeartbeats 0
open Validator.Showcase.FragmentV1 LaserFragment

-- @ref LLP 0010.002#2-choices — verified numeric root search; no hash injectivity assumption.
namespace CheckCost.Contract.Frames.F08
open CheckCost.Contract
def l000 : Local := ⟨"start@811", (.int .w64 .unsigned .size), "start@811"⟩
def k000 : KeyBinding := ⟨⟨l000, 0, 0⟩, 7107310556367864046866, 7107310556367864046866, by rfl, by rfl⟩
def l001 : Local := ⟨"limit@824", (.int .w64 .unsigned .size), "limit@824"⟩
def k001 : KeyBinding := ⟨⟨l001, 1, 1⟩, 6973281405167105752071, 6973281405167105752071, by rfl, by rfl⟩
def l002 : Local := ⟨"$initializer0", (.int .w64 .unsigned .size), "$initializer0"⟩
def k002 : KeyBinding := ⟨⟨l002, 2, 2⟩, 24443091956014197836610526494470, 24443091956014197836610526494470, by rfl, by rfl⟩
def l003 : Local := ⟨"i@857", (.int .w64 .unsigned .size), "i@857"⟩
def k003 : KeyBinding := ⟨⟨l003, 3, 3⟩, 1584683882835, 1584683882835, by rfl, by rfl⟩
def l004 : Local := ⟨"$lhs1", (.int .w64 .unsigned .size), "$lhs1"⟩
def k004 : KeyBinding := ⟨⟨l004, 4, 4⟩, 1284423493538, 1284423493538, by rfl, by rfl⟩
def l005 : Local := ⟨"$rhs2", (.int .w64 .unsigned .size), "$rhs2"⟩
def k005 : KeyBinding := ⟨⟨l005, 5, 5⟩, 1284525341097, 1284525341097, by rfl, by rfl⟩
def l006 : Local := ⟨"$shortCircuitLeft3", .bool, "$shortCircuitLeft3"⟩
def k006 : KeyBinding := ⟨⟨l006, 6, 6⟩, 27408105571057557808795118153357508120955640, 27408105571057557808795118153357508120955640, by rfl, by rfl⟩
def l007 : Local := ⟨"$shortCircuitResult4", .bool, "$shortCircuitResult4"⟩
def k007 : KeyBinding := ⟨⟨l007, 7, 7⟩, 1810277964862780635713108758911111782758577044975, 1810277964862780635713108758911111782758577044975, by rfl, by rfl⟩
def l008 : Local := ⟨"$index5", (.int .w64 .unsigned .size), "$index5"⟩
def k008 : KeyBinding := ⟨⟨l008, 8, 8⟩, 84831549783681401, 84831549783681401, by rfl, by rfl⟩
def l009 : Local := ⟨"$loadField6", (.int .w8 .unsigned .machine), "$loadField6"⟩
def k009 : KeyBinding := ⟨⟨l009, 9, 9⟩, 370089816826026312166890986, 370089816826026312166890986, by rfl, by rfl⟩
def l010 : Local := ⟨"$eagerPredicateArgument7", (.int .w8 .unsigned .machine), "$eagerPredicateArgument7"⟩
def k010 : KeyBinding := ⟨⟨l010, 10, 10⟩, 7895820162143274229274192096830653123469914007812378245964, 7895820162143274229274192096830653123469914007812378245964, by rfl, by rfl⟩
def l011 : Local := ⟨"$eagerPredicateArgument8", (.int .w8 .unsigned .machine), "$eagerPredicateArgument8"⟩
def k011 : KeyBinding := ⟨⟨l011, 11, 11⟩, 7895820162143274229274192096830653123469914007812378245965, 7895820162143274229274192096830653123469914007812378245965, by rfl, by rfl⟩
def l012 : Local := ⟨"$lhs9", (.int .w8 .unsigned .machine), "$lhs9"⟩
def k012 : KeyBinding := ⟨⟨l012, 12, 12⟩, 1284423493546, 1284423493546, by rfl, by rfl⟩
def l013 : Local := ⟨"$rhs10", (.int .w8 .unsigned .machine), "$rhs10"⟩
def k013 : KeyBinding := ⟨⟨l013, 13, 13⟩, 330123012661721, 330123012661721, by rfl, by rfl⟩
def l014 : Local := ⟨"$shortCircuitLeft11", .bool, "$shortCircuitLeft11"⟩
def k014 : KeyBinding := ⟨⟨l014, 14, 14⟩, 7043883131761792356860345365412879587085599016, 7043883131761792356860345365412879587085599016, by rfl, by rfl⟩
def l015 : Local := ⟨"$shortCircuitResult12", .bool, "$shortCircuitResult12"⟩
def k015 : KeyBinding := ⟨⟨l015, 15, 15⟩, 465241436969734623378268951040155728168954300557855, 465241436969734623378268951040155728168954300557855, by rfl, by rfl⟩
def l016 : Local := ⟨"$lhs13", (.int .w8 .unsigned .machine), "$lhs13"⟩
def k016 : KeyBinding := ⟨⟨l016, 16, 16⟩, 330096837839318, 330096837839318, by rfl, by rfl⟩
def l017 : Local := ⟨"$rhs14", (.int .w8 .unsigned .machine), "$rhs14"⟩
def k017 : KeyBinding := ⟨⟨l017, 17, 17⟩, 330123012661725, 330123012661725, by rfl, by rfl⟩
def l018 : Local := ⟨"$shortCircuitLeft15", .bool, "$shortCircuitLeft15"⟩
def k018 : KeyBinding := ⟨⟨l018, 18, 18⟩, 7043883131761792356860345365412879587085599020, 7043883131761792356860345365412879587085599020, by rfl, by rfl⟩
def l019 : Local := ⟨"$shortCircuitResult16", .bool, "$shortCircuitResult16"⟩
def k019 : KeyBinding := ⟨⟨l019, 19, 19⟩, 465241436969734623378268951040155728168954300557859, 465241436969734623378268951040155728168954300557859, by rfl, by rfl⟩
def l020 : Local := ⟨"$lhs17", (.int .w8 .unsigned .machine), "$lhs17"⟩
def k020 : KeyBinding := ⟨⟨l020, 20, 20⟩, 330096837839322, 330096837839322, by rfl, by rfl⟩
def l021 : Local := ⟨"$rhs18", (.int .w8 .unsigned .machine), "$rhs18"⟩
def k021 : KeyBinding := ⟨⟨l021, 21, 21⟩, 330123012661729, 330123012661729, by rfl, by rfl⟩
def l022 : Local := ⟨"$shortCircuitLeft19", .bool, "$shortCircuitLeft19"⟩
def k022 : KeyBinding := ⟨⟨l022, 22, 22⟩, 7043883131761792356860345365412879587085599024, 7043883131761792356860345365412879587085599024, by rfl, by rfl⟩
def l023 : Local := ⟨"$shortCircuitResult20", .bool, "$shortCircuitResult20"⟩
def k023 : KeyBinding := ⟨⟨l023, 23, 23⟩, 465241436969734623378268951040155728168954300558110, 465241436969734623378268951040155728168954300558110, by rfl, by rfl⟩
def l024 : Local := ⟨"$lhs21", (.int .w8 .unsigned .machine), "$lhs21"⟩
def k024 : KeyBinding := ⟨⟨l024, 24, 24⟩, 330096837839573, 330096837839573, by rfl, by rfl⟩
def l025 : Local := ⟨"$rhs22", (.int .w8 .unsigned .machine), "$rhs22"⟩
def k025 : KeyBinding := ⟨⟨l025, 25, 25⟩, 330123012661980, 330123012661980, by rfl, by rfl⟩
def l026 : Local := ⟨"$shortCircuitLeft23", .bool, "$shortCircuitLeft23"⟩
def k026 : KeyBinding := ⟨⟨l026, 26, 26⟩, 7043883131761792356860345365412879587085599275, 7043883131761792356860345365412879587085599275, by rfl, by rfl⟩
def l027 : Local := ⟨"$shortCircuitResult24", .bool, "$shortCircuitResult24"⟩
def k027 : KeyBinding := ⟨⟨l027, 27, 27⟩, 465241436969734623378268951040155728168954300558114, 465241436969734623378268951040155728168954300558114, by rfl, by rfl⟩
def l028 : Local := ⟨"$eagerPredicateArgument25", (.int .w8 .unsigned .machine), "$eagerPredicateArgument25"⟩
def k028 : KeyBinding := ⟨⟨l028, 28, 28⟩, 2029225781670821476923467368885477852731767900007781209211517, 2029225781670821476923467368885477852731767900007781209211517, by rfl, by rfl⟩
def l029 : Local := ⟨"$lhs26", (.int .w8 .unsigned .machine), "$lhs26"⟩
def k029 : KeyBinding := ⟨⟨l029, 29, 29⟩, 330096837839578, 330096837839578, by rfl, by rfl⟩
def l030 : Local := ⟨"$rhs27", (.int .w8 .unsigned .machine), "$rhs27"⟩
def k030 : KeyBinding := ⟨⟨l030, 30, 30⟩, 330123012661985, 330123012661985, by rfl, by rfl⟩
def l031 : Local := ⟨"$shortCircuitLeft28", .bool, "$shortCircuitLeft28"⟩
def k031 : KeyBinding := ⟨⟨l031, 31, 31⟩, 7043883131761792356860345365412879587085599280, 7043883131761792356860345365412879587085599280, by rfl, by rfl⟩
def l032 : Local := ⟨"$shortCircuitResult29", .bool, "$shortCircuitResult29"⟩
def k032 : KeyBinding := ⟨⟨l032, 32, 32⟩, 465241436969734623378268951040155728168954300558119, 465241436969734623378268951040155728168954300558119, by rfl, by rfl⟩
def l033 : Local := ⟨"$lhs30", (.int .w8 .unsigned .machine), "$lhs30"⟩
def k033 : KeyBinding := ⟨⟨l033, 33, 33⟩, 330096837839829, 330096837839829, by rfl, by rfl⟩
def l034 : Local := ⟨"$rhs31", (.int .w8 .unsigned .machine), "$rhs31"⟩
def k034 : KeyBinding := ⟨⟨l034, 34, 34⟩, 330123012662236, 330123012662236, by rfl, by rfl⟩
def l035 : Local := ⟨"$shortCircuitLeft32", .bool, "$shortCircuitLeft32"⟩
def k035 : KeyBinding := ⟨⟨l035, 35, 35⟩, 7043883131761792356860345365412879587085599531, 7043883131761792356860345365412879587085599531, by rfl, by rfl⟩
def l036 : Local := ⟨"$shortCircuitResult33", .bool, "$shortCircuitResult33"⟩
def k036 : KeyBinding := ⟨⟨l036, 36, 36⟩, 465241436969734623378268951040155728168954300558370, 465241436969734623378268951040155728168954300558370, by rfl, by rfl⟩
def l037 : Local := ⟨"$equalityLeft34", (.int .w8 .unsigned .machine), "$equalityLeft34"⟩
def k037 : KeyBinding := ⟨⟨l037, 37, 37⟩, 1614356686065124257657072353508533908, 1614356686065124257657072353508533908, by rfl, by rfl⟩
def l038 : Local := ⟨"$equalityRight35", (.int .w8 .unsigned .machine), "$equalityRight35"⟩
def k038 : KeyBinding := ⟨⟨l038, 38, 38⟩, 414889668318736934217869328161320948745, 414889668318736934217869328161320948745, by rfl, by rfl⟩
def l039 : Local := ⟨"$shortCircuitLeft36", .bool, "$shortCircuitLeft36"⟩
def k039 : KeyBinding := ⟨⟨l039, 39, 39⟩, 7043883131761792356860345365412879587085599535, 7043883131761792356860345365412879587085599535, by rfl, by rfl⟩
def l040 : Local := ⟨"$shortCircuitResult37", .bool, "$shortCircuitResult37"⟩
def k040 : KeyBinding := ⟨⟨l040, 40, 40⟩, 465241436969734623378268951040155728168954300558374, 465241436969734623378268951040155728168954300558374, by rfl, by rfl⟩
def l041 : Local := ⟨"$index38", (.int .w64 .unsigned .size), "$index38"⟩
def k041 : KeyBinding := ⟨⟨l041, 41, 41⟩, 21801708294406119600, 21801708294406119600, by rfl, by rfl⟩
def l042 : Local := ⟨"$loadField39", (.int .w8 .unsigned .machine), "$loadField39"⟩
def k042 : KeyBinding := ⟨⟨l042, 42, 42⟩, 95113082924288762226890982689, 95113082924288762226890982689, by rfl, by rfl⟩
def l043 : Local := ⟨"$equalityLeft40", (.int .w8 .unsigned .machine), "$equalityLeft40"⟩
def k043 : KeyBinding := ⟨⟨l043, 43, 43⟩, 1614356686065124257657072353508534161, 1614356686065124257657072353508534161, by rfl, by rfl⟩
def l044 : Local := ⟨"$equalityRight41", (.int .w8 .unsigned .machine), "$equalityRight41"⟩
def k044 : KeyBinding := ⟨⟨l044, 44, 44⟩, 414889668318736934217869328161320948998, 414889668318736934217869328161320948998, by rfl, by rfl⟩
def l045 : Local := ⟨"$shortCircuitLeft42", .bool, "$shortCircuitLeft42"⟩
def k045 : KeyBinding := ⟨⟨l045, 45, 45⟩, 7043883131761792356860345365412879587085599788, 7043883131761792356860345365412879587085599788, by rfl, by rfl⟩
def l046 : Local := ⟨"$shortCircuitResult43", .bool, "$shortCircuitResult43"⟩
def k046 : KeyBinding := ⟨⟨l046, 46, 46⟩, 465241436969734623378268951040155728168954300558627, 465241436969734623378268951040155728168954300558627, by rfl, by rfl⟩
def l047 : Local := ⟨"$lhs44", (.int .w64 .unsigned .size), "$lhs44"⟩
def k047 : KeyBinding := ⟨⟨l047, 47, 47⟩, 330096837840090, 330096837840090, by rfl, by rfl⟩
def l048 : Local := ⟨"$rhs45", (.int .w64 .unsigned .size), "$rhs45"⟩
def k048 : KeyBinding := ⟨⟨l048, 48, 48⟩, 330123012662497, 330123012662497, by rfl, by rfl⟩
def l049 : Local := ⟨"$callArgument46", (.int .w64 .unsigned .size), "$callArgument46"⟩
def k049 : KeyBinding := ⟨⟨l049, 49, 49⟩, 1614312681076809047063739452052891517, 1614312681076809047063739452052891517, by rfl, by rfl⟩
def l050 : Local := ⟨"$callResult47", (.int .w8 .unsigned .machine), "$callResult47"⟩
def k050 : KeyBinding := ⟨⟨l050, 50, 50⟩, 24441137353735740853503286531512, 24441137353735740853503286531512, by rfl, by rfl⟩
def l051 : Local := ⟨"$eagerPredicateArgument48", (.int .w8 .unsigned .machine), "$eagerPredicateArgument48"⟩
def k051 : KeyBinding := ⟨⟨l051, 51, 51⟩, 2029225781670821476923467368885477852731767900007781209212034, 2029225781670821476923467368885477852731767900007781209212034, by rfl, by rfl⟩
def l052 : Local := ⟨"$lhs49", (.int .w8 .unsigned .machine), "$lhs49"⟩
def k052 : KeyBinding := ⟨⟨l052, 52, 52⟩, 330096837840095, 330096837840095, by rfl, by rfl⟩
def l053 : Local := ⟨"$rhs50", (.int .w8 .unsigned .machine), "$rhs50"⟩
def k053 : KeyBinding := ⟨⟨l053, 53, 53⟩, 330123012662749, 330123012662749, by rfl, by rfl⟩
def l054 : Local := ⟨"$shortCircuitLeft51", .bool, "$shortCircuitLeft51"⟩
def k054 : KeyBinding := ⟨⟨l054, 54, 54⟩, 7043883131761792356860345365412879587085600044, 7043883131761792356860345365412879587085600044, by rfl, by rfl⟩
def l055 : Local := ⟨"$shortCircuitResult52", .bool, "$shortCircuitResult52"⟩
def k055 : KeyBinding := ⟨⟨l055, 55, 55⟩, 465241436969734623378268951040155728168954300558883, 465241436969734623378268951040155728168954300558883, by rfl, by rfl⟩
def l056 : Local := ⟨"$lhs53", (.int .w8 .unsigned .machine), "$lhs53"⟩
def k056 : KeyBinding := ⟨⟨l056, 56, 56⟩, 330096837840346, 330096837840346, by rfl, by rfl⟩
def l057 : Local := ⟨"$rhs54", (.int .w8 .unsigned .machine), "$rhs54"⟩
def k057 : KeyBinding := ⟨⟨l057, 57, 57⟩, 330123012662753, 330123012662753, by rfl, by rfl⟩
def l058 : Local := ⟨"$shortCircuitLeft55", .bool, "$shortCircuitLeft55"⟩
def k058 : KeyBinding := ⟨⟨l058, 58, 58⟩, 7043883131761792356860345365412879587085600048, 7043883131761792356860345365412879587085600048, by rfl, by rfl⟩
def l059 : Local := ⟨"$shortCircuitResult56", .bool, "$shortCircuitResult56"⟩
def k059 : KeyBinding := ⟨⟨l059, 59, 59⟩, 465241436969734623378268951040155728168954300558887, 465241436969734623378268951040155728168954300558887, by rfl, by rfl⟩
def l060 : Local := ⟨"$lhs57", (.int .w8 .unsigned .machine), "$lhs57"⟩
def k060 : KeyBinding := ⟨⟨l060, 60, 60⟩, 330096837840350, 330096837840350, by rfl, by rfl⟩
def l061 : Local := ⟨"$rhs58", (.int .w8 .unsigned .machine), "$rhs58"⟩
def k061 : KeyBinding := ⟨⟨l061, 61, 61⟩, 330123012662757, 330123012662757, by rfl, by rfl⟩
def l062 : Local := ⟨"$shortCircuitLeft59", .bool, "$shortCircuitLeft59"⟩
def k062 : KeyBinding := ⟨⟨l062, 62, 62⟩, 7043883131761792356860345365412879587085600052, 7043883131761792356860345365412879587085600052, by rfl, by rfl⟩
def l063 : Local := ⟨"$shortCircuitResult60", .bool, "$shortCircuitResult60"⟩
def k063 : KeyBinding := ⟨⟨l063, 63, 63⟩, 465241436969734623378268951040155728168954300559138, 465241436969734623378268951040155728168954300559138, by rfl, by rfl⟩
def l064 : Local := ⟨"$lhs61", (.int .w8 .unsigned .machine), "$lhs61"⟩
def k064 : KeyBinding := ⟨⟨l064, 64, 64⟩, 330096837840601, 330096837840601, by rfl, by rfl⟩
def l065 : Local := ⟨"$rhs62", (.int .w8 .unsigned .machine), "$rhs62"⟩
def k065 : KeyBinding := ⟨⟨l065, 65, 65⟩, 330123012663008, 330123012663008, by rfl, by rfl⟩
def l066 : Local := ⟨"$compoundPlace63", (.int .w64 .unsigned .size), "$compoundPlace63"⟩
def k066 : KeyBinding := ⟨⟨l066, 66, 66⟩, 414878657837218568599618539331819793128, 414878657837218568599618539331819793128, by rfl, by rfl⟩
def l067 : Local := ⟨"$assignmentRhs64", (.int .w64 .unsigned .size), "$assignmentRhs64"⟩
def k067 : KeyBinding := ⟨⟨l067, 67, 67⟩, 414867776532086950764889986999425775877, 414867776532086950764889986999425775877, by rfl, by rfl⟩
def lc00 : List (Local × Nat) := [(l000, 0), (l001, 1), (l002, 2), (l003, 3), (l004, 4), (l005, 5), (l006, 6), (l007, 7)]
def hc00 : List KeyBinding := [k000, k001, k002, k003, k004, k005, k006, k007]
def ks00 : List KeyBinding := [k000, k001, k002, k003, k004, k005, k006, k007]
theorem fast00 : hc00.foldlM keyedStep [] = .ok ks00 := by rfl
theorem bindCut00 (tail : List (Local × Nat)) :
    (lc00 ++ tail).foldl bindingStep [] = tail.foldl bindingStep (ks00.map KeyBinding.value) := by
  simpa only [List.map_nil] using keyedCut lc00 tail hc00 [] ks00 (by rfl) fast00
def lc01 : List (Local × Nat) := [(l008, 8), (l009, 9), (l010, 10), (l011, 11), (l012, 12), (l013, 13), (l014, 14), (l015, 15)]
def hc01 : List KeyBinding := [k008, k009, k010, k011, k012, k013, k014, k015]
def ks01 : List KeyBinding := [k000, k001, k002, k003, k004, k005, k006, k007, k008, k009, k010, k011, k012, k013, k014, k015]
theorem fast01 : hc01.foldlM keyedStep ks00 = .ok ks01 := by rfl
theorem bindCut01 (tail : List (Local × Nat)) :
    (lc01 ++ tail).foldl bindingStep (ks00.map KeyBinding.value) = tail.foldl bindingStep (ks01.map KeyBinding.value) := by
  simpa only [List.map_nil] using keyedCut lc01 tail hc01 ks00 ks01 (by rfl) fast01
def lc02 : List (Local × Nat) := [(l016, 16), (l017, 17), (l018, 18), (l019, 19), (l020, 20), (l021, 21), (l022, 22), (l023, 23)]
def hc02 : List KeyBinding := [k016, k017, k018, k019, k020, k021, k022, k023]
def ks02 : List KeyBinding := [k000, k001, k002, k003, k004, k005, k006, k007, k008, k009, k010, k011, k012, k013, k014, k015, k016, k017, k018, k019, k020, k021, k022, k023]
theorem fast02 : hc02.foldlM keyedStep ks01 = .ok ks02 := by rfl
theorem bindCut02 (tail : List (Local × Nat)) :
    (lc02 ++ tail).foldl bindingStep (ks01.map KeyBinding.value) = tail.foldl bindingStep (ks02.map KeyBinding.value) := by
  simpa only [List.map_nil] using keyedCut lc02 tail hc02 ks01 ks02 (by rfl) fast02
def lc03 : List (Local × Nat) := [(l024, 24), (l025, 25), (l026, 26), (l027, 27), (l028, 28), (l029, 29), (l030, 30), (l031, 31)]
def hc03 : List KeyBinding := [k024, k025, k026, k027, k028, k029, k030, k031]
def ks03 : List KeyBinding := [k000, k001, k002, k003, k004, k005, k006, k007, k008, k009, k010, k011, k012, k013, k014, k015, k016, k017, k018, k019, k020, k021, k022, k023, k024, k025, k026, k027, k028, k029, k030, k031]
theorem fast03 : hc03.foldlM keyedStep ks02 = .ok ks03 := by rfl
theorem bindCut03 (tail : List (Local × Nat)) :
    (lc03 ++ tail).foldl bindingStep (ks02.map KeyBinding.value) = tail.foldl bindingStep (ks03.map KeyBinding.value) := by
  simpa only [List.map_nil] using keyedCut lc03 tail hc03 ks02 ks03 (by rfl) fast03
def lc04 : List (Local × Nat) := [(l032, 32), (l033, 33), (l034, 34), (l035, 35), (l036, 36), (l037, 37), (l038, 38), (l039, 39)]
def hc04 : List KeyBinding := [k032, k033, k034, k035, k036, k037, k038, k039]
def ks04 : List KeyBinding := [k000, k001, k002, k003, k004, k005, k006, k007, k008, k009, k010, k011, k012, k013, k014, k015, k016, k017, k018, k019, k020, k021, k022, k023, k024, k025, k026, k027, k028, k029, k030, k031, k032, k033, k034, k035, k036, k037, k038, k039]
theorem fast04 : hc04.foldlM keyedStep ks03 = .ok ks04 := by rfl
theorem bindCut04 (tail : List (Local × Nat)) :
    (lc04 ++ tail).foldl bindingStep (ks03.map KeyBinding.value) = tail.foldl bindingStep (ks04.map KeyBinding.value) := by
  simpa only [List.map_nil] using keyedCut lc04 tail hc04 ks03 ks04 (by rfl) fast04
def lc05 : List (Local × Nat) := [(l040, 40), (l041, 41), (l042, 42), (l043, 43), (l044, 44), (l045, 45), (l046, 46), (l047, 47)]
def hc05 : List KeyBinding := [k040, k041, k042, k043, k044, k045, k046, k047]
def ks05 : List KeyBinding := [k000, k001, k002, k003, k004, k005, k006, k007, k008, k009, k010, k011, k012, k013, k014, k015, k016, k017, k018, k019, k020, k021, k022, k023, k024, k025, k026, k027, k028, k029, k030, k031, k032, k033, k034, k035, k036, k037, k038, k039, k040, k041, k042, k043, k044, k045, k046, k047]
theorem fast05 : hc05.foldlM keyedStep ks04 = .ok ks05 := by rfl
theorem bindCut05 (tail : List (Local × Nat)) :
    (lc05 ++ tail).foldl bindingStep (ks04.map KeyBinding.value) = tail.foldl bindingStep (ks05.map KeyBinding.value) := by
  simpa only [List.map_nil] using keyedCut lc05 tail hc05 ks04 ks05 (by rfl) fast05
def lc06 : List (Local × Nat) := [(l048, 48), (l049, 49), (l050, 50), (l051, 51), (l052, 52), (l053, 53), (l054, 54), (l055, 55)]
def hc06 : List KeyBinding := [k048, k049, k050, k051, k052, k053, k054, k055]
def ks06 : List KeyBinding := [k000, k001, k002, k003, k004, k005, k006, k007, k008, k009, k010, k011, k012, k013, k014, k015, k016, k017, k018, k019, k020, k021, k022, k023, k024, k025, k026, k027, k028, k029, k030, k031, k032, k033, k034, k035, k036, k037, k038, k039, k040, k041, k042, k043, k044, k045, k046, k047, k048, k049, k050, k051, k052, k053, k054, k055]
theorem fast06 : hc06.foldlM keyedStep ks05 = .ok ks06 := by rfl
theorem bindCut06 (tail : List (Local × Nat)) :
    (lc06 ++ tail).foldl bindingStep (ks05.map KeyBinding.value) = tail.foldl bindingStep (ks06.map KeyBinding.value) := by
  simpa only [List.map_nil] using keyedCut lc06 tail hc06 ks05 ks06 (by rfl) fast06
def lc07 : List (Local × Nat) := [(l056, 56), (l057, 57), (l058, 58), (l059, 59), (l060, 60), (l061, 61), (l062, 62), (l063, 63)]
def hc07 : List KeyBinding := [k056, k057, k058, k059, k060, k061, k062, k063]
def ks07 : List KeyBinding := [k000, k001, k002, k003, k004, k005, k006, k007, k008, k009, k010, k011, k012, k013, k014, k015, k016, k017, k018, k019, k020, k021, k022, k023, k024, k025, k026, k027, k028, k029, k030, k031, k032, k033, k034, k035, k036, k037, k038, k039, k040, k041, k042, k043, k044, k045, k046, k047, k048, k049, k050, k051, k052, k053, k054, k055, k056, k057, k058, k059, k060, k061, k062, k063]
theorem fast07 : hc07.foldlM keyedStep ks06 = .ok ks07 := by rfl
theorem bindCut07 (tail : List (Local × Nat)) :
    (lc07 ++ tail).foldl bindingStep (ks06.map KeyBinding.value) = tail.foldl bindingStep (ks07.map KeyBinding.value) := by
  simpa only [List.map_nil] using keyedCut lc07 tail hc07 ks06 ks07 (by rfl) fast07
def lc08 : List (Local × Nat) := [(l064, 64), (l065, 65), (l066, 66), (l067, 67)]
def hc08 : List KeyBinding := [k064, k065, k066, k067]
def ks08 : List KeyBinding := [k000, k001, k002, k003, k004, k005, k006, k007, k008, k009, k010, k011, k012, k013, k014, k015, k016, k017, k018, k019, k020, k021, k022, k023, k024, k025, k026, k027, k028, k029, k030, k031, k032, k033, k034, k035, k036, k037, k038, k039, k040, k041, k042, k043, k044, k045, k046, k047, k048, k049, k050, k051, k052, k053, k054, k055, k056, k057, k058, k059, k060, k061, k062, k063, k064, k065, k066, k067]
theorem fast08 : hc08.foldlM keyedStep ks07 = .ok ks08 := by rfl
theorem bindCut08 (tail : List (Local × Nat)) :
    (lc08 ++ tail).foldl bindingStep (ks07.map KeyBinding.value) = tail.foldl bindingStep (ks08.map KeyBinding.value) := by
  simpa only [List.map_nil] using keyedCut lc08 tail hc08 ks07 ks08 (by rfl) fast08
theorem indexed_eq : fn_945.locals.zipIdx = (lc00 ++ (lc01 ++ (lc02 ++ (lc03 ++ (lc04 ++ (lc05 ++ (lc06 ++ (lc07 ++ (lc08 ++ []))))))))) := by rfl
theorem bindings_eq : fn_945.locals.zipIdx.foldl bindingStep [] = ks08.map KeyBinding.value := by
  rw [indexed_eq]
  rw [bindCut00, bindCut01, bindCut02, bindCut03, bindCut04, bindCut05, bindCut06, bindCut07, bindCut08]
  rfl
end CheckCost.Contract.Frames.F08
