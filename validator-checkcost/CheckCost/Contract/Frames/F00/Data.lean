import CheckCost.Contract.Keyed
set_option maxRecDepth 65536
set_option maxHeartbeats 0
open Validator.Showcase.FragmentV1 LaserFragment

-- @ref LLP 0010.002#2-choices — verified numeric root search; no hash injectivity assumption.
namespace CheckCost.Contract.Frames.F00
open CheckCost.Contract
def l000 : Local := ⟨"begin@4967", (.int .w64 .unsigned .size), "begin@4967"⟩
def k000 : KeyBinding := ⟨⟨l000, 0, 0⟩, 1743146701863288758895914, 1743146701863288758895914, by rfl, by rfl⟩
def l001 : Local := ⟨"finish@4980", (.int .w64 .unsigned .size), "finish@4980"⟩
def k001 : KeyBinding := ⟨⟨l001, 1, 1⟩, 453036352795432993101070754, 453036352795432993101070754, by rfl, by rfl⟩
def l002 : Local := ⟨"$initializer0", (.int .w64 .unsigned .size), "$initializer0"⟩
def k002 : KeyBinding := ⟨⟨l002, 2, 2⟩, 24443091956014197836610526494470, 24443091956014197836610526494470, by rfl, by rfl⟩
def l003 : Local := ⟨"end@5014", (.int .w64 .unsigned .size), "end@5014"⟩
def k003 : KeyBinding := ⟨⟨l003, 3, 3⟩, 26616462978575212874, 26616462978575212874, by rfl, by rfl⟩
def l004 : Local := ⟨"$lhs1", (.int .w64 .unsigned .size), "$lhs1"⟩
def k004 : KeyBinding := ⟨⟨l004, 4, 4⟩, 1284423493538, 1284423493538, by rfl, by rfl⟩
def l005 : Local := ⟨"$rhs2", (.int .w64 .unsigned .size), "$rhs2"⟩
def k005 : KeyBinding := ⟨⟨l005, 5, 5⟩, 1284525341097, 1284525341097, by rfl, by rfl⟩
def l006 : Local := ⟨"$lhs3", (.int .w64 .unsigned .size), "$lhs3"⟩
def k006 : KeyBinding := ⟨⟨l006, 6, 6⟩, 1284423493540, 1284423493540, by rfl, by rfl⟩
def l007 : Local := ⟨"$rhs4", (.int .w64 .unsigned .size), "$rhs4"⟩
def k007 : KeyBinding := ⟨⟨l007, 7, 7⟩, 1284525341099, 1284525341099, by rfl, by rfl⟩
def l008 : Local := ⟨"$index5", (.int .w64 .unsigned .size), "$index5"⟩
def k008 : KeyBinding := ⟨⟨l008, 8, 8⟩, 84831549783681401, 84831549783681401, by rfl, by rfl⟩
def l009 : Local := ⟨"$loadField6", (.int .w8 .unsigned .machine), "$loadField6"⟩
def k009 : KeyBinding := ⟨⟨l009, 9, 9⟩, 370089816826026312166890986, 370089816826026312166890986, by rfl, by rfl⟩
def l010 : Local := ⟨"$initializer7", (.int .w8 .unsigned .machine), "$initializer7"⟩
def k010 : KeyBinding := ⟨⟨l010, 10, 10⟩, 24443091956014197836610526494477, 24443091956014197836610526494477, by rfl, by rfl⟩
def l011 : Local := ⟨"c@5140", (.int .w8 .unsigned .machine), "c@5140"⟩
def k011 : KeyBinding := ⟨⟨l011, 11, 11⟩, 400536777341556, 400536777341556, by rfl, by rfl⟩
def l012 : Local := ⟨"$equalityLeft8", (.int .w8 .unsigned .machine), "$equalityLeft8"⟩
def k012 : KeyBinding := ⟨⟨l012, 12, 12⟩, 6281543525545230574541137562290020, 6281543525545230574541137562290020, by rfl, by rfl⟩
def l013 : Local := ⟨"$equalityRight9", (.int .w8 .unsigned .machine), "$equalityRight9"⟩
def k013 : KeyBinding := ⟨⟨l013, 13, 13⟩, 1614356686065124257657079097903972569, 1614356686065124257657079097903972569, by rfl, by rfl⟩
def l014 : Local := ⟨"$shortCircuitLeft10", .bool, "$shortCircuitLeft10"⟩
def k014 : KeyBinding := ⟨⟨l014, 14, 14⟩, 7043883131761792356860345365412879587085599015, 7043883131761792356860345365412879587085599015, by rfl, by rfl⟩
def l015 : Local := ⟨"$shortCircuitResult11", .bool, "$shortCircuitResult11"⟩
def k015 : KeyBinding := ⟨⟨l015, 15, 15⟩, 465241436969734623378268951040155728168954300557854, 465241436969734623378268951040155728168954300557854, by rfl, by rfl⟩
def l016 : Local := ⟨"$lhs12", (.int .w8 .unsigned .machine), "$lhs12"⟩
def k016 : KeyBinding := ⟨⟨l016, 16, 16⟩, 330096837839317, 330096837839317, by rfl, by rfl⟩
def l017 : Local := ⟨"$rhs13", (.int .w8 .unsigned .machine), "$rhs13"⟩
def k017 : KeyBinding := ⟨⟨l017, 17, 17⟩, 330123012661724, 330123012661724, by rfl, by rfl⟩
def l018 : Local := ⟨"$shortCircuitLeft14", .bool, "$shortCircuitLeft14"⟩
def k018 : KeyBinding := ⟨⟨l018, 18, 18⟩, 7043883131761792356860345365412879587085599019, 7043883131761792356860345365412879587085599019, by rfl, by rfl⟩
def l019 : Local := ⟨"$shortCircuitResult15", .bool, "$shortCircuitResult15"⟩
def k019 : KeyBinding := ⟨⟨l019, 19, 19⟩, 465241436969734623378268951040155728168954300557858, 465241436969734623378268951040155728168954300557858, by rfl, by rfl⟩
def l020 : Local := ⟨"$lhs16", (.int .w8 .unsigned .machine), "$lhs16"⟩
def k020 : KeyBinding := ⟨⟨l020, 20, 20⟩, 330096837839321, 330096837839321, by rfl, by rfl⟩
def l021 : Local := ⟨"$rhs17", (.int .w8 .unsigned .machine), "$rhs17"⟩
def k021 : KeyBinding := ⟨⟨l021, 21, 21⟩, 330123012661728, 330123012661728, by rfl, by rfl⟩
def l022 : Local := ⟨"$compoundPlace18", (.int .w64 .unsigned .size), "$compoundPlace18"⟩
def k022 : KeyBinding := ⟨⟨l022, 22, 22⟩, 414878657837218568599618539331819791848, 414878657837218568599618539331819791848, by rfl, by rfl⟩
def l023 : Local := ⟨"$assignmentRhs19", (.int .w64 .unsigned .size), "$assignmentRhs19"⟩
def k023 : KeyBinding := ⟨⟨l023, 23, 23⟩, 414867776532086950764889986999425774597, 414867776532086950764889986999425774597, by rfl, by rfl⟩
def l024 : Local := ⟨"$lhs20", (.int .w64 .unsigned .size), "$lhs20"⟩
def k024 : KeyBinding := ⟨⟨l024, 24, 24⟩, 330096837839572, 330096837839572, by rfl, by rfl⟩
def l025 : Local := ⟨"$lhs21", (.int .w64 .unsigned .size), "$lhs21"⟩
def k025 : KeyBinding := ⟨⟨l025, 25, 25⟩, 330096837839573, 330096837839573, by rfl, by rfl⟩
def l026 : Local := ⟨"$rhs22", (.int .w64 .unsigned .size), "$rhs22"⟩
def k026 : KeyBinding := ⟨⟨l026, 26, 26⟩, 330123012661980, 330123012661980, by rfl, by rfl⟩
def l027 : Local := ⟨"$rhs23", (.int .w64 .unsigned .size), "$rhs23"⟩
def k027 : KeyBinding := ⟨⟨l027, 27, 27⟩, 330123012661981, 330123012661981, by rfl, by rfl⟩
def l028 : Local := ⟨"$shortCircuitLeft24", .bool, "$shortCircuitLeft24"⟩
def k028 : KeyBinding := ⟨⟨l028, 28, 28⟩, 7043883131761792356860345365412879587085599276, 7043883131761792356860345365412879587085599276, by rfl, by rfl⟩
def l029 : Local := ⟨"$shortCircuitResult25", .bool, "$shortCircuitResult25"⟩
def k029 : KeyBinding := ⟨⟨l029, 29, 29⟩, 465241436969734623378268951040155728168954300558115, 465241436969734623378268951040155728168954300558115, by rfl, by rfl⟩
def l030 : Local := ⟨"$lhs26", (.int .w64 .unsigned .size), "$lhs26"⟩
def k030 : KeyBinding := ⟨⟨l030, 30, 30⟩, 330096837839578, 330096837839578, by rfl, by rfl⟩
def l031 : Local := ⟨"$rhs27", (.int .w64 .unsigned .size), "$rhs27"⟩
def k031 : KeyBinding := ⟨⟨l031, 31, 31⟩, 330123012661985, 330123012661985, by rfl, by rfl⟩
def l032 : Local := ⟨"$index28", (.int .w64 .unsigned .size), "$index28"⟩
def k032 : KeyBinding := ⟨⟨l032, 32, 32⟩, 21801708294406119343, 21801708294406119343, by rfl, by rfl⟩
def l033 : Local := ⟨"$loadField29", (.int .w8 .unsigned .machine), "$loadField29"⟩
def k033 : KeyBinding := ⟨⟨l033, 33, 33⟩, 95113082924288762226890982432, 95113082924288762226890982432, by rfl, by rfl⟩
def l034 : Local := ⟨"$equalityLeft30", (.int .w8 .unsigned .machine), "$equalityLeft30"⟩
def k034 : KeyBinding := ⟨⟨l034, 34, 34⟩, 1614356686065124257657072353508533904, 1614356686065124257657072353508533904, by rfl, by rfl⟩
def l035 : Local := ⟨"$equalityRight31", (.int .w8 .unsigned .machine), "$equalityRight31"⟩
def k035 : KeyBinding := ⟨⟨l035, 35, 35⟩, 414889668318736934217869328161320948741, 414889668318736934217869328161320948741, by rfl, by rfl⟩
def l036 : Local := ⟨"$shortCircuitLeft32", .bool, "$shortCircuitLeft32"⟩
def k036 : KeyBinding := ⟨⟨l036, 36, 36⟩, 7043883131761792356860345365412879587085599531, 7043883131761792356860345365412879587085599531, by rfl, by rfl⟩
def l037 : Local := ⟨"$shortCircuitResult33", .bool, "$shortCircuitResult33"⟩
def k037 : KeyBinding := ⟨⟨l037, 37, 37⟩, 465241436969734623378268951040155728168954300558370, 465241436969734623378268951040155728168954300558370, by rfl, by rfl⟩
def l038 : Local := ⟨"$equalityLeft34", (.int .w8 .unsigned .machine), "$equalityLeft34"⟩
def k038 : KeyBinding := ⟨⟨l038, 38, 38⟩, 1614356686065124257657072353508533908, 1614356686065124257657072353508533908, by rfl, by rfl⟩
def l039 : Local := ⟨"$equalityRight35", (.int .w8 .unsigned .machine), "$equalityRight35"⟩
def k039 : KeyBinding := ⟨⟨l039, 39, 39⟩, 414889668318736934217869328161320948745, 414889668318736934217869328161320948745, by rfl, by rfl⟩
def l040 : Local := ⟨"$shortCircuitLeft36", .bool, "$shortCircuitLeft36"⟩
def k040 : KeyBinding := ⟨⟨l040, 40, 40⟩, 7043883131761792356860345365412879587085599535, 7043883131761792356860345365412879587085599535, by rfl, by rfl⟩
def l041 : Local := ⟨"$shortCircuitResult37", .bool, "$shortCircuitResult37"⟩
def k041 : KeyBinding := ⟨⟨l041, 41, 41⟩, 465241436969734623378268951040155728168954300558374, 465241436969734623378268951040155728168954300558374, by rfl, by rfl⟩
def l042 : Local := ⟨"$equalityLeft38", (.int .w8 .unsigned .machine), "$equalityLeft38"⟩
def k042 : KeyBinding := ⟨⟨l042, 42, 42⟩, 1614356686065124257657072353508533912, 1614356686065124257657072353508533912, by rfl, by rfl⟩
def l043 : Local := ⟨"$equalityRight39", (.int .w8 .unsigned .machine), "$equalityRight39"⟩
def k043 : KeyBinding := ⟨⟨l043, 43, 43⟩, 414889668318736934217869328161320948749, 414889668318736934217869328161320948749, by rfl, by rfl⟩
def l044 : Local := ⟨"$compoundPlace40", (.int .w64 .unsigned .size), "$compoundPlace40"⟩
def k044 : KeyBinding := ⟨⟨l044, 44, 44⟩, 414878657837218568599618539331819792611, 414878657837218568599618539331819792611, by rfl, by rfl⟩
def l045 : Local := ⟨"$assignmentRhs41", (.int .w64 .unsigned .size), "$assignmentRhs41"⟩
def k045 : KeyBinding := ⟨⟨l045, 45, 45⟩, 414867776532086950764889986999425775360, 414867776532086950764889986999425775360, by rfl, by rfl⟩
def l046 : Local := ⟨"$lhs42", (.int .w64 .unsigned .size), "$lhs42"⟩
def k046 : KeyBinding := ⟨⟨l046, 46, 46⟩, 330096837840088, 330096837840088, by rfl, by rfl⟩
def l047 : Local := ⟨"$lhs43", (.int .w64 .unsigned .size), "$lhs43"⟩
def k047 : KeyBinding := ⟨⟨l047, 47, 47⟩, 330096837840089, 330096837840089, by rfl, by rfl⟩
def l048 : Local := ⟨"$rhs44", (.int .w64 .unsigned .size), "$rhs44"⟩
def k048 : KeyBinding := ⟨⟨l048, 48, 48⟩, 330123012662496, 330123012662496, by rfl, by rfl⟩
def l049 : Local := ⟨"$rhs45", (.int .w64 .unsigned .size), "$rhs45"⟩
def k049 : KeyBinding := ⟨⟨l049, 49, 49⟩, 330123012662497, 330123012662497, by rfl, by rfl⟩
def l050 : Local := ⟨"$lhs46", (.int .w64 .unsigned .size), "$lhs46"⟩
def k050 : KeyBinding := ⟨⟨l050, 50, 50⟩, 330096837840092, 330096837840092, by rfl, by rfl⟩
def l051 : Local := ⟨"$rhs47", (.int .w64 .unsigned .size), "$rhs47"⟩
def k051 : KeyBinding := ⟨⟨l051, 51, 51⟩, 330123012662499, 330123012662499, by rfl, by rfl⟩
def l052 : Local := ⟨"$index48", (.int .w64 .unsigned .size), "$index48"⟩
def k052 : KeyBinding := ⟨⟨l052, 52, 52⟩, 21801708294406119857, 21801708294406119857, by rfl, by rfl⟩
def l053 : Local := ⟨"$loadField49", (.int .w8 .unsigned .machine), "$loadField49"⟩
def k053 : KeyBinding := ⟨⟨l053, 53, 53⟩, 95113082924288762226890982946, 95113082924288762226890982946, by rfl, by rfl⟩
def l054 : Local := ⟨"$initializer50", (.int .w8 .unsigned .machine), "$initializer50"⟩
def k054 : KeyBinding := ⟨⟨l054, 54, 54⟩, 6281874632695648844008905309080124, 6281874632695648844008905309080124, by rfl, by rfl⟩
def l055 : Local := ⟨"a@5374", (.int .w8 .unsigned .machine), "a@5374"⟩
def k055 : KeyBinding := ⟨⟨l055, 55, 55⟩, 398294467688315, 398294467688315, by rfl, by rfl⟩
def l056 : Local := ⟨"$lhs51", (.int .w64 .unsigned .size), "$lhs51"⟩
def k056 : KeyBinding := ⟨⟨l056, 56, 56⟩, 330096837840344, 330096837840344, by rfl, by rfl⟩
def l057 : Local := ⟨"$rhs52", (.int .w64 .unsigned .size), "$rhs52"⟩
def k057 : KeyBinding := ⟨⟨l057, 57, 57⟩, 330123012662751, 330123012662751, by rfl, by rfl⟩
def l058 : Local := ⟨"$index53", (.int .w64 .unsigned .size), "$index53"⟩
def k058 : KeyBinding := ⟨⟨l058, 58, 58⟩, 21801708294406120109, 21801708294406120109, by rfl, by rfl⟩
def l059 : Local := ⟨"$loadField54", (.int .w8 .unsigned .machine), "$loadField54"⟩
def k059 : KeyBinding := ⟨⟨l059, 59, 59⟩, 95113082924288762226890983198, 95113082924288762226890983198, by rfl, by rfl⟩
def l060 : Local := ⟨"$initializer55", (.int .w8 .unsigned .machine), "$initializer55"⟩
def k060 : KeyBinding := ⟨⟨l060, 60, 60⟩, 6281874632695648844008905309080129, 6281874632695648844008905309080129, by rfl, by rfl⟩
def l061 : Local := ⟨"d@5399", (.int .w8 .unsigned .machine), "d@5399"⟩
def k061 : KeyBinding := ⟨⟨l061, 61, 61⟩, 401657932368005, 401657932368005, by rfl, by rfl⟩
def l062 : Local := ⟨"$equalityLeft56", (.int .w8 .unsigned .machine), "$equalityLeft56"⟩
def k062 : KeyBinding := ⟨⟨l062, 62, 62⟩, 1614356686065124257657072353508534424, 1614356686065124257657072353508534424, by rfl, by rfl⟩
def l063 : Local := ⟨"$equalityRight57", (.int .w8 .unsigned .machine), "$equalityRight57"⟩
def k063 : KeyBinding := ⟨⟨l063, 63, 63⟩, 414889668318736934217869328161320949261, 414889668318736934217869328161320949261, by rfl, by rfl⟩
def l064 : Local := ⟨"$shortCircuitLeft58", .bool, "$shortCircuitLeft58"⟩
def k064 : KeyBinding := ⟨⟨l064, 64, 64⟩, 7043883131761792356860345365412879587085600051, 7043883131761792356860345365412879587085600051, by rfl, by rfl⟩
def l065 : Local := ⟨"$shortCircuitResult59", .bool, "$shortCircuitResult59"⟩
def k065 : KeyBinding := ⟨⟨l065, 65, 65⟩, 465241436969734623378268951040155728168954300558890, 465241436969734623378268951040155728168954300558890, by rfl, by rfl⟩
def l066 : Local := ⟨"$equalityLeft60", (.int .w8 .unsigned .machine), "$equalityLeft60"⟩
def k066 : KeyBinding := ⟨⟨l066, 66, 66⟩, 1614356686065124257657072353508534675, 1614356686065124257657072353508534675, by rfl, by rfl⟩
def l067 : Local := ⟨"$equalityRight61", (.int .w8 .unsigned .machine), "$equalityRight61"⟩
def k067 : KeyBinding := ⟨⟨l067, 67, 67⟩, 414889668318736934217869328161320949512, 414889668318736934217869328161320949512, by rfl, by rfl⟩
def l068 : Local := ⟨"$shortCircuitLeft62", .bool, "$shortCircuitLeft62"⟩
def k068 : KeyBinding := ⟨⟨l068, 68, 68⟩, 7043883131761792356860345365412879587085600302, 7043883131761792356860345365412879587085600302, by rfl, by rfl⟩
def l069 : Local := ⟨"$shortCircuitResult63", .bool, "$shortCircuitResult63"⟩
def k069 : KeyBinding := ⟨⟨l069, 69, 69⟩, 465241436969734623378268951040155728168954300559141, 465241436969734623378268951040155728168954300559141, by rfl, by rfl⟩
def l070 : Local := ⟨"$equalityLeft64", (.int .w8 .unsigned .machine), "$equalityLeft64"⟩
def k070 : KeyBinding := ⟨⟨l070, 70, 70⟩, 1614356686065124257657072353508534679, 1614356686065124257657072353508534679, by rfl, by rfl⟩
def l071 : Local := ⟨"$equalityRight65", (.int .w8 .unsigned .machine), "$equalityRight65"⟩
def k071 : KeyBinding := ⟨⟨l071, 71, 71⟩, 414889668318736934217869328161320949516, 414889668318736934217869328161320949516, by rfl, by rfl⟩
def l072 : Local := ⟨"$shortCircuitLeft66", .bool, "$shortCircuitLeft66"⟩
def k072 : KeyBinding := ⟨⟨l072, 72, 72⟩, 7043883131761792356860345365412879587085600306, 7043883131761792356860345365412879587085600306, by rfl, by rfl⟩
def l073 : Local := ⟨"$shortCircuitResult67", .bool, "$shortCircuitResult67"⟩
def k073 : KeyBinding := ⟨⟨l073, 73, 73⟩, 465241436969734623378268951040155728168954300559145, 465241436969734623378268951040155728168954300559145, by rfl, by rfl⟩
def l074 : Local := ⟨"$equalityLeft68", (.int .w8 .unsigned .machine), "$equalityLeft68"⟩
def k074 : KeyBinding := ⟨⟨l074, 74, 74⟩, 1614356686065124257657072353508534683, 1614356686065124257657072353508534683, by rfl, by rfl⟩
def l075 : Local := ⟨"$equalityRight69", (.int .w8 .unsigned .machine), "$equalityRight69"⟩
def k075 : KeyBinding := ⟨⟨l075, 75, 75⟩, 414889668318736934217869328161320949520, 414889668318736934217869328161320949520, by rfl, by rfl⟩
def l076 : Local := ⟨"$shortCircuitLeft70", .bool, "$shortCircuitLeft70"⟩
def k076 : KeyBinding := ⟨⟨l076, 76, 76⟩, 7043883131761792356860345365412879587085600557, 7043883131761792356860345365412879587085600557, by rfl, by rfl⟩
def l077 : Local := ⟨"$shortCircuitResult71", .bool, "$shortCircuitResult71"⟩
def k077 : KeyBinding := ⟨⟨l077, 77, 77⟩, 465241436969734623378268951040155728168954300559396, 465241436969734623378268951040155728168954300559396, by rfl, by rfl⟩
def l078 : Local := ⟨"$equalityLeft72", (.int .w8 .unsigned .machine), "$equalityLeft72"⟩
def k078 : KeyBinding := ⟨⟨l078, 78, 78⟩, 1614356686065124257657072353508534934, 1614356686065124257657072353508534934, by rfl, by rfl⟩
def l079 : Local := ⟨"$equalityRight73", (.int .w8 .unsigned .machine), "$equalityRight73"⟩
def k079 : KeyBinding := ⟨⟨l079, 79, 79⟩, 414889668318736934217869328161320949771, 414889668318736934217869328161320949771, by rfl, by rfl⟩
def l080 : Local := ⟨"$shortCircuitLeft74", .bool, "$shortCircuitLeft74"⟩
def k080 : KeyBinding := ⟨⟨l080, 80, 80⟩, 7043883131761792356860345365412879587085600561, 7043883131761792356860345365412879587085600561, by rfl, by rfl⟩
def l081 : Local := ⟨"$shortCircuitResult75", .bool, "$shortCircuitResult75"⟩
def k081 : KeyBinding := ⟨⟨l081, 81, 81⟩, 465241436969734623378268951040155728168954300559400, 465241436969734623378268951040155728168954300559400, by rfl, by rfl⟩
def l082 : Local := ⟨"$lhs76", (.int .w8 .unsigned .machine), "$lhs76"⟩
def k082 : KeyBinding := ⟨⟨l082, 82, 82⟩, 330096837840863, 330096837840863, by rfl, by rfl⟩
def l083 : Local := ⟨"$rhs77", (.int .w8 .unsigned .machine), "$rhs77"⟩
def k083 : KeyBinding := ⟨⟨l083, 83, 83⟩, 330123012663270, 330123012663270, by rfl, by rfl⟩
def l084 : Local := ⟨"$shortCircuitLeft78", .bool, "$shortCircuitLeft78"⟩
def k084 : KeyBinding := ⟨⟨l084, 84, 84⟩, 7043883131761792356860345365412879587085600565, 7043883131761792356860345365412879587085600565, by rfl, by rfl⟩
def l085 : Local := ⟨"$shortCircuitResult79", .bool, "$shortCircuitResult79"⟩
def k085 : KeyBinding := ⟨⟨l085, 85, 85⟩, 465241436969734623378268951040155728168954300559404, 465241436969734623378268951040155728168954300559404, by rfl, by rfl⟩
def l086 : Local := ⟨"$lhs80", (.int .w8 .unsigned .machine), "$lhs80"⟩
def k086 : KeyBinding := ⟨⟨l086, 86, 86⟩, 330096837841114, 330096837841114, by rfl, by rfl⟩
def l087 : Local := ⟨"$rhs81", (.int .w8 .unsigned .machine), "$rhs81"⟩
def k087 : KeyBinding := ⟨⟨l087, 87, 87⟩, 330123012663521, 330123012663521, by rfl, by rfl⟩
def l088 : Local := ⟨"$shortCircuitLeft82", .bool, "$shortCircuitLeft82"⟩
def k088 : KeyBinding := ⟨⟨l088, 88, 88⟩, 7043883131761792356860345365412879587085600816, 7043883131761792356860345365412879587085600816, by rfl, by rfl⟩
def l089 : Local := ⟨"$shortCircuitResult83", .bool, "$shortCircuitResult83"⟩
def k089 : KeyBinding := ⟨⟨l089, 89, 89⟩, 465241436969734623378268951040155728168954300559655, 465241436969734623378268951040155728168954300559655, by rfl, by rfl⟩
def l090 : Local := ⟨"$equalityLeft84", (.int .w8 .unsigned .machine), "$equalityLeft84"⟩
def k090 : KeyBinding := ⟨⟨l090, 90, 90⟩, 1614356686065124257657072353508535193, 1614356686065124257657072353508535193, by rfl, by rfl⟩
def l091 : Local := ⟨"$equalityRight85", (.int .w8 .unsigned .machine), "$equalityRight85"⟩
def k091 : KeyBinding := ⟨⟨l091, 91, 91⟩, 414889668318736934217869328161320950030, 414889668318736934217869328161320950030, by rfl, by rfl⟩
def l092 : Local := ⟨"$shortCircuitLeft86", .bool, "$shortCircuitLeft86"⟩
def k092 : KeyBinding := ⟨⟨l092, 92, 92⟩, 7043883131761792356860345365412879587085600820, 7043883131761792356860345365412879587085600820, by rfl, by rfl⟩
def l093 : Local := ⟨"$shortCircuitResult87", .bool, "$shortCircuitResult87"⟩
def k093 : KeyBinding := ⟨⟨l093, 93, 93⟩, 465241436969734623378268951040155728168954300559659, 465241436969734623378268951040155728168954300559659, by rfl, by rfl⟩
def l094 : Local := ⟨"$equalityLeft88", (.int .w8 .unsigned .machine), "$equalityLeft88"⟩
def k094 : KeyBinding := ⟨⟨l094, 94, 94⟩, 1614356686065124257657072353508535197, 1614356686065124257657072353508535197, by rfl, by rfl⟩
def l095 : Local := ⟨"$equalityRight89", (.int .w8 .unsigned .machine), "$equalityRight89"⟩
def k095 : KeyBinding := ⟨⟨l095, 95, 95⟩, 414889668318736934217869328161320950034, 414889668318736934217869328161320950034, by rfl, by rfl⟩
def l096 : Local := ⟨"$shortCircuitLeft90", .bool, "$shortCircuitLeft90"⟩
def k096 : KeyBinding := ⟨⟨l096, 96, 96⟩, 7043883131761792356860345365412879587085601071, 7043883131761792356860345365412879587085601071, by rfl, by rfl⟩
def l097 : Local := ⟨"$shortCircuitResult91", .bool, "$shortCircuitResult91"⟩
def k097 : KeyBinding := ⟨⟨l097, 97, 97⟩, 465241436969734623378268951040155728168954300559910, 465241436969734623378268951040155728168954300559910, by rfl, by rfl⟩
def l098 : Local := ⟨"$equalityLeft92", (.int .w8 .unsigned .machine), "$equalityLeft92"⟩
def k098 : KeyBinding := ⟨⟨l098, 98, 98⟩, 1614356686065124257657072353508535448, 1614356686065124257657072353508535448, by rfl, by rfl⟩
def l099 : Local := ⟨"$equalityRight93", (.int .w8 .unsigned .machine), "$equalityRight93"⟩
def k099 : KeyBinding := ⟨⟨l099, 99, 99⟩, 414889668318736934217869328161320950285, 414889668318736934217869328161320950285, by rfl, by rfl⟩
def l100 : Local := ⟨"$shortCircuitLeft94", .bool, "$shortCircuitLeft94"⟩
def k100 : KeyBinding := ⟨⟨l100, 100, 100⟩, 7043883131761792356860345365412879587085601075, 7043883131761792356860345365412879587085601075, by rfl, by rfl⟩
def l101 : Local := ⟨"$shortCircuitResult95", .bool, "$shortCircuitResult95"⟩
def k101 : KeyBinding := ⟨⟨l101, 101, 101⟩, 465241436969734623378268951040155728168954300559914, 465241436969734623378268951040155728168954300559914, by rfl, by rfl⟩
def l102 : Local := ⟨"$equalityLeft96", (.int .w8 .unsigned .machine), "$equalityLeft96"⟩
def k102 : KeyBinding := ⟨⟨l102, 102, 102⟩, 1614356686065124257657072353508535452, 1614356686065124257657072353508535452, by rfl, by rfl⟩
def l103 : Local := ⟨"$equalityRight97", (.int .w8 .unsigned .machine), "$equalityRight97"⟩
def k103 : KeyBinding := ⟨⟨l103, 103, 103⟩, 414889668318736934217869328161320950289, 414889668318736934217869328161320950289, by rfl, by rfl⟩
def l104 : Local := ⟨"$shortCircuitLeft98", .bool, "$shortCircuitLeft98"⟩
def k104 : KeyBinding := ⟨⟨l104, 104, 104⟩, 7043883131761792356860345365412879587085601079, 7043883131761792356860345365412879587085601079, by rfl, by rfl⟩
def l105 : Local := ⟨"$shortCircuitResult99", .bool, "$shortCircuitResult99"⟩
def k105 : KeyBinding := ⟨⟨l105, 105, 105⟩, 465241436969734623378268951040155728168954300559918, 465241436969734623378268951040155728168954300559918, by rfl, by rfl⟩
def l106 : Local := ⟨"$equalityLeft100", (.int .w8 .unsigned .machine), "$equalityLeft100"⟩
def k106 : KeyBinding := ⟨⟨l106, 106, 106⟩, 414889668318736934217867594851693081279, 414889668318736934217867594851693081279, by rfl, by rfl⟩
def l107 : Local := ⟨"$equalityRight101", (.int .w8 .unsigned .machine), "$equalityRight101"⟩
def k107 : KeyBinding := ⟨⟨l107, 107, 107⟩, 106626644757915392093992417337459483694132, 106626644757915392093992417337459483694132, by rfl, by rfl⟩
def l108 : Local := ⟨"$shortCircuitLeft102", .bool, "$shortCircuitLeft102"⟩
def k108 : KeyBinding := ⟨⟨l108, 108, 108⟩, 1810277964862780635713108758911110053880998946906, 1810277964862780635713108758911110053880998946906, by rfl, by rfl⟩
def l109 : Local := ⟨"$shortCircuitResult103", .bool, "$shortCircuitResult103"⟩
def k109 : KeyBinding := ⟨⟨l109, 109, 109⟩, 119567049301221798208215120417320022139421255243368273, 119567049301221798208215120417320022139421255243368273, by rfl, by rfl⟩
def l110 : Local := ⟨"$equalityLeft104", (.int .w8 .unsigned .machine), "$equalityLeft104"⟩
def k110 : KeyBinding := ⟨⟨l110, 110, 110⟩, 414889668318736934217867594851693081283, 414889668318736934217867594851693081283, by rfl, by rfl⟩
def l111 : Local := ⟨"$equalityRight105", (.int .w8 .unsigned .machine), "$equalityRight105"⟩
def k111 : KeyBinding := ⟨⟨l111, 111, 111⟩, 106626644757915392093992417337459483694136, 106626644757915392093992417337459483694136, by rfl, by rfl⟩
def l112 : Local := ⟨"$shortCircuitLeft106", .bool, "$shortCircuitLeft106"⟩
def k112 : KeyBinding := ⟨⟨l112, 112, 112⟩, 1810277964862780635713108758911110053880998946910, 1810277964862780635713108758911110053880998946910, by rfl, by rfl⟩
def l113 : Local := ⟨"$shortCircuitResult107", .bool, "$shortCircuitResult107"⟩
def k113 : KeyBinding := ⟨⟨l113, 113, 113⟩, 119567049301221798208215120417320022139421255243368277, 119567049301221798208215120417320022139421255243368277, by rfl, by rfl⟩
def l114 : Local := ⟨"$equalityLeft108", (.int .w8 .unsigned .machine), "$equalityLeft108"⟩
def k114 : KeyBinding := ⟨⟨l114, 114, 114⟩, 414889668318736934217867594851693081287, 414889668318736934217867594851693081287, by rfl, by rfl⟩
def l115 : Local := ⟨"$equalityRight109", (.int .w8 .unsigned .machine), "$equalityRight109"⟩
def k115 : KeyBinding := ⟨⟨l115, 115, 115⟩, 106626644757915392093992417337459483694140, 106626644757915392093992417337459483694140, by rfl, by rfl⟩
def l116 : Local := ⟨"$shortCircuitLeft110", .bool, "$shortCircuitLeft110"⟩
def k116 : KeyBinding := ⟨⟨l116, 116, 116⟩, 1810277964862780635713108758911110053880998947161, 1810277964862780635713108758911110053880998947161, by rfl, by rfl⟩
def l117 : Local := ⟨"$shortCircuitResult111", .bool, "$shortCircuitResult111"⟩
def k117 : KeyBinding := ⟨⟨l117, 117, 117⟩, 119567049301221798208215120417320022139421255243368528, 119567049301221798208215120417320022139421255243368528, by rfl, by rfl⟩
def l118 : Local := ⟨"$equalityLeft112", (.int .w8 .unsigned .machine), "$equalityLeft112"⟩
def k118 : KeyBinding := ⟨⟨l118, 118, 118⟩, 414889668318736934217867594851693081538, 414889668318736934217867594851693081538, by rfl, by rfl⟩
def l119 : Local := ⟨"$equalityRight113", (.int .w8 .unsigned .machine), "$equalityRight113"⟩
def k119 : KeyBinding := ⟨⟨l119, 119, 119⟩, 106626644757915392093992417337459483694391, 106626644757915392093992417337459483694391, by rfl, by rfl⟩
def l120 : Local := ⟨"$shortCircuitLeft114", .bool, "$shortCircuitLeft114"⟩
def k120 : KeyBinding := ⟨⟨l120, 120, 120⟩, 1810277964862780635713108758911110053880998947165, 1810277964862780635713108758911110053880998947165, by rfl, by rfl⟩
def l121 : Local := ⟨"$shortCircuitResult115", .bool, "$shortCircuitResult115"⟩
def k121 : KeyBinding := ⟨⟨l121, 121, 121⟩, 119567049301221798208215120417320022139421255243368532, 119567049301221798208215120417320022139421255243368532, by rfl, by rfl⟩
def l122 : Local := ⟨"$equalityLeft116", (.int .w8 .unsigned .machine), "$equalityLeft116"⟩
def k122 : KeyBinding := ⟨⟨l122, 122, 122⟩, 414889668318736934217867594851693081542, 414889668318736934217867594851693081542, by rfl, by rfl⟩
def l123 : Local := ⟨"$equalityRight117", (.int .w8 .unsigned .machine), "$equalityRight117"⟩
def k123 : KeyBinding := ⟨⟨l123, 123, 123⟩, 106626644757915392093992417337459483694395, 106626644757915392093992417337459483694395, by rfl, by rfl⟩
def l124 : Local := ⟨"$compoundPlace118", (.int .w64 .unsigned .size), "$compoundPlace118"⟩
def k124 : KeyBinding := ⟨⟨l124, 124, 124⟩, 106623815064165172130101964608277686503194, 106623815064165172130101964608277686503194, by rfl, by rfl⟩
def l125 : Local := ⟨"$assignmentRhs119", (.int .w64 .unsigned .size), "$assignmentRhs119"⟩
def k125 : KeyBinding := ⟨⟨l125, 125, 125⟩, 106621018568746346346576726658852424069431, 106621018568746346346576726658852424069431, by rfl, by rfl⟩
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
def lc08 : List (Local × Nat) := [(l064, 64), (l065, 65), (l066, 66), (l067, 67), (l068, 68), (l069, 69), (l070, 70), (l071, 71)]
def hc08 : List KeyBinding := [k064, k065, k066, k067, k068, k069, k070, k071]
def ks08 : List KeyBinding := [k000, k001, k002, k003, k004, k005, k006, k007, k008, k009, k010, k011, k012, k013, k014, k015, k016, k017, k018, k019, k020, k021, k022, k023, k024, k025, k026, k027, k028, k029, k030, k031, k032, k033, k034, k035, k036, k037, k038, k039, k040, k041, k042, k043, k044, k045, k046, k047, k048, k049, k050, k051, k052, k053, k054, k055, k056, k057, k058, k059, k060, k061, k062, k063, k064, k065, k066, k067, k068, k069, k070, k071]
theorem fast08 : hc08.foldlM keyedStep ks07 = .ok ks08 := by rfl
theorem bindCut08 (tail : List (Local × Nat)) :
    (lc08 ++ tail).foldl bindingStep (ks07.map KeyBinding.value) = tail.foldl bindingStep (ks08.map KeyBinding.value) := by
  simpa only [List.map_nil] using keyedCut lc08 tail hc08 ks07 ks08 (by rfl) fast08
