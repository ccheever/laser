import CheckCost.Contract.Keyed
set_option maxRecDepth 65536
set_option maxHeartbeats 0
open Validator.Showcase.FragmentV1 LaserFragment

-- @ref LLP 0010.002#2-choices — verified numeric root search; no hash injectivity assumption.
namespace CheckCost.Contract.Frames.F11
open CheckCost.Contract
def l000 : Local := ⟨"begin@4894", (.int .w64 .unsigned .size), "begin@4894"⟩
def k000 : KeyBinding := ⟨⟨l000, 0, 0⟩, 1743146701863288758830633, 1743146701863288758830633, by rfl, by rfl⟩
def l001 : Local := ⟨"end@4907", (.int .w64 .unsigned .size), "end@4907"⟩
def k001 : KeyBinding := ⟨⟨l001, 1, 1⟩, 26616462978558832468, 26616462978558832468, by rfl, by rfl⟩
def l002 : Local := ⟨"$initializer0", (.int .w64 .signed .machine), "$initializer0"⟩
def k002 : KeyBinding := ⟨⟨l002, 2, 2⟩, 24443091956014197836610526494470, 24443091956014197836610526494470, by rfl, by rfl⟩
def l003 : Local := ⟨"integer_digits@4947", (.int .w64 .signed .machine), "integer_digits@4947"⟩
def k003 : KeyBinding := ⟨⟨l003, 3, 3⟩, 8694035244641019641883857465726748718069168381, 8694035244641019641883857465726748718069168381, by rfl, by rfl⟩
def l004 : Local := ⟨"$initializer1", (.int .w64 .signed .machine), "$initializer1"⟩
def k004 : KeyBinding := ⟨⟨l004, 4, 4⟩, 24443091956014197836610526494471, 24443091956014197836610526494471, by rfl, by rfl⟩
def l005 : Local := ⟨"zeros@4981", (.int .w64 .signed .machine), "zeros@4981"⟩
def k005 : KeyBinding := ⟨⟨l005, 5, 5⟩, 1860531639022009814935892, 1860531639022009814935892, by rfl, by rfl⟩
def l006 : Local := ⟨"$initializer2", (.int .w64 .unsigned .size), "$initializer2"⟩
def k006 : KeyBinding := ⟨⟨l006, 6, 6⟩, 24443091956014197836610526494472, 24443091956014197836610526494472, by rfl, by rfl⟩
def l007 : Local := ⟨"significant@5006", (.int .w64 .unsigned .size), "significant@5006"⟩
def k007 : KeyBinding := ⟨⟨l007, 7, 7⟩, 526244396218749443902330253736539546027, 526244396218749443902330253736539546027, by rfl, by rfl⟩
def l008 : Local := ⟨"$initializer3", .bool, "$initializer3"⟩
def k008 : KeyBinding := ⟨⟨l008, 8, 8⟩, 24443091956014197836610526494473, 24443091956014197836610526494473, by rfl, by rfl⟩
def l009 : Local := ⟨"fraction@5038", .bool, "fraction@5038"⟩
def k009 : KeyBinding := ⟨⟨l009, 9, 9⟩, 29925489109535361354739932906356, 29925489109535361354739932906356, by rfl, by rfl⟩
def l010 : Local := ⟨"$initializer4", (.int .w64 .signed .machine), "$initializer4"⟩
def k010 : KeyBinding := ⟨⟨l010, 10, 10⟩, 24443091956014197836610526494474, 24443091956014197836610526494474, by rfl, by rfl⟩
def l011 : Local := ⟨"comparison@5065", (.int .w64 .signed .machine), "comparison@5065"⟩
def k011 : KeyBinding := ⟨⟨l011, 11, 11⟩, 1960034897367308837686142963711976539, 1960034897367308837686142963711976539, by rfl, by rfl⟩
def l012 : Local := ⟨"$initializer5", (.int .w64 .unsigned .size), "$initializer5"⟩
def k012 : KeyBinding := ⟨⟨l012, 12, 12⟩, 24443091956014197836610526494475, 24443091956014197836610526494475, by rfl, by rfl⟩
def l013 : Local := ⟨"pos@5095", (.int .w64 .unsigned .size), "pos@5095"⟩
def k013 : KeyBinding := ⟨⟨l013, 13, 13⟩, 27431330687552866158, 27431330687552866158, by rfl, by rfl⟩
def l014 : Local := ⟨"$lhs6", (.int .w64 .unsigned .size), "$lhs6"⟩
def k014 : KeyBinding := ⟨⟨l014, 14, 14⟩, 1284423493543, 1284423493543, by rfl, by rfl⟩
def l015 : Local := ⟨"$rhs7", (.int .w64 .unsigned .size), "$rhs7"⟩
def k015 : KeyBinding := ⟨⟨l015, 15, 15⟩, 1284525341102, 1284525341102, by rfl, by rfl⟩
def l016 : Local := ⟨"$shortCircuitLeft8", .bool, "$shortCircuitLeft8"⟩
def k016 : KeyBinding := ⟨⟨l016, 16, 16⟩, 27408105571057557808795118153357508120955645, 27408105571057557808795118153357508120955645, by rfl, by rfl⟩
def l017 : Local := ⟨"$shortCircuitResult9", .bool, "$shortCircuitResult9"⟩
def k017 : KeyBinding := ⟨⟨l017, 17, 17⟩, 1810277964862780635713108758911111782758577044980, 1810277964862780635713108758911111782758577044980, by rfl, by rfl⟩
def l018 : Local := ⟨"$index10", (.int .w64 .unsigned .size), "$index10"⟩
def k018 : KeyBinding := ⟨⟨l018, 18, 18⟩, 21801708294406119078, 21801708294406119078, by rfl, by rfl⟩
def l019 : Local := ⟨"$loadField11", (.int .w8 .unsigned .machine), "$loadField11"⟩
def k019 : KeyBinding := ⟨⟨l019, 19, 19⟩, 95113082924288762226890982167, 95113082924288762226890982167, by rfl, by rfl⟩
def l020 : Local := ⟨"$equalityLeft12", (.int .w8 .unsigned .machine), "$equalityLeft12"⟩
def k020 : KeyBinding := ⟨⟨l020, 20, 20⟩, 1614356686065124257657072353508533392, 1614356686065124257657072353508533392, by rfl, by rfl⟩
def l021 : Local := ⟨"$equalityRight13", (.int .w8 .unsigned .machine), "$equalityRight13"⟩
def k021 : KeyBinding := ⟨⟨l021, 21, 21⟩, 414889668318736934217869328161320948229, 414889668318736934217869328161320948229, by rfl, by rfl⟩
def l022 : Local := ⟨"$shortCircuitLeft14", .bool, "$shortCircuitLeft14"⟩
def k022 : KeyBinding := ⟨⟨l022, 22, 22⟩, 7043883131761792356860345365412879587085599019, 7043883131761792356860345365412879587085599019, by rfl, by rfl⟩
def l023 : Local := ⟨"$shortCircuitResult15", .bool, "$shortCircuitResult15"⟩
def k023 : KeyBinding := ⟨⟨l023, 23, 23⟩, 465241436969734623378268951040155728168954300557858, 465241436969734623378268951040155728168954300557858, by rfl, by rfl⟩
def l024 : Local := ⟨"$index16", (.int .w64 .unsigned .size), "$index16"⟩
def k024 : KeyBinding := ⟨⟨l024, 24, 24⟩, 21801708294406119084, 21801708294406119084, by rfl, by rfl⟩
def l025 : Local := ⟨"$loadField17", (.int .w8 .unsigned .machine), "$loadField17"⟩
def k025 : KeyBinding := ⟨⟨l025, 25, 25⟩, 95113082924288762226890982173, 95113082924288762226890982173, by rfl, by rfl⟩
def l026 : Local := ⟨"$equalityLeft18", (.int .w8 .unsigned .machine), "$equalityLeft18"⟩
def k026 : KeyBinding := ⟨⟨l026, 26, 26⟩, 1614356686065124257657072353508533398, 1614356686065124257657072353508533398, by rfl, by rfl⟩
def l027 : Local := ⟨"$equalityRight19", (.int .w8 .unsigned .machine), "$equalityRight19"⟩
def k027 : KeyBinding := ⟨⟨l027, 27, 27⟩, 414889668318736934217869328161320948235, 414889668318736934217869328161320948235, by rfl, by rfl⟩
def l028 : Local := ⟨"$index20", (.int .w64 .unsigned .size), "$index20"⟩
def k028 : KeyBinding := ⟨⟨l028, 28, 28⟩, 21801708294406119335, 21801708294406119335, by rfl, by rfl⟩
def l029 : Local := ⟨"$loadField21", (.int .w8 .unsigned .machine), "$loadField21"⟩
def k029 : KeyBinding := ⟨⟨l029, 29, 29⟩, 95113082924288762226890982424, 95113082924288762226890982424, by rfl, by rfl⟩
def l030 : Local := ⟨"$initializer22", (.int .w8 .unsigned .machine), "$initializer22"⟩
def k030 : KeyBinding := ⟨⟨l030, 30, 30⟩, 6281874632695648844008905309079355, 6281874632695648844008905309079355, by rfl, by rfl⟩
def l031 : Local := ⟨"d@5227", (.int .w8 .unsigned .machine), "d@5227"⟩
def k031 : KeyBinding := ⟨⟨l031, 31, 31⟩, 401657932300155, 401657932300155, by rfl, by rfl⟩
def l032 : Local := ⟨"$compoundPlace23", (.int .w64 .unsigned .size), "$compoundPlace23"⟩
def k032 : KeyBinding := ⟨⟨l032, 32, 32⟩, 414878657837218568599618539331819792100, 414878657837218568599618539331819792100, by rfl, by rfl⟩
def l033 : Local := ⟨"$assignmentRhs24", (.int .w64 .unsigned .size), "$assignmentRhs24"⟩
def k033 : KeyBinding := ⟨⟨l033, 33, 33⟩, 414867776532086950764889986999425774849, 414867776532086950764889986999425774849, by rfl, by rfl⟩
def l034 : Local := ⟨"$equalityLeft25", (.int .w8 .unsigned .machine), "$equalityLeft25"⟩
def k034 : KeyBinding := ⟨⟨l034, 34, 34⟩, 1614356686065124257657072353508533652, 1614356686065124257657072353508533652, by rfl, by rfl⟩
def l035 : Local := ⟨"$equalityRight26", (.int .w8 .unsigned .machine), "$equalityRight26"⟩
def k035 : KeyBinding := ⟨⟨l035, 35, 35⟩, 414889668318736934217869328161320948489, 414889668318736934217869328161320948489, by rfl, by rfl⟩
def l036 : Local := ⟨"$assignmentRhs27", .bool, "$assignmentRhs27"⟩
def k036 : KeyBinding := ⟨⟨l036, 36, 36⟩, 414867776532086950764889986999425774852, 414867776532086950764889986999425774852, by rfl, by rfl⟩
def l037 : Local := ⟨"$compoundPlace28", (.int .w64 .signed .machine), "$compoundPlace28"⟩
def k037 : KeyBinding := ⟨⟨l037, 37, 37⟩, 414878657837218568599618539331819792105, 414878657837218568599618539331819792105, by rfl, by rfl⟩
def l038 : Local := ⟨"$assignmentRhs29", (.int .w64 .signed .machine), "$assignmentRhs29"⟩
def k038 : KeyBinding := ⟨⟨l038, 38, 38⟩, 414867776532086950764889986999425774854, 414867776532086950764889986999425774854, by rfl, by rfl⟩
def l039 : Local := ⟨"$equalityLeft30", (.int .w64 .unsigned .size), "$equalityLeft30"⟩
def k039 : KeyBinding := ⟨⟨l039, 39, 39⟩, 1614356686065124257657072353508533904, 1614356686065124257657072353508533904, by rfl, by rfl⟩
def l040 : Local := ⟨"$equalityRight31", (.int .w64 .unsigned .size), "$equalityRight31"⟩
def k040 : KeyBinding := ⟨⟨l040, 40, 40⟩, 414889668318736934217869328161320948741, 414889668318736934217869328161320948741, by rfl, by rfl⟩
def l041 : Local := ⟨"$shortCircuitLeft32", .bool, "$shortCircuitLeft32"⟩
def k041 : KeyBinding := ⟨⟨l041, 41, 41⟩, 7043883131761792356860345365412879587085599531, 7043883131761792356860345365412879587085599531, by rfl, by rfl⟩
def l042 : Local := ⟨"$shortCircuitResult33", .bool, "$shortCircuitResult33"⟩
def k042 : KeyBinding := ⟨⟨l042, 42, 42⟩, 465241436969734623378268951040155728168954300558370, 465241436969734623378268951040155728168954300558370, by rfl, by rfl⟩
def l043 : Local := ⟨"$equalityLeft34", (.int .w8 .unsigned .machine), "$equalityLeft34"⟩
def k043 : KeyBinding := ⟨⟨l043, 43, 43⟩, 1614356686065124257657072353508533908, 1614356686065124257657072353508533908, by rfl, by rfl⟩
def l044 : Local := ⟨"$equalityRight35", (.int .w8 .unsigned .machine), "$equalityRight35"⟩
def k044 : KeyBinding := ⟨⟨l044, 44, 44⟩, 414889668318736934217869328161320948745, 414889668318736934217869328161320948745, by rfl, by rfl⟩
def l045 : Local := ⟨"$compoundPlace36", (.int .w64 .signed .machine), "$compoundPlace36"⟩
def k045 : KeyBinding := ⟨⟨l045, 45, 45⟩, 414878657837218568599618539331819792360, 414878657837218568599618539331819792360, by rfl, by rfl⟩
def l046 : Local := ⟨"$assignmentRhs37", (.int .w64 .signed .machine), "$assignmentRhs37"⟩
def k046 : KeyBinding := ⟨⟨l046, 46, 46⟩, 414867776532086950764889986999425775109, 414867776532086950764889986999425775109, by rfl, by rfl⟩
def l047 : Local := ⟨"$equalityLeft38", (.int .w64 .signed .machine), "$equalityLeft38"⟩
def k047 : KeyBinding := ⟨⟨l047, 47, 47⟩, 1614356686065124257657072353508533912, 1614356686065124257657072353508533912, by rfl, by rfl⟩
def l048 : Local := ⟨"$equalityRight39", (.int .w64 .signed .machine), "$equalityRight39"⟩
def k048 : KeyBinding := ⟨⟨l048, 48, 48⟩, 414889668318736934217869328161320948749, 414889668318736934217869328161320948749, by rfl, by rfl⟩
def l049 : Local := ⟨"$callArgument40", (.int .w64 .unsigned .size), "$callArgument40"⟩
def k049 : KeyBinding := ⟨⟨l049, 49, 49⟩, 1614312681076809047063739452052891511, 1614312681076809047063739452052891511, by rfl, by rfl⟩
def l050 : Local := ⟨"$callResult41", (.int .w8 .unsigned .machine), "$callResult41"⟩
def k050 : KeyBinding := ⟨⟨l050, 50, 50⟩, 24441137353735740853503286531506, 24441137353735740853503286531506, by rfl, by rfl⟩
def l051 : Local := ⟨"$initializer42", (.int .w8 .unsigned .machine), "$initializer42"⟩
def k051 : KeyBinding := ⟨⟨l051, 51, 51⟩, 6281874632695648844008905309079869, 6281874632695648844008905309079869, by rfl, by rfl⟩
def l052 : Local := ⟨"t@5472", (.int .w8 .unsigned .machine), "t@5472"⟩
def k052 : KeyBinding := ⟨⟨l052, 52, 52⟩, 419596410722445, 419596410722445, by rfl, by rfl⟩
def l053 : Local := ⟨"$lhs43", (.int .w8 .unsigned .machine), "$lhs43"⟩
def k053 : KeyBinding := ⟨⟨l053, 53, 53⟩, 330096837840089, 330096837840089, by rfl, by rfl⟩
def l054 : Local := ⟨"$rhs44", (.int .w8 .unsigned .machine), "$rhs44"⟩
def k054 : KeyBinding := ⟨⟨l054, 54, 54⟩, 330123012662496, 330123012662496, by rfl, by rfl⟩
def l055 : Local := ⟨"$assignmentRhs45", (.int .w64 .signed .machine), "$assignmentRhs45"⟩
def k055 : KeyBinding := ⟨⟨l055, 55, 55⟩, 414867776532086950764889986999425775364, 414867776532086950764889986999425775364, by rfl, by rfl⟩
def l056 : Local := ⟨"$lhs46", (.int .w8 .unsigned .machine), "$lhs46"⟩
def k056 : KeyBinding := ⟨⟨l056, 56, 56⟩, 330096837840092, 330096837840092, by rfl, by rfl⟩
def l057 : Local := ⟨"$rhs47", (.int .w8 .unsigned .machine), "$rhs47"⟩
def k057 : KeyBinding := ⟨⟨l057, 57, 57⟩, 330123012662499, 330123012662499, by rfl, by rfl⟩
def l058 : Local := ⟨"$assignmentRhs48", (.int .w64 .signed .machine), "$assignmentRhs48"⟩
def k058 : KeyBinding := ⟨⟨l058, 58, 58⟩, 414867776532086950764889986999425775367, 414867776532086950764889986999425775367, by rfl, by rfl⟩
def l059 : Local := ⟨"$compoundPlace49", (.int .w64 .unsigned .size), "$compoundPlace49"⟩
def k059 : KeyBinding := ⟨⟨l059, 59, 59⟩, 414878657837218568599618539331819792620, 414878657837218568599618539331819792620, by rfl, by rfl⟩
def l060 : Local := ⟨"$assignmentRhs50", (.int .w64 .unsigned .size), "$assignmentRhs50"⟩
def k060 : KeyBinding := ⟨⟨l060, 60, 60⟩, 414867776532086950764889986999425775616, 414867776532086950764889986999425775616, by rfl, by rfl⟩
def l061 : Local := ⟨"$equalityLeft51", (.int .w64 .unsigned .size), "$equalityLeft51"⟩
def k061 : KeyBinding := ⟨⟨l061, 61, 61⟩, 1614356686065124257657072353508534419, 1614356686065124257657072353508534419, by rfl, by rfl⟩
def l062 : Local := ⟨"$equalityRight52", (.int .w64 .unsigned .size), "$equalityRight52"⟩
def k062 : KeyBinding := ⟨⟨l062, 62, 62⟩, 414889668318736934217869328161320949256, 414889668318736934217869328161320949256, by rfl, by rfl⟩
def l063 : Local := ⟨"$initializer53", (.int .w64 .signed .machine), "$initializer53"⟩
def k063 : KeyBinding := ⟨⟨l063, 63, 63⟩, 6281874632695648844008905309080127, 6281874632695648844008905309080127, by rfl, by rfl⟩
def l064 : Local := ⟨"exponent@5850", (.int .w64 .signed .machine), "exponent@5850"⟩
def k064 : KeyBinding := ⟨⟨l064, 64, 64⟩, 29844423479041737591300033337745, 29844423479041737591300033337745, by rfl, by rfl⟩
def l065 : Local := ⟨"$lhs54", (.int .w64 .unsigned .size), "$lhs54"⟩
def k065 : KeyBinding := ⟨⟨l065, 65, 65⟩, 330096837840347, 330096837840347, by rfl, by rfl⟩
def l066 : Local := ⟨"$rhs55", (.int .w64 .unsigned .size), "$rhs55"⟩
def k066 : KeyBinding := ⟨⟨l066, 66, 66⟩, 330123012662754, 330123012662754, by rfl, by rfl⟩
def l067 : Local := ⟨"$compoundPlace56", (.int .w64 .unsigned .size), "$compoundPlace56"⟩
def k067 : KeyBinding := ⟨⟨l067, 67, 67⟩, 414878657837218568599618539331819792874, 414878657837218568599618539331819792874, by rfl, by rfl⟩
def l068 : Local := ⟨"$assignmentRhs57", (.int .w64 .unsigned .size), "$assignmentRhs57"⟩
def k068 : KeyBinding := ⟨⟨l068, 68, 68⟩, 414867776532086950764889986999425775623, 414867776532086950764889986999425775623, by rfl, by rfl⟩
def l069 : Local := ⟨"$index58", (.int .w64 .unsigned .size), "$index58"⟩
def k069 : KeyBinding := ⟨⟨l069, 69, 69⟩, 21801708294406120114, 21801708294406120114, by rfl, by rfl⟩
def l070 : Local := ⟨"$loadField59", (.int .w8 .unsigned .machine), "$loadField59"⟩
def k070 : KeyBinding := ⟨⟨l070, 70, 70⟩, 95113082924288762226890983203, 95113082924288762226890983203, by rfl, by rfl⟩
def l071 : Local := ⟨"$equalityLeft60", (.int .w8 .unsigned .machine), "$equalityLeft60"⟩
def k071 : KeyBinding := ⟨⟨l071, 71, 71⟩, 1614356686065124257657072353508534675, 1614356686065124257657072353508534675, by rfl, by rfl⟩
def l072 : Local := ⟨"$equalityRight61", (.int .w8 .unsigned .machine), "$equalityRight61"⟩
def k072 : KeyBinding := ⟨⟨l072, 72, 72⟩, 414889668318736934217869328161320949512, 414889668318736934217869328161320949512, by rfl, by rfl⟩
def l073 : Local := ⟨"$initializer62", .bool, "$initializer62"⟩
def k073 : KeyBinding := ⟨⟨l073, 73, 73⟩, 6281874632695648844008905309080383, 6281874632695648844008905309080383, by rfl, by rfl⟩
def l074 : Local := ⟨"negative@5906", .bool, "negative@5906"⟩
def k074 : KeyBinding := ⟨⟨l074, 74, 74⟩, 30585479602554592033112069884533, 30585479602554592033112069884533, by rfl, by rfl⟩
def l075 : Local := ⟨"$index63", (.int .w64 .unsigned .size), "$index63"⟩
def k075 : KeyBinding := ⟨⟨l075, 75, 75⟩, 21801708294406120366, 21801708294406120366, by rfl, by rfl⟩
def l076 : Local := ⟨"$loadField64", (.int .w8 .unsigned .machine), "$loadField64"⟩
def k076 : KeyBinding := ⟨⟨l076, 76, 76⟩, 95113082924288762226890983455, 95113082924288762226890983455, by rfl, by rfl⟩
def l077 : Local := ⟨"$equalityLeft65", (.int .w8 .unsigned .machine), "$equalityLeft65"⟩
def k077 : KeyBinding := ⟨⟨l077, 77, 77⟩, 1614356686065124257657072353508534680, 1614356686065124257657072353508534680, by rfl, by rfl⟩
def l078 : Local := ⟨"$equalityRight66", (.int .w8 .unsigned .machine), "$equalityRight66"⟩
def k078 : KeyBinding := ⟨⟨l078, 78, 78⟩, 414889668318736934217869328161320949517, 414889668318736934217869328161320949517, by rfl, by rfl⟩
def l079 : Local := ⟨"$shortCircuitLeft67", .bool, "$shortCircuitLeft67"⟩
def k079 : KeyBinding := ⟨⟨l079, 79, 79⟩, 7043883131761792356860345365412879587085600307, 7043883131761792356860345365412879587085600307, by rfl, by rfl⟩
def l080 : Local := ⟨"$shortCircuitResult68", .bool, "$shortCircuitResult68"⟩
def k080 : KeyBinding := ⟨⟨l080, 80, 80⟩, 465241436969734623378268951040155728168954300559146, 465241436969734623378268951040155728168954300559146, by rfl, by rfl⟩
def l081 : Local := ⟨"$index69", (.int .w64 .unsigned .size), "$index69"⟩
def k081 : KeyBinding := ⟨⟨l081, 81, 81⟩, 21801708294406120372, 21801708294406120372, by rfl, by rfl⟩
def l082 : Local := ⟨"$loadField70", (.int .w8 .unsigned .machine), "$loadField70"⟩
def k082 : KeyBinding := ⟨⟨l082, 82, 82⟩, 95113082924288762226890983708, 95113082924288762226890983708, by rfl, by rfl⟩
def l083 : Local := ⟨"$equalityLeft71", (.int .w8 .unsigned .machine), "$equalityLeft71"⟩
def k083 : KeyBinding := ⟨⟨l083, 83, 83⟩, 1614356686065124257657072353508534933, 1614356686065124257657072353508534933, by rfl, by rfl⟩
def l084 : Local := ⟨"$equalityRight72", (.int .w8 .unsigned .machine), "$equalityRight72"⟩
def k084 : KeyBinding := ⟨⟨l084, 84, 84⟩, 414889668318736934217869328161320949770, 414889668318736934217869328161320949770, by rfl, by rfl⟩
def l085 : Local := ⟨"$compoundPlace73", (.int .w64 .unsigned .size), "$compoundPlace73"⟩
def k085 : KeyBinding := ⟨⟨l085, 85, 85⟩, 414878657837218568599618539331819793385, 414878657837218568599618539331819793385, by rfl, by rfl⟩
def l086 : Local := ⟨"$assignmentRhs74", (.int .w64 .unsigned .size), "$assignmentRhs74"⟩
def k086 : KeyBinding := ⟨⟨l086, 86, 86⟩, 414867776532086950764889986999425776134, 414867776532086950764889986999425776134, by rfl, by rfl⟩
def l087 : Local := ⟨"$lhs75", (.int .w64 .unsigned .size), "$lhs75"⟩
def k087 : KeyBinding := ⟨⟨l087, 87, 87⟩, 330096837840862, 330096837840862, by rfl, by rfl⟩
def l088 : Local := ⟨"$rhs76", (.int .w64 .unsigned .size), "$rhs76"⟩
def k088 : KeyBinding := ⟨⟨l088, 88, 88⟩, 330123012663269, 330123012663269, by rfl, by rfl⟩
def l089 : Local := ⟨"$lhs77", (.int .w64 .signed .machine), "$lhs77"⟩
def k089 : KeyBinding := ⟨⟨l089, 89, 89⟩, 330096837840864, 330096837840864, by rfl, by rfl⟩
def l090 : Local := ⟨"$rhs78", (.int .w64 .signed .machine), "$rhs78"⟩
def k090 : KeyBinding := ⟨⟨l090, 90, 90⟩, 330123012663271, 330123012663271, by rfl, by rfl⟩
def l091 : Local := ⟨"$lhs79", (.int .w64 .signed .machine), "$lhs79"⟩
def k091 : KeyBinding := ⟨⟨l091, 91, 91⟩, 330096837840866, 330096837840866, by rfl, by rfl⟩
def l092 : Local := ⟨"$rhs80", (.int .w64 .signed .machine), "$rhs80"⟩
def k092 : KeyBinding := ⟨⟨l092, 92, 92⟩, 330123012663520, 330123012663520, by rfl, by rfl⟩
def l093 : Local := ⟨"$lhs81", (.int .w64 .signed .machine), "$lhs81"⟩
def k093 : KeyBinding := ⟨⟨l093, 93, 93⟩, 330096837841115, 330096837841115, by rfl, by rfl⟩
def l094 : Local := ⟨"$index82", (.int .w64 .unsigned .size), "$index82"⟩
def k094 : KeyBinding := ⟨⟨l094, 94, 94⟩, 21801708294406120879, 21801708294406120879, by rfl, by rfl⟩
def l095 : Local := ⟨"$loadField83", (.int .w8 .unsigned .machine), "$loadField83"⟩
def k095 : KeyBinding := ⟨⟨l095, 95, 95⟩, 95113082924288762226890983968, 95113082924288762226890983968, by rfl, by rfl⟩
def l096 : Local := ⟨"$lhs84", (.int .w8 .unsigned .machine), "$lhs84"⟩
def k096 : KeyBinding := ⟨⟨l096, 96, 96⟩, 330096837841118, 330096837841118, by rfl, by rfl⟩
def l097 : Local := ⟨"$rhs85", (.int .w8 .unsigned .machine), "$rhs85"⟩
def k097 : KeyBinding := ⟨⟨l097, 97, 97⟩, 330123012663525, 330123012663525, by rfl, by rfl⟩
def l098 : Local := ⟨"$castArg86", (.int .w8 .unsigned .machine), "$castArg86"⟩
def k098 : KeyBinding := ⟨⟨l098, 98, 98⟩, 1439865885922788849849186, 1439865885922788849849186, by rfl, by rfl⟩
def l099 : Local := ⟨"$rhs87", (.int .w64 .signed .machine), "$rhs87"⟩
def k099 : KeyBinding := ⟨⟨l099, 99, 99⟩, 330123012663527, 330123012663527, by rfl, by rfl⟩
def l100 : Local := ⟨"$assignmentRhs88", (.int .w64 .signed .machine), "$assignmentRhs88"⟩
def k100 : KeyBinding := ⟨⟨l100, 100, 100⟩, 414867776532086950764889986999425776395, 414867776532086950764889986999425776395, by rfl, by rfl⟩
def l101 : Local := ⟨"$compoundPlace89", (.int .w64 .unsigned .size), "$compoundPlace89"⟩
def k101 : KeyBinding := ⟨⟨l101, 101, 101⟩, 414878657837218568599618539331819793648, 414878657837218568599618539331819793648, by rfl, by rfl⟩
def l102 : Local := ⟨"$assignmentRhs90", (.int .w64 .unsigned .size), "$assignmentRhs90"⟩
def k102 : KeyBinding := ⟨⟨l102, 102, 102⟩, 414867776532086950764889986999425776644, 414867776532086950764889986999425776644, by rfl, by rfl⟩
def l103 : Local := ⟨"$negArg91", (.int .w64 .signed .machine), "$negArg91"⟩
def k103 : KeyBinding := ⟨⟨l103, 103, 103⟩, 5603406697435080037356, 5603406697435080037356, by rfl, by rfl⟩
def l104 : Local := ⟨"$assignmentRhs92", (.int .w64 .signed .machine), "$assignmentRhs92"⟩
def k104 : KeyBinding := ⟨⟨l104, 104, 104⟩, 414867776532086950764889986999425776646, 414867776532086950764889986999425776646, by rfl, by rfl⟩
def l105 : Local := ⟨"$lhs93", (.int .w64 .signed .machine), "$lhs93"⟩
def k105 : KeyBinding := ⟨⟨l105, 105, 105⟩, 330096837841374, 330096837841374, by rfl, by rfl⟩
def l106 : Local := ⟨"$rhs94", (.int .w64 .signed .machine), "$rhs94"⟩
def k106 : KeyBinding := ⟨⟨l106, 106, 106⟩, 330123012663781, 330123012663781, by rfl, by rfl⟩
def l107 : Local := ⟨"$lhs95", (.int .w64 .signed .machine), "$lhs95"⟩
def k107 : KeyBinding := ⟨⟨l107, 107, 107⟩, 330096837841376, 330096837841376, by rfl, by rfl⟩
def l108 : Local := ⟨"$rhs96", (.int .w64 .signed .machine), "$rhs96"⟩
def k108 : KeyBinding := ⟨⟨l108, 108, 108⟩, 330123012663783, 330123012663783, by rfl, by rfl⟩
def l109 : Local := ⟨"$initializer97", (.int .w64 .signed .machine), "$initializer97"⟩
def k109 : KeyBinding := ⟨⟨l109, 109, 109⟩, 6281874632695648844008905309081159, 6281874632695648844008905309081159, by rfl, by rfl⟩
def l110 : Local := ⟨"order@6244", (.int .w64 .signed .machine), "order@6244"⟩
def k110 : KeyBinding := ⟨⟨l110, 110, 110⟩, 1806976948952409679413047, 1806976948952409679413047, by rfl, by rfl⟩
def l111 : Local := ⟨"$equalityLeft98", (.int .w64 .signed .machine), "$equalityLeft98"⟩
def k111 : KeyBinding := ⟨⟨l111, 111, 111⟩, 1614356686065124257657072353508535454, 1614356686065124257657072353508535454, by rfl, by rfl⟩
def l112 : Local := ⟨"$equalityRight99", (.int .w64 .signed .machine), "$equalityRight99"⟩
def k112 : KeyBinding := ⟨⟨l112, 112, 112⟩, 414889668318736934217869328161320950291, 414889668318736934217869328161320950291, by rfl, by rfl⟩
def l113 : Local := ⟨"$lhs100", (.int .w64 .signed .machine), "$lhs100"⟩
def k113 : KeyBinding := ⟨⟨l113, 113, 113⟩, 84834887324704004, 84834887324704004, by rfl, by rfl⟩
def l114 : Local := ⟨"$rhs101", (.int .w64 .signed .machine), "$rhs101"⟩
def k114 : KeyBinding := ⟨⟨l114, 114, 114⟩, 84841614254062347, 84841614254062347, by rfl, by rfl⟩
def l115 : Local := ⟨"$equalityLeft102", (.int .w64 .signed .machine), "$equalityLeft102"⟩
def k115 : KeyBinding := ⟨⟨l115, 115, 115⟩, 414889668318736934217867594851693081281, 414889668318736934217867594851693081281, by rfl, by rfl⟩
def l116 : Local := ⟨"$equalityRight103", (.int .w64 .signed .machine), "$equalityRight103"⟩
def k116 : KeyBinding := ⟨⟨l116, 116, 116⟩, 106626644757915392093992417337459483694134, 106626644757915392093992417337459483694134, by rfl, by rfl⟩
def l117 : Local := ⟨"$shortCircuitLeft104", .bool, "$shortCircuitLeft104"⟩
def k117 : KeyBinding := ⟨⟨l117, 117, 117⟩, 1810277964862780635713108758911110053880998946908, 1810277964862780635713108758911110053880998946908, by rfl, by rfl⟩
def l118 : Local := ⟨"$shortCircuitResult105", .bool, "$shortCircuitResult105"⟩
def k118 : KeyBinding := ⟨⟨l118, 118, 118⟩, 119567049301221798208215120417320022139421255243368275, 119567049301221798208215120417320022139421255243368275, by rfl, by rfl⟩
def l119 : Local := ⟨"$lhs106", (.int .w64 .unsigned .size), "$lhs106"⟩
def k119 : KeyBinding := ⟨⟨l119, 119, 119⟩, 84834887324704010, 84834887324704010, by rfl, by rfl⟩
def l120 : Local := ⟨"$rhs107", (.int .w64 .unsigned .size), "$rhs107"⟩
def k120 : KeyBinding := ⟨⟨l120, 120, 120⟩, 84841614254062353, 84841614254062353, by rfl, by rfl⟩
def l121 : Local := ⟨"$lhs108", (.int .w64 .unsigned .size), "$lhs108"⟩
def k121 : KeyBinding := ⟨⟨l121, 121, 121⟩, 84834887324704012, 84834887324704012, by rfl, by rfl⟩
def l122 : Local := ⟨"$rhs109", (.int .w64 .unsigned .size), "$rhs109"⟩
def k122 : KeyBinding := ⟨⟨l122, 122, 122⟩, 84841614254062355, 84841614254062355, by rfl, by rfl⟩
def l123 : Local := ⟨"$callArgument110", (.int .w64 .unsigned .size), "$callArgument110"⟩
def k123 : KeyBinding := ⟨⟨l123, 123, 123⟩, 414878359036739925095381039177592920486, 414878359036739925095381039177592920486, by rfl, by rfl⟩
def l124 : Local := ⟨"$callResult111", (.int .w8 .unsigned .machine), "$callResult111"⟩
def k124 : KeyBinding := ⟨⟨l124, 124, 124⟩, 6281372299910085399350344638398945, 6281372299910085399350344638398945, by rfl, by rfl⟩
def l125 : Local := ⟨"$equalityLeft112", (.int .w8 .unsigned .machine), "$equalityLeft112"⟩
def k125 : KeyBinding := ⟨⟨l125, 125, 125⟩, 414889668318736934217867594851693081538, 414889668318736934217867594851693081538, by rfl, by rfl⟩
def l126 : Local := ⟨"$equalityRight113", (.int .w8 .unsigned .machine), "$equalityRight113"⟩
def k126 : KeyBinding := ⟨⟨l126, 126, 126⟩, 106626644757915392093992417337459483694391, 106626644757915392093992417337459483694391, by rfl, by rfl⟩
def l127 : Local := ⟨"$compoundPlace114", (.int .w64 .unsigned .size), "$compoundPlace114"⟩
def k127 : KeyBinding := ⟨⟨l127, 127, 127⟩, 106623815064165172130101964608277686503190, 106623815064165172130101964608277686503190, by rfl, by rfl⟩
def l128 : Local := ⟨"$assignmentRhs115", (.int .w64 .unsigned .size), "$assignmentRhs115"⟩
def k128 : KeyBinding := ⟨⟨l128, 128, 128⟩, 106621018568746346346576726658852424069427, 106621018568746346346576726658852424069427, by rfl, by rfl⟩
def l129 : Local := ⟨"$lhs116", (.int .w64 .signed .machine), "$lhs116"⟩
def k129 : KeyBinding := ⟨⟨l129, 129, 129⟩, 84834887324704267, 84834887324704267, by rfl, by rfl⟩
def l130 : Local := ⟨"$rhs117", (.int .w64 .signed .machine), "$rhs117"⟩
def k130 : KeyBinding := ⟨⟨l130, 130, 130⟩, 84841614254062610, 84841614254062610, by rfl, by rfl⟩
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
def lc15 : List (Local × Nat) := [(l120, 120), (l121, 121), (l122, 122), (l123, 123), (l124, 124), (l125, 125), (l126, 126), (l127, 127)]
def hc15 : List KeyBinding := [k120, k121, k122, k123, k124, k125, k126, k127]
def ks15 : List KeyBinding := [k000, k001, k002, k003, k004, k005, k006, k007, k008, k009, k010, k011, k012, k013, k014, k015, k016, k017, k018, k019, k020, k021, k022, k023, k024, k025, k026, k027, k028, k029, k030, k031, k032, k033, k034, k035, k036, k037, k038, k039, k040, k041, k042, k043, k044, k045, k046, k047, k048, k049, k050, k051, k052, k053, k054, k055, k056, k057, k058, k059, k060, k061, k062, k063, k064, k065, k066, k067, k068, k069, k070, k071, k072, k073, k074, k075, k076, k077, k078, k079, k080, k081, k082, k083, k084, k085, k086, k087, k088, k089, k090, k091, k092, k093, k094, k095, k096, k097, k098, k099, k100, k101, k102, k103, k104, k105, k106, k107, k108, k109, k110, k111, k112, k113, k114, k115, k116, k117, k118, k119, k120, k121, k122, k123, k124, k125, k126, k127]
theorem fast15 : hc15.foldlM keyedStep ks14 = .ok ks15 := by rfl
theorem bindCut15 (tail : List (Local × Nat)) :
    (lc15 ++ tail).foldl bindingStep (ks14.map KeyBinding.value) = tail.foldl bindingStep (ks15.map KeyBinding.value) := by
  simpa only [List.map_nil] using keyedCut lc15 tail hc15 ks14 ks15 (by rfl) fast15
