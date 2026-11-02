import CheckCost.Contract.Keyed
set_option maxRecDepth 65536
set_option maxHeartbeats 0
open Validator.Showcase.FragmentV1 LaserFragment

-- @ref LLP 0010.002#2-choices — verified numeric root search; no hash injectivity assumption.
namespace CheckCost.Contract.Frames.F13
open CheckCost.Contract
def l000 : Local := ⟨"start@1450", (.int .w64 .unsigned .size), "start@1450"⟩
def k000 : KeyBinding := ⟨⟨l000, 0, 0⟩, 1826578812986540941421635, 1826578812986540941421635, by rfl, by rfl⟩
def l001 : Local := ⟨"limit@1463", (.int .w64 .unsigned .size), "limit@1463"⟩
def k001 : KeyBinding := ⟨⟨l001, 1, 1⟩, 1792133321127946059592760, 1792133321127946059592760, by rfl, by rfl⟩
def l002 : Local := ⟨"scratch@1476", (.int .w64 .unsigned .size), "scratch@1476"⟩
def k002 : KeyBinding := ⟨⟨l002, 2, 2⟩, 120622418041512447305196757767, 120622418041512447305196757767, by rfl, by rfl⟩
def l003 : Local := ⟨"$initializer0", (.int .w64 .unsigned .size), "$initializer0"⟩
def k003 : KeyBinding := ⟨⟨l003, 3, 3⟩, 24443091956014197836610526494470, 24443091956014197836610526494470, by rfl, by rfl⟩
def l004 : Local := ⟨"frames@1544", (.int .w64 .unsigned .size), "frames@1544"⟩
def k004 : KeyBinding := ⟨⟨l004, 4, 4⟩, 453080124728015131106415768, 453080124728015131106415768, by rfl, by rfl⟩
def l005 : Local := ⟨"$callArgument1", (.int .w64 .unsigned .size), "$callArgument1"⟩
def k005 : KeyBinding := ⟨⟨l005, 5, 5⟩, 6281372299909762829041787751178563, 6281372299909762829041787751178563, by rfl, by rfl⟩
def l006 : Local := ⟨"$callArgument2", (.int .w32 .unsigned .machine), "$callArgument2"⟩
def k006 : KeyBinding := ⟨⟨l006, 6, 6⟩, 6281372299909762829041787751178564, 6281372299909762829041787751178564, by rfl, by rfl⟩
def l007 : Local := ⟨"$lhs3", (.int .w64 .unsigned .size), "$lhs3"⟩
def k007 : KeyBinding := ⟨⟨l007, 7, 7⟩, 1284423493540, 1284423493540, by rfl, by rfl⟩
def l008 : Local := ⟨"$rhs4", (.int .w64 .unsigned .size), "$rhs4"⟩
def k008 : KeyBinding := ⟨⟨l008, 8, 8⟩, 1284525341099, 1284525341099, by rfl, by rfl⟩
def l009 : Local := ⟨"$initializer5", (.int .w64 .unsigned .size), "$initializer5"⟩
def k009 : KeyBinding := ⟨⟨l009, 9, 9⟩, 24443091956014197836610526494475, 24443091956014197836610526494475, by rfl, by rfl⟩
def l010 : Local := ⟨"i@1597", (.int .w64 .unsigned .size), "i@1597"⟩
def k010 : KeyBinding := ⟨⟨l010, 10, 10⟩, 407263639067014, 407263639067014, by rfl, by rfl⟩
def l011 : Local := ⟨"$lhs6", (.int .w64 .unsigned .size), "$lhs6"⟩
def k011 : KeyBinding := ⟨⟨l011, 11, 11⟩, 1284423493543, 1284423493543, by rfl, by rfl⟩
def l012 : Local := ⟨"$rhs7", (.int .w64 .unsigned .size), "$rhs7"⟩
def k012 : KeyBinding := ⟨⟨l012, 12, 12⟩, 1284525341102, 1284525341102, by rfl, by rfl⟩
def l013 : Local := ⟨"$index8", (.int .w64 .unsigned .size), "$index8"⟩
def k013 : KeyBinding := ⟨⟨l013, 13, 13⟩, 84831549783681404, 84831549783681404, by rfl, by rfl⟩
def l014 : Local := ⟨"$loadField9", (.int .w8 .unsigned .machine), "$loadField9"⟩
def k014 : KeyBinding := ⟨⟨l014, 14, 14⟩, 370089816826026312166890989, 370089816826026312166890989, by rfl, by rfl⟩
def l015 : Local := ⟨"$initializer10", (.int .w8 .unsigned .machine), "$initializer10"⟩
def k015 : KeyBinding := ⟨⟨l015, 15, 15⟩, 6281874632695648844008905309079096, 6281874632695648844008905309079096, by rfl, by rfl⟩
def l016 : Local := ⟨"c@1761", (.int .w8 .unsigned .machine), "c@1761"⟩
def k016 : KeyBinding := ⟨⟨l016, 16, 16⟩, 400536709839993, 400536709839993, by rfl, by rfl⟩
def l017 : Local := ⟨"$equalityLeft11", (.int .w8 .unsigned .machine), "$equalityLeft11"⟩
def k017 : KeyBinding := ⟨⟨l017, 17, 17⟩, 1614356686065124257657072353508533391, 1614356686065124257657072353508533391, by rfl, by rfl⟩
def l018 : Local := ⟨"$equalityRight12", (.int .w8 .unsigned .machine), "$equalityRight12"⟩
def k018 : KeyBinding := ⟨⟨l018, 18, 18⟩, 414889668318736934217869328161320948228, 414889668318736934217869328161320948228, by rfl, by rfl⟩
def l019 : Local := ⟨"$compoundPlace13", (.int .w64 .unsigned .size), "$compoundPlace13"⟩
def k019 : KeyBinding := ⟨⟨l019, 19, 19⟩, 414878657837218568599618539331819791843, 414878657837218568599618539331819791843, by rfl, by rfl⟩
def l020 : Local := ⟨"$assignmentRhs14", (.int .w64 .unsigned .size), "$assignmentRhs14"⟩
def k020 : KeyBinding := ⟨⟨l020, 20, 20⟩, 414867776532086950764889986999425774592, 414867776532086950764889986999425774592, by rfl, by rfl⟩
def l021 : Local := ⟨"$lhs15", (.int .w64 .unsigned .size), "$lhs15"⟩
def k021 : KeyBinding := ⟨⟨l021, 21, 21⟩, 330096837839320, 330096837839320, by rfl, by rfl⟩
def l022 : Local := ⟨"$rhs16", (.int .w64 .unsigned .size), "$rhs16"⟩
def k022 : KeyBinding := ⟨⟨l022, 22, 22⟩, 330123012661727, 330123012661727, by rfl, by rfl⟩
def l023 : Local := ⟨"$lhs17", (.int .w64 .unsigned .size), "$lhs17"⟩
def k023 : KeyBinding := ⟨⟨l023, 23, 23⟩, 330096837839322, 330096837839322, by rfl, by rfl⟩
def l024 : Local := ⟨"$rhs18", (.int .w64 .unsigned .size), "$rhs18"⟩
def k024 : KeyBinding := ⟨⟨l024, 24, 24⟩, 330123012661729, 330123012661729, by rfl, by rfl⟩
def l025 : Local := ⟨"$index19", (.int .w64 .unsigned .size), "$index19"⟩
def k025 : KeyBinding := ⟨⟨l025, 25, 25⟩, 21801708294406119087, 21801708294406119087, by rfl, by rfl⟩
def l026 : Local := ⟨"$loadField20", (.int .w32 .unsigned .machine), "$loadField20"⟩
def k026 : KeyBinding := ⟨⟨l026, 26, 26⟩, 95113082924288762226890982423, 95113082924288762226890982423, by rfl, by rfl⟩
def l027 : Local := ⟨"$initializer21", (.int .w32 .unsigned .machine), "$initializer21"⟩
def k027 : KeyBinding := ⟨⟨l027, 27, 27⟩, 6281874632695648844008905309079354, 6281874632695648844008905309079354, by rfl, by rfl⟩
def l028 : Local := ⟨"depth@1829", (.int .w32 .unsigned .machine), "depth@1829"⟩
def k028 : KeyBinding := ⟨⟨l028, 28, 28⟩, 1752929381558297410726708, 1752929381558297410726708, by rfl, by rfl⟩
def l029 : Local := ⟨"$equalityLeft22", (.int .w32 .unsigned .machine), "$equalityLeft22"⟩
def k029 : KeyBinding := ⟨⟨l029, 29, 29⟩, 1614356686065124257657072353508533649, 1614356686065124257657072353508533649, by rfl, by rfl⟩
def l030 : Local := ⟨"$equalityRight23", (.int .w32 .unsigned .machine), "$equalityRight23"⟩
def k030 : KeyBinding := ⟨⟨l030, 30, 30⟩, 414889668318736934217869328161320948486, 414889668318736934217869328161320948486, by rfl, by rfl⟩
def l031 : Local := ⟨"$equalityLeft24", (.int .w8 .unsigned .machine), "$equalityLeft24"⟩
def k031 : KeyBinding := ⟨⟨l031, 31, 31⟩, 1614356686065124257657072353508533651, 1614356686065124257657072353508533651, by rfl, by rfl⟩
def l032 : Local := ⟨"$equalityRight25", (.int .w8 .unsigned .machine), "$equalityRight25"⟩
def k032 : KeyBinding := ⟨⟨l032, 32, 32⟩, 414889668318736934217869328161320948488, 414889668318736934217869328161320948488, by rfl, by rfl⟩
def l033 : Local := ⟨"$compoundPlace26", (.int .w64 .unsigned .size), "$compoundPlace26"⟩
def k033 : KeyBinding := ⟨⟨l033, 33, 33⟩, 414878657837218568599618539331819792103, 414878657837218568599618539331819792103, by rfl, by rfl⟩
def l034 : Local := ⟨"$assignmentRhs27", (.int .w64 .unsigned .size), "$assignmentRhs27"⟩
def k034 : KeyBinding := ⟨⟨l034, 34, 34⟩, 414867776532086950764889986999425774852, 414867776532086950764889986999425774852, by rfl, by rfl⟩
def l035 : Local := ⟨"$equalityLeft28", (.int .w64 .unsigned .size), "$equalityLeft28"⟩
def k035 : KeyBinding := ⟨⟨l035, 35, 35⟩, 1614356686065124257657072353508533655, 1614356686065124257657072353508533655, by rfl, by rfl⟩
def l036 : Local := ⟨"$equalityRight29", (.int .w64 .unsigned .size), "$equalityRight29"⟩
def k036 : KeyBinding := ⟨⟨l036, 36, 36⟩, 414889668318736934217869328161320948492, 414889668318736934217869328161320948492, by rfl, by rfl⟩
def l037 : Local := ⟨"$lhs30", (.int .w64 .unsigned .size), "$lhs30"⟩
def k037 : KeyBinding := ⟨⟨l037, 37, 37⟩, 330096837839829, 330096837839829, by rfl, by rfl⟩
def l038 : Local := ⟨"$rhs31", (.int .w64 .unsigned .size), "$rhs31"⟩
def k038 : KeyBinding := ⟨⟨l038, 38, 38⟩, 330123012662236, 330123012662236, by rfl, by rfl⟩
def l039 : Local := ⟨"$equalityLeft32", (.int .w8 .unsigned .machine), "$equalityLeft32"⟩
def k039 : KeyBinding := ⟨⟨l039, 39, 39⟩, 1614356686065124257657072353508533906, 1614356686065124257657072353508533906, by rfl, by rfl⟩
def l040 : Local := ⟨"$equalityRight33", (.int .w8 .unsigned .machine), "$equalityRight33"⟩
def k040 : KeyBinding := ⟨⟨l040, 40, 40⟩, 414889668318736934217869328161320948743, 414889668318736934217869328161320948743, by rfl, by rfl⟩
def l041 : Local := ⟨"$shortCircuitLeft34", .bool, "$shortCircuitLeft34"⟩
def k041 : KeyBinding := ⟨⟨l041, 41, 41⟩, 7043883131761792356860345365412879587085599533, 7043883131761792356860345365412879587085599533, by rfl, by rfl⟩
def l042 : Local := ⟨"$shortCircuitResult35", .bool, "$shortCircuitResult35"⟩
def k042 : KeyBinding := ⟨⟨l042, 42, 42⟩, 465241436969734623378268951040155728168954300558372, 465241436969734623378268951040155728168954300558372, by rfl, by rfl⟩
def l043 : Local := ⟨"$lhs36", (.int .w64 .unsigned .size), "$lhs36"⟩
def k043 : KeyBinding := ⟨⟨l043, 43, 43⟩, 330096837839835, 330096837839835, by rfl, by rfl⟩
def l044 : Local := ⟨"$rhs37", (.int .w64 .unsigned .size), "$rhs37"⟩
def k044 : KeyBinding := ⟨⟨l044, 44, 44⟩, 330123012662242, 330123012662242, by rfl, by rfl⟩
def l045 : Local := ⟨"$callArgument38", (.int .w64 .unsigned .size), "$callArgument38"⟩
def k045 : KeyBinding := ⟨⟨l045, 45, 45⟩, 1614312681076809047063739452052891262, 1614312681076809047063739452052891262, by rfl, by rfl⟩
def l046 : Local := ⟨"$callResult39", (.int .w8 .unsigned .machine), "$callResult39"⟩
def k046 : KeyBinding := ⟨⟨l046, 46, 46⟩, 24441137353735740853503286531257, 24441137353735740853503286531257, by rfl, by rfl⟩
def l047 : Local := ⟨"$equalityLeft40", (.int .w8 .unsigned .machine), "$equalityLeft40"⟩
def k047 : KeyBinding := ⟨⟨l047, 47, 47⟩, 1614356686065124257657072353508534161, 1614356686065124257657072353508534161, by rfl, by rfl⟩
def l048 : Local := ⟨"$equalityRight41", (.int .w8 .unsigned .machine), "$equalityRight41"⟩
def k048 : KeyBinding := ⟨⟨l048, 48, 48⟩, 414889668318736934217869328161320948998, 414889668318736934217869328161320948998, by rfl, by rfl⟩
def l049 : Local := ⟨"$lhs42", (.int .w64 .unsigned .size), "$lhs42"⟩
def k049 : KeyBinding := ⟨⟨l049, 49, 49⟩, 330096837840088, 330096837840088, by rfl, by rfl⟩
def l050 : Local := ⟨"$rhs43", (.int .w64 .unsigned .size), "$rhs43"⟩
def k050 : KeyBinding := ⟨⟨l050, 50, 50⟩, 330123012662495, 330123012662495, by rfl, by rfl⟩
def l051 : Local := ⟨"$callArgument44", (.int .w64 .unsigned .size), "$callArgument44"⟩
def k051 : KeyBinding := ⟨⟨l051, 51, 51⟩, 1614312681076809047063739452052891515, 1614312681076809047063739452052891515, by rfl, by rfl⟩
def l052 : Local := ⟨"$callArgument45", (.int .w32 .unsigned .machine), "$callArgument45"⟩
def k052 : KeyBinding := ⟨⟨l052, 52, 52⟩, 1614312681076809047063739452052891516, 1614312681076809047063739452052891516, by rfl, by rfl⟩
def l053 : Local := ⟨"$compoundPlace46", (.int .w64 .unsigned .size), "$compoundPlace46"⟩
def k053 : KeyBinding := ⟨⟨l053, 53, 53⟩, 414878657837218568599618539331819792617, 414878657837218568599618539331819792617, by rfl, by rfl⟩
def l054 : Local := ⟨"$assignmentRhs47", (.int .w64 .unsigned .size), "$assignmentRhs47"⟩
def k054 : KeyBinding := ⟨⟨l054, 54, 54⟩, 414867776532086950764889986999425775366, 414867776532086950764889986999425775366, by rfl, by rfl⟩
def l055 : Local := ⟨"$compoundPlace48", (.int .w64 .unsigned .size), "$compoundPlace48"⟩
def k055 : KeyBinding := ⟨⟨l055, 55, 55⟩, 414878657837218568599618539331819792619, 414878657837218568599618539331819792619, by rfl, by rfl⟩
def l056 : Local := ⟨"$assignmentRhs49", (.int .w64 .unsigned .size), "$assignmentRhs49"⟩
def k056 : KeyBinding := ⟨⟨l056, 56, 56⟩, 414867776532086950764889986999425775368, 414867776532086950764889986999425775368, by rfl, by rfl⟩
def l057 : Local := ⟨"$equalityLeft50", (.int .w8 .unsigned .machine), "$equalityLeft50"⟩
def k057 : KeyBinding := ⟨⟨l057, 57, 57⟩, 1614356686065124257657072353508534418, 1614356686065124257657072353508534418, by rfl, by rfl⟩
def l058 : Local := ⟨"$equalityRight51", (.int .w8 .unsigned .machine), "$equalityRight51"⟩
def k058 : KeyBinding := ⟨⟨l058, 58, 58⟩, 414889668318736934217869328161320949255, 414889668318736934217869328161320949255, by rfl, by rfl⟩
def l059 : Local := ⟨"$lhs52", (.int .w64 .unsigned .size), "$lhs52"⟩
def k059 : KeyBinding := ⟨⟨l059, 59, 59⟩, 330096837840345, 330096837840345, by rfl, by rfl⟩
def l060 : Local := ⟨"$rhs53", (.int .w64 .unsigned .size), "$rhs53"⟩
def k060 : KeyBinding := ⟨⟨l060, 60, 60⟩, 330123012662752, 330123012662752, by rfl, by rfl⟩
def l061 : Local := ⟨"$lhs54", (.int .w64 .unsigned .size), "$lhs54"⟩
def k061 : KeyBinding := ⟨⟨l061, 61, 61⟩, 330096837840347, 330096837840347, by rfl, by rfl⟩
def l062 : Local := ⟨"$rhs55", (.int .w64 .unsigned .size), "$rhs55"⟩
def k062 : KeyBinding := ⟨⟨l062, 62, 62⟩, 330123012662754, 330123012662754, by rfl, by rfl⟩
def l063 : Local := ⟨"$index56", (.int .w64 .unsigned .size), "$index56"⟩
def k063 : KeyBinding := ⟨⟨l063, 63, 63⟩, 21801708294406120112, 21801708294406120112, by rfl, by rfl⟩
def l064 : Local := ⟨"$lhs57", (.int .w32 .unsigned .machine), "$lhs57"⟩
def k064 : KeyBinding := ⟨⟨l064, 64, 64⟩, 330096837840350, 330096837840350, by rfl, by rfl⟩
def l065 : Local := ⟨"$rhs58", (.int .w32 .unsigned .machine), "$rhs58"⟩
def k065 : KeyBinding := ⟨⟨l065, 65, 65⟩, 330123012662757, 330123012662757, by rfl, by rfl⟩
def l066 : Local := ⟨"$assignmentRhs59", (.int .w32 .unsigned .machine), "$assignmentRhs59"⟩
def k066 : KeyBinding := ⟨⟨l066, 66, 66⟩, 414867776532086950764889986999425775625, 414867776532086950764889986999425775625, by rfl, by rfl⟩
def l067 : Local := ⟨"$equalityLeft60", (.int .w8 .unsigned .machine), "$equalityLeft60"⟩
def k067 : KeyBinding := ⟨⟨l067, 67, 67⟩, 1614356686065124257657072353508534675, 1614356686065124257657072353508534675, by rfl, by rfl⟩
def l068 : Local := ⟨"$equalityRight61", (.int .w8 .unsigned .machine), "$equalityRight61"⟩
def k068 : KeyBinding := ⟨⟨l068, 68, 68⟩, 414889668318736934217869328161320949512, 414889668318736934217869328161320949512, by rfl, by rfl⟩
def l069 : Local := ⟨"$equalityLeft62", (.int .w32 .unsigned .machine), "$equalityLeft62"⟩
def k069 : KeyBinding := ⟨⟨l069, 69, 69⟩, 1614356686065124257657072353508534677, 1614356686065124257657072353508534677, by rfl, by rfl⟩
def l070 : Local := ⟨"$equalityRight63", (.int .w32 .unsigned .machine), "$equalityRight63"⟩
def k070 : KeyBinding := ⟨⟨l070, 70, 70⟩, 414889668318736934217869328161320949514, 414889668318736934217869328161320949514, by rfl, by rfl⟩
def l071 : Local := ⟨"$compoundPlace64", (.int .w64 .unsigned .size), "$compoundPlace64"⟩
def k071 : KeyBinding := ⟨⟨l071, 71, 71⟩, 414878657837218568599618539331819793129, 414878657837218568599618539331819793129, by rfl, by rfl⟩
def l072 : Local := ⟨"$assignmentRhs65", (.int .w64 .unsigned .size), "$assignmentRhs65"⟩
def k072 : KeyBinding := ⟨⟨l072, 72, 72⟩, 414867776532086950764889986999425775878, 414867776532086950764889986999425775878, by rfl, by rfl⟩
def l073 : Local := ⟨"$lhs66", (.int .w64 .unsigned .size), "$lhs66"⟩
def k073 : KeyBinding := ⟨⟨l073, 73, 73⟩, 330096837840606, 330096837840606, by rfl, by rfl⟩
def l074 : Local := ⟨"$rhs67", (.int .w64 .unsigned .size), "$rhs67"⟩
def k074 : KeyBinding := ⟨⟨l074, 74, 74⟩, 330123012663013, 330123012663013, by rfl, by rfl⟩
def l075 : Local := ⟨"$lhs68", (.int .w64 .unsigned .size), "$lhs68"⟩
def k075 : KeyBinding := ⟨⟨l075, 75, 75⟩, 330096837840608, 330096837840608, by rfl, by rfl⟩
def l076 : Local := ⟨"$rhs69", (.int .w64 .unsigned .size), "$rhs69"⟩
def k076 : KeyBinding := ⟨⟨l076, 76, 76⟩, 330123012663015, 330123012663015, by rfl, by rfl⟩
def l077 : Local := ⟨"$index70", (.int .w64 .unsigned .size), "$index70"⟩
def k077 : KeyBinding := ⟨⟨l077, 77, 77⟩, 21801708294406120620, 21801708294406120620, by rfl, by rfl⟩
def l078 : Local := ⟨"$lhs71", (.int .w32 .unsigned .machine), "$lhs71"⟩
def k078 : KeyBinding := ⟨⟨l078, 78, 78⟩, 330096837840858, 330096837840858, by rfl, by rfl⟩
def l079 : Local := ⟨"$rhs72", (.int .w32 .unsigned .machine), "$rhs72"⟩
def k079 : KeyBinding := ⟨⟨l079, 79, 79⟩, 330123012663265, 330123012663265, by rfl, by rfl⟩
def l080 : Local := ⟨"$assignmentRhs73", (.int .w32 .unsigned .machine), "$assignmentRhs73"⟩
def k080 : KeyBinding := ⟨⟨l080, 80, 80⟩, 414867776532086950764889986999425776133, 414867776532086950764889986999425776133, by rfl, by rfl⟩
def l081 : Local := ⟨"$equalityLeft74", (.int .w8 .unsigned .machine), "$equalityLeft74"⟩
def k081 : KeyBinding := ⟨⟨l081, 81, 81⟩, 1614356686065124257657072353508534936, 1614356686065124257657072353508534936, by rfl, by rfl⟩
def l082 : Local := ⟨"$equalityRight75", (.int .w8 .unsigned .machine), "$equalityRight75"⟩
def k082 : KeyBinding := ⟨⟨l082, 82, 82⟩, 414889668318736934217869328161320949773, 414889668318736934217869328161320949773, by rfl, by rfl⟩
def l083 : Local := ⟨"$lhs76", (.int .w64 .unsigned .size), "$lhs76"⟩
def k083 : KeyBinding := ⟨⟨l083, 83, 83⟩, 330096837840863, 330096837840863, by rfl, by rfl⟩
def l084 : Local := ⟨"$rhs77", (.int .w64 .unsigned .size), "$rhs77"⟩
def k084 : KeyBinding := ⟨⟨l084, 84, 84⟩, 330123012663270, 330123012663270, by rfl, by rfl⟩
def l085 : Local := ⟨"$callArgument78", (.int .w64 .unsigned .size), "$callArgument78"⟩
def k085 : KeyBinding := ⟨⟨l085, 85, 85⟩, 1614312681076809047063739452052892290, 1614312681076809047063739452052892290, by rfl, by rfl⟩
def l086 : Local := ⟨"$callArgument79", (.int .w32 .unsigned .machine), "$callArgument79"⟩
def k086 : KeyBinding := ⟨⟨l086, 86, 86⟩, 1614312681076809047063739452052892291, 1614312681076809047063739452052892291, by rfl, by rfl⟩
def l087 : Local := ⟨"$compoundPlace80", (.int .w64 .unsigned .size), "$compoundPlace80"⟩
def k087 : KeyBinding := ⟨⟨l087, 87, 87⟩, 414878657837218568599618539331819793639, 414878657837218568599618539331819793639, by rfl, by rfl⟩
def l088 : Local := ⟨"$assignmentRhs81", (.int .w64 .unsigned .size), "$assignmentRhs81"⟩
def k088 : KeyBinding := ⟨⟨l088, 88, 88⟩, 414867776532086950764889986999425776388, 414867776532086950764889986999425776388, by rfl, by rfl⟩
def l089 : Local := ⟨"$equalityLeft82", (.int .w8 .unsigned .machine), "$equalityLeft82"⟩
def k089 : KeyBinding := ⟨⟨l089, 89, 89⟩, 1614356686065124257657072353508535191, 1614356686065124257657072353508535191, by rfl, by rfl⟩
def l090 : Local := ⟨"$equalityRight83", (.int .w8 .unsigned .machine), "$equalityRight83"⟩
def k090 : KeyBinding := ⟨⟨l090, 90, 90⟩, 414889668318736934217869328161320950028, 414889668318736934217869328161320950028, by rfl, by rfl⟩
def l091 : Local := ⟨"$compoundPlace84", (.int .w64 .unsigned .size), "$compoundPlace84"⟩
def k091 : KeyBinding := ⟨⟨l091, 91, 91⟩, 414878657837218568599618539331819793643, 414878657837218568599618539331819793643, by rfl, by rfl⟩
def l092 : Local := ⟨"$assignmentRhs85", (.int .w64 .unsigned .size), "$assignmentRhs85"⟩
def k092 : KeyBinding := ⟨⟨l092, 92, 92⟩, 414867776532086950764889986999425776392, 414867776532086950764889986999425776392, by rfl, by rfl⟩
def l093 : Local := ⟨"$lhs86", (.int .w64 .unsigned .size), "$lhs86"⟩
def k093 : KeyBinding := ⟨⟨l093, 93, 93⟩, 330096837841120, 330096837841120, by rfl, by rfl⟩
def l094 : Local := ⟨"$rhs87", (.int .w64 .unsigned .size), "$rhs87"⟩
def k094 : KeyBinding := ⟨⟨l094, 94, 94⟩, 330123012663527, 330123012663527, by rfl, by rfl⟩
def l095 : Local := ⟨"$shortCircuitLeft88", .bool, "$shortCircuitLeft88"⟩
def k095 : KeyBinding := ⟨⟨l095, 95, 95⟩, 7043883131761792356860345365412879587085600822, 7043883131761792356860345365412879587085600822, by rfl, by rfl⟩
def l096 : Local := ⟨"$shortCircuitResult89", .bool, "$shortCircuitResult89"⟩
def k096 : KeyBinding := ⟨⟨l096, 96, 96⟩, 465241436969734623378268951040155728168954300559661, 465241436969734623378268951040155728168954300559661, by rfl, by rfl⟩
def l097 : Local := ⟨"$index90", (.int .w64 .unsigned .size), "$index90"⟩
def k097 : KeyBinding := ⟨⟨l097, 97, 97⟩, 21801708294406121134, 21801708294406121134, by rfl, by rfl⟩
def l098 : Local := ⟨"$loadField91", (.int .w8 .unsigned .machine), "$loadField91"⟩
def k098 : KeyBinding := ⟨⟨l098, 98, 98⟩, 95113082924288762226890984223, 95113082924288762226890984223, by rfl, by rfl⟩
def l099 : Local := ⟨"$equalityLeft92", (.int .w8 .unsigned .machine), "$equalityLeft92"⟩
def k099 : KeyBinding := ⟨⟨l099, 99, 99⟩, 1614356686065124257657072353508535448, 1614356686065124257657072353508535448, by rfl, by rfl⟩
def l100 : Local := ⟨"$equalityRight93", (.int .w8 .unsigned .machine), "$equalityRight93"⟩
def k100 : KeyBinding := ⟨⟨l100, 100, 100⟩, 414889668318736934217869328161320950285, 414889668318736934217869328161320950285, by rfl, by rfl⟩
def l101 : Local := ⟨"$compoundPlace94", (.int .w64 .unsigned .size), "$compoundPlace94"⟩
def k101 : KeyBinding := ⟨⟨l101, 101, 101⟩, 414878657837218568599618539331819793900, 414878657837218568599618539331819793900, by rfl, by rfl⟩
def l102 : Local := ⟨"$ifResult95", (.int .w64 .unsigned .size), "$ifResult95"⟩
def k102 : KeyBinding := ⟨⟨l102, 102, 102⟩, 370074971420157871582126828, 370074971420157871582126828, by rfl, by rfl⟩
def l103 : Local := ⟨"$index96", (.int .w64 .unsigned .size), "$index96"⟩
def k103 : KeyBinding := ⟨⟨l103, 103, 103⟩, 21801708294406121140, 21801708294406121140, by rfl, by rfl⟩
def l104 : Local := ⟨"$loadField97", (.int .w8 .unsigned .machine), "$loadField97"⟩
def k104 : KeyBinding := ⟨⟨l104, 104, 104⟩, 95113082924288762226890984229, 95113082924288762226890984229, by rfl, by rfl⟩
def l105 : Local := ⟨"$equalityLeft98", (.int .w8 .unsigned .machine), "$equalityLeft98"⟩
def k105 : KeyBinding := ⟨⟨l105, 105, 105⟩, 1614356686065124257657072353508535454, 1614356686065124257657072353508535454, by rfl, by rfl⟩
def l106 : Local := ⟨"$equalityRight99", (.int .w8 .unsigned .machine), "$equalityRight99"⟩
def k106 : KeyBinding := ⟨⟨l106, 106, 106⟩, 414889668318736934217869328161320950291, 414889668318736934217869328161320950291, by rfl, by rfl⟩
def l107 : Local := ⟨"$assignmentRhs100", (.int .w64 .unsigned .size), "$assignmentRhs100"⟩
def k107 : KeyBinding := ⟨⟨l107, 107, 107⟩, 106621018568746346346576726658852424069165, 106621018568746346346576726658852424069165, by rfl, by rfl⟩
def l108 : Local := ⟨"$lhs101", (.int .w64 .unsigned .size), "$lhs101"⟩
def k108 : KeyBinding := ⟨⟨l108, 108, 108⟩, 84834887324704005, 84834887324704005, by rfl, by rfl⟩
def l109 : Local := ⟨"$rhs102", (.int .w64 .unsigned .size), "$rhs102"⟩
def k109 : KeyBinding := ⟨⟨l109, 109, 109⟩, 84841614254062348, 84841614254062348, by rfl, by rfl⟩
def l110 : Local := ⟨"$compoundPlace103", (.int .w64 .unsigned .size), "$compoundPlace103"⟩
def k110 : KeyBinding := ⟨⟨l110, 110, 110⟩, 106623815064165172130101964608277686502932, 106623815064165172130101964608277686502932, by rfl, by rfl⟩
def l111 : Local := ⟨"$assignmentRhs104", (.int .w64 .unsigned .size), "$assignmentRhs104"⟩
def k111 : KeyBinding := ⟨⟨l111, 111, 111⟩, 106621018568746346346576726658852424069169, 106621018568746346346576726658852424069169, by rfl, by rfl⟩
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
theorem indexed_eq : fn_947.locals.zipIdx = (lc00 ++ (lc01 ++ (lc02 ++ (lc03 ++ (lc04 ++ (lc05 ++ (lc06 ++ (lc07 ++ (lc08 ++ (lc09 ++ (lc10 ++ (lc11 ++ (lc12 ++ (lc13 ++ [])))))))))))))) := by rfl
theorem bindings_eq : fn_947.locals.zipIdx.foldl bindingStep [] = ks13.map KeyBinding.value := by
  rw [indexed_eq]
  rw [bindCut00, bindCut01, bindCut02, bindCut03, bindCut04, bindCut05, bindCut06, bindCut07, bindCut08, bindCut09, bindCut10, bindCut11, bindCut12, bindCut13]
  rfl
end CheckCost.Contract.Frames.F13