def lc09 : List (Local × Nat) := [(l072, 72), (l073, 73), (l074, 74), (l075, 75), (l076, 76), (l077, 77), (l078, 78), (l079, 79)]
def hc09 : List KeyBinding := [k072, k073, k074, k075, k076, k077, k078, k079]
def ks09 : List KeyBinding := [k000, k001, k002, k003, k004, k005, k006, k007, k008, k009, k010, k011, k012, k013, k014, k015, k016, k017, k018, k019, k020, k021, k022, k023, k024, k025, k026, k027, k028, k029, k030, k031, k032, k033, k034, k035, k036, k037, k038, k039, k040, k041, k042, k043, k044, k045, k046, k047, k048, k049, k050, k051, k052, k053, k054, k055, k056, k057, k058, k059, k060, k061, k062, k063, k064, k065, k066, k067, k068, k069, k070, k071, k072, k073, k074, k075, k076, k077, k078, k079]
theorem fast09 : hc09.foldlM keyedStep ks08 = .ok ks09 := by rfl
theorem bindCut09 (tail : List (Local × Nat)) :
    (lc09 ++ tail).foldl bindingStep (ks08.map KeyBinding.value) = tail.foldl bindingStep (ks09.map KeyBinding.value) := by
  simpa only [List.map_nil] using keyedCut lc09 tail hc09 ks08 ks09 (by rfl) fast09