def lc16 : List (Local × Nat) := [(l128, 128), (l129, 129), (l130, 130)]
def hc16 : List KeyBinding := [k128, k129, k130]
def ks16 : List KeyBinding := [k000, k001, k002, k003, k004, k005, k006, k007, k008, k009, k010, k011, k012, k013, k014, k015, k016, k017, k018, k019, k020, k021, k022, k023, k024, k025, k026, k027, k028, k029, k030, k031, k032, k033, k034, k035, k036, k037, k038, k039, k040, k041, k042, k043, k044, k045, k046, k047, k048, k049, k050, k051, k052, k053, k054, k055, k056, k057, k058, k059, k060, k061, k062, k063, k064, k065, k066, k067, k068, k069, k070, k071, k072, k073, k074, k075, k076, k077, k078, k079, k080, k081, k082, k083, k084, k085, k086, k087, k088, k089, k090, k091, k092, k093, k094, k095, k096, k097, k098, k099, k100, k101, k102, k103, k104, k105, k106, k107, k108, k109, k110, k111, k112, k113, k114, k115, k116, k117, k118, k119, k120, k121, k122, k123, k124, k125, k126, k127, k128, k129, k130]
theorem fast16 : hc16.foldlM keyedStep ks15 = .ok ks16 := by rfl
theorem bindCut16 (tail : List (Local × Nat)) :
    (lc16 ++ tail).foldl bindingStep (ks15.map KeyBinding.value) = tail.foldl bindingStep (ks16.map KeyBinding.value) := by
  simpa only [List.map_nil] using keyedCut lc16 tail hc16 ks15 ks16 (by rfl) fast16
theorem indexed_eq : fn_938.locals.zipIdx = (lc00 ++ (lc01 ++ (lc02 ++ (lc03 ++ (lc04 ++ (lc05 ++ (lc06 ++ (lc07 ++ (lc08 ++ (lc09 ++ (lc10 ++ (lc11 ++ (lc12 ++ (lc13 ++ (lc14 ++ (lc15 ++ (lc16 ++ []))))))))))))))))) := by rfl
theorem bindings_eq : fn_938.locals.zipIdx.foldl bindingStep [] = ks16.map KeyBinding.value := by
  rw [indexed_eq]
  rw [bindCut00, bindCut01, bindCut02, bindCut03, bindCut04, bindCut05, bindCut06, bindCut07, bindCut08, bindCut09, bindCut10, bindCut11, bindCut12, bindCut13, bindCut14, bindCut15, bindCut16]
  rfl
end CheckCost.Contract.Frames.F11