def lc10 : List (Local × Nat) := [(l080, 80), (l081, 81), (l082, 82), (l083, 83), (l084, 84), (l085, 85), (l086, 86), (l087, 87)]
def hc10 : List KeyBinding := [k080, k081, k082, k083, k084, k085, k086, k087]
def ks10 : List KeyBinding := [k000, k001, k002, k003, k004, k005, k006, k007, k008, k009, k010, k011, k012, k013, k014, k015, k016, k017, k018, k019, k020, k021, k022, k023, k024, k025, k026, k027, k028, k029, k030, k031, k032, k033, k034, k035, k036, k037, k038, k039, k040, k041, k042, k043, k044, k045, k046, k047, k048, k049, k050, k051, k052, k053, k054, k055, k056, k057, k058, k059, k060, k061, k062, k063, k064, k065, k066, k067, k068, k069, k070, k071, k072, k073, k074, k075, k076, k077, k078, k079, k080, k081, k082, k083, k084, k085, k086, k087]
theorem fast10 : hc10.foldlM keyedStep ks09 = .ok ks10 := by rfl
theorem bindCut10 (tail : List (Local × Nat)) :
    (lc10 ++ tail).foldl bindingStep (ks09.map KeyBinding.value) = tail.foldl bindingStep (ks10.map KeyBinding.value) := by
  simpa only [List.map_nil] using keyedCut lc10 tail hc10 ks09 ks10 (by rfl) fast10
def lc11 : List (Local × Nat) := [(l088, 88), (l089, 89), (l090, 90), (l091, 91), (l092, 92), (l093, 93), (l094, 94), (l095, 95)]
def hc11 : List KeyBinding := [k088, k089, k090, k091, k092, k093, k094, k095]
def ks11 : List KeyBinding := [k000, k001, k002, k003, k004, k005, k006, k007, k008, k009, k010, k011, k012, k013, k014, k015, k016, k017, k018, k019, k020, k021, k022, k023, k024, k025, k026, k027, k028, k029, k030, k031, k032, k033, k034, k035, k036, k037, k038, k039, k040, k041, k042, k043, k044, k045, k046, k047, k048, k049, k050, k051, k052, k053, k054, k055, k056, k057, k058, k059, k060, k061, k062, k063, k064, k065, k066, k067, k068, k069, k070, k071, k072, k073, k074, k075, k076, k077, k078, k079, k080, k081, k082, k083, k084, k085, k086, k087, k088, k089, k090, k091, k092, k093, k094, k095]
theorem fast11 : hc11.foldlM keyedStep ks10 = .ok ks11 := by rfl
theorem bindCut11 (tail : List (Local × Nat)) :
    (lc11 ++ tail).foldl bindingStep (ks10.map KeyBinding.value) = tail.foldl bindingStep (ks11.map KeyBinding.value) := by
  simpa only [List.map_nil] using keyedCut lc11 tail hc11 ks10 ks11 (by rfl) fast11
def lc12 : List (Local × Nat) := [(l096, 96), (l097, 97), (l098, 98), (l099, 99), (l100, 100), (l101, 101), (l102, 102), (l103, 103)]
def hc12 : List KeyBinding := [k096, k097, k098, k099, k100, k101, k102, k103]
def ks12 : List KeyBinding := [k000, k001, k002, k003, k004, k005, k006, k007, k008, k009, k010, k011, k012, k013, k014, k015, k016, k017, k018, k019, k020, k021, k022, k023, k024, k025, k026, k027, k028, k029, k030, k031, k032, k033, k034, k035, k036, k037, k038, k039, k040, k041, k042, k043, k044, k045, k046, k047, k048, k049, k050, k051, k052, k053, k054, k055, k056, k057, k058, k059, k060, k061, k062, k063, k064, k065, k066, k067, k068, k069, k070, k071, k072, k073, k074, k075, k076, k077, k078, k079, k080, k081, k082, k083, k084, k085, k086, k087, k088, k089, k090, k091, k092, k093, k094, k095, k096, k097, k098, k099, k100, k101, k102, k103]
theorem fast12 : hc12.foldlM keyedStep ks11 = .ok ks12 := by rfl
theorem bindCut12 (tail : List (Local × Nat)) :
    (lc12 ++ tail).foldl bindingStep (ks11.map KeyBinding.value) = tail.foldl bindingStep (ks12.map KeyBinding.value) := by
  simpa only [List.map_nil] using keyedCut lc12 tail hc12 ks11 ks12 (by rfl) fast12
def lc13 : List (Local × Nat) := [(l104, 104), (l105, 105), (l106, 106), (l107, 107), (l108, 108), (l109, 109), (l110, 110), (l111, 111)]
def hc13 : List KeyBinding := [k104, k105, k106, k107, k108, k109, k110, k111]
def ks13 : List KeyBinding := [k000, k001, k002, k003, k004, k005, k006, k007, k008, k009, k010, k011, k012, k013, k014, k015, k016, k017, k018, k019, k020, k021, k022, k023, k024, k025, k026, k027, k028, k029, k030, k031, k032, k033, k034, k035, k036, k037, k038, k039, k040, k041, k042, k043, k044, k045, k046, k047, k048, k049, k050, k051, k052, k053, k054, k055, k056, k057, k058, k059, k060, k061, k062, k063, k064, k065, k066, k067, k068, k069, k070, k071, k072, k073, k074, k075, k076, k077, k078, k079, k080, k081, k082, k083, k084, k085, k086, k087, k088, k089, k090, k091, k092, k093, k094, k095, k096, k097, k098, k099, k100, k101, k102, k103, k104, k105, k106, k107, k108, k109, k110, k111]
theorem fast13 : hc13.foldlM keyedStep ks12 = .ok ks13 := by rfl
theorem bindCut13 (tail : List (Local × Nat)) :
    (lc13 ++ tail).foldl bindingStep (ks12.map KeyBinding.value) = tail.foldl bindingStep (ks13.map KeyBinding.value) := by
  simpa only [List.map_nil] using keyedCut lc13 tail hc13 ks12 ks13 (by rfl) fast13
def lc14 : List (Local × Nat) := [(l112, 112), (l113, 113), (l114, 114), (l115, 115), (l116, 116), (l117, 117), (l118, 118), (l119, 119)]
def hc14 : List KeyBinding := [k112, k113, k114, k115, k116, k117, k118, k119]
def ks14 : List KeyBinding := [k000, k001, k002, k003, k004, k005, k006, k007, k008, k009, k010, k011, k012, k013, k014, k015, k016, k017, k018, k019, k020, k021, k022, k023, k024, k025, k026, k027, k028, k029, k030, k031, k032, k033, k034, k035, k036, k037, k038, k039, k040, k041, k042, k043, k044, k045, k046, k047, k048, k049, k050, k051, k052, k053, k054, k055, k056, k057, k058, k059, k060, k061, k062, k063, k064, k065, k066, k067, k068, k069, k070, k071, k072, k073, k074, k075, k076, k077, k078, k079, k080, k081, k082, k083, k084, k085, k086, k087, k088, k089, k090, k091, k092, k093, k094, k095, k096, k097, k098, k099, k100, k101, k102, k103, k104, k105, k106, k107, k108, k109, k110, k111, k112, k113, k114, k115, k116, k117, k118, k119]
theorem fast14 : hc14.foldlM keyedStep ks13 = .ok ks14 := by rfl
theorem bindCut14 (tail : List (Local × Nat)) :
    (lc14 ++ tail).foldl bindingStep (ks13.map KeyBinding.value) = tail.foldl bindingStep (ks14.map KeyBinding.value) := by
  simpa only [List.map_nil] using keyedCut lc14 tail hc14 ks13 ks14 (by rfl) fast14
def lc15 : List (Local × Nat) := [(l120, 120), (l121, 121), (l122, 122), (l123, 123), (l124, 124), (l125, 125)]
def hc15 : List KeyBinding := [k120, k121, k122, k123, k124, k125]
def ks15 : List KeyBinding := [k000, k001, k002, k003, k004, k005, k006, k007, k008, k009, k010, k011, k012, k013, k014, k015, k016, k017, k018, k019, k020, k021, k022, k023, k024, k025, k026, k027, k028, k029, k030, k031, k032, k033, k034, k035, k036, k037, k038, k039, k040, k041, k042, k043, k044, k045, k046, k047, k048, k049, k050, k051, k052, k053, k054, k055, k056, k057, k058, k059, k060, k061, k062, k063, k064, k065, k066, k067, k068, k069, k070, k071, k072, k073, k074, k075, k076, k077, k078, k079, k080, k081, k082, k083, k084, k085, k086, k087, k088, k089, k090, k091, k092, k093, k094, k095, k096, k097, k098, k099, k100, k101, k102, k103, k104, k105, k106, k107, k108, k109, k110, k111, k112, k113, k114, k115, k116, k117, k118, k119, k120, k121, k122, k123, k124, k125]
theorem fast15 : hc15.foldlM keyedStep ks14 = .ok ks15 := by rfl
theorem bindCut15 (tail : List (Local × Nat)) :
    (lc15 ++ tail).foldl bindingStep (ks14.map KeyBinding.value) = tail.foldl bindingStep (ks15.map KeyBinding.value) := by
  simpa only [List.map_nil] using keyedCut lc15 tail hc15 ks14 ks15 (by rfl) fast15
theorem indexed_eq : fn_950.locals.zipIdx = (lc00 ++ (lc01 ++ (lc02 ++ (lc03 ++ (lc04 ++ (lc05 ++ (lc06 ++ (lc07 ++ (lc08 ++ (lc09 ++ (lc10 ++ (lc11 ++ (lc12 ++ (lc13 ++ (lc14 ++ (lc15 ++ [])))))))))))))))) := by rfl
theorem bindings_eq : fn_950.locals.zipIdx.foldl bindingStep [] = ks15.map KeyBinding.value := by
  rw [indexed_eq]
  rw [bindCut00, bindCut01, bindCut02, bindCut03, bindCut04, bindCut05, bindCut06, bindCut07, bindCut08, bindCut09, bindCut10, bindCut11, bindCut12, bindCut13, bindCut14, bindCut15]
  rfl
end CheckCost.Contract.Frames.F00
