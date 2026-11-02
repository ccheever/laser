import CheckCost.Contract.Keyed
set_option maxRecDepth 65536
set_option maxHeartbeats 0
open Validator.Showcase.FragmentV1 LaserFragment

-- @ref LLP 0010.002#2-choices — verified numeric root search; no hash injectivity assumption.
namespace CheckCost.Contract.Frames.F06
open CheckCost.Contract
def l000 : Local := ⟨"kind@937", (.int .w32 .unsigned .machine), "kind@937"⟩
def k000 : KeyBinding := ⟨⟨l000, 0, 0⟩, 27059340620511945874, 27059340620511945874, by rfl, by rfl⟩
def l001 : Local := ⟨"begin@948", (.int .w64 .unsigned .size), "begin@948"⟩
def k001 : KeyBinding := ⟨⟨l001, 1, 1⟩, 6782671991685948807156, 6782671991685948807156, by rfl, by rfl⟩
def l002 : Local := ⟨"end@961", (.int .w64 .unsigned .size), "end@961"⟩
def k002 : KeyBinding := ⟨⟨l002, 2, 2⟩, 103566003807951391, 103566003807951391, by rfl, by rfl⟩
def l003 : Local := ⟨"col@972", (.int .w64 .unsigned .size), "col@972"⟩
def k003 : KeyBinding := ⟨⟨l003, 3, 3⟩, 102990886247576616, 102990886247576616, by rfl, by rfl⟩
def l004 : Local := ⟨"s@989.ntok", (.int .w64 .unsigned .size), "s@989"⟩
def k004 : KeyBinding := ⟨⟨l004, 4, 4⟩, 1825586214466019963935314, 1628308653667, by rfl, by rfl⟩
def l005 : Local := ⟨"s@989.nref", (.int .w64 .unsigned .size), "s@989"⟩
def k005 : KeyBinding := ⟨⟨l005, 5, 4⟩, 1825586214466019963800641, 1628308653667, by rfl, by rfl⟩
def l006 : Local := ⟨"s@989.depth", (.int .w64 .unsigned .size), "s@989"⟩
def k006 : KeyBinding := ⟨⟨l006, 6, 4⟩, 469175657117767086852121260, 1628308653667, by rfl, by rfl⟩
def l007 : Local := ⟨"s@989.line", (.int .w32 .unsigned .machine), "s@989"⟩
def k007 : KeyBinding := ⟨⟨l007, 7, 4⟩, 1825586214466019929259326, 1628308653667, by rfl, by rfl⟩
def l008 : Local := ⟨"s@989.base", (.int .w64 .unsigned .size), "s@989"⟩
def k008 : KeyBinding := ⟨⟨l008, 8, 4⟩, 1825586214466019758986289, 1628308653667, by rfl, by rfl⟩
def l009 : Local := ⟨"s@989.seen", (.int .w64 .unsigned .size), "s@989"⟩
def k009 : KeyBinding := ⟨⟨l009, 9, 4⟩, 1825586214466020047814977, 1628308653667, by rfl, by rfl⟩
def l010 : Local := ⟨"s@989.first", (.int .w32 .unsigned .machine), "s@989"⟩
def k010 : KeyBinding := ⟨⟨l010, 10, 4⟩, 469175657117767095645092287, 1628308653667, by rfl, by rfl⟩
def l011 : Local := ⟨"s@989.second", (.int .w32 .unsigned .machine), "s@989"⟩
def k011 : KeyBinding := ⟨⟨l011, 11, 4⟩, 120578143879266158138097561364, 1628308653667, by rfl, by rfl⟩
def l012 : Local := ⟨"$equalityLeft0", (.int .w64 .unsigned .size), "$equalityLeft0"⟩
def k012 : KeyBinding := ⟨⟨l012, 12, 12⟩, 6281543525545230574541137562290012, 6281543525545230574541137562290012, by rfl, by rfl⟩
def l013 : Local := ⟨"$equalityRight1", (.int .w64 .unsigned .size), "$equalityRight1"⟩
def k013 : KeyBinding := ⟨⟨l013, 13, 13⟩, 1614356686065124257657079097903972561, 1614356686065124257657079097903972561, by rfl, by rfl⟩
def l014 : Local := ⟨"$index2", (.int .w64 .unsigned .size), "$index2"⟩
def k014 : KeyBinding := ⟨⟨l014, 14, 14⟩, 84831549783681398, 84831549783681398, by rfl, by rfl⟩
def l015 : Local := ⟨"$conversionArg3", (.int .w64 .unsigned .size), "$conversionArg3"⟩
def k015 : KeyBinding := ⟨⟨l015, 15, 15⟩, 1614313844055124824646701262218047431, 1614313844055124824646701262218047431, by rfl, by rfl⟩
def l016 : Local := ⟨"$optionPayload4", (.int .w32 .unsigned .machine), "$optionPayload4"⟩
def k016 : KeyBinding := ⟨⟨l016, 16, 16⟩, 1614569971376331539699335871452593099, 1614569971376331539699335871452593099, by rfl, by rfl⟩
def l017 : Local := ⟨"$receiver5", .bool, "$receiver5"⟩
def k017 : KeyBinding := ⟨⟨l017, 17, 17⟩, 1440151644720589315399353, 1440151644720589315399353, by rfl, by rfl⟩
def l018 : Local := ⟨"$receiver6", (.int .w32 .unsigned .machine), "$receiver6"⟩
def k018 : KeyBinding := ⟨⟨l018, 18, 18⟩, 1440151644720589315399354, 1440151644720589315399354, by rfl, by rfl⟩
def l019 : Local := ⟨"$assignmentRhs7", (.int .w32 .unsigned .machine), "$assignmentRhs7"⟩
def k019 : KeyBinding := ⟨⟨l019, 19, 19⟩, 1614271504015902532159105007779866833, 1614271504015902532159105007779866833, by rfl, by rfl⟩
def l020 : Local := ⟨"$index8", (.int .w64 .unsigned .size), "$index8"⟩
def k020 : KeyBinding := ⟨⟨l020, 20, 20⟩, 84831549783681404, 84831549783681404, by rfl, by rfl⟩
def l021 : Local := ⟨"$conversionArg9", (.int .w64 .unsigned .size), "$conversionArg9"⟩
def k021 : KeyBinding := ⟨⟨l021, 21, 21⟩, 1614313844055124824646701262218047437, 1614313844055124824646701262218047437, by rfl, by rfl⟩
def l022 : Local := ⟨"$optionPayload10", (.int .w32 .unsigned .machine), "$optionPayload10"⟩
def k022 : KeyBinding := ⟨⟨l022, 22, 22⟩, 414944482643717205702729318963316425721, 414944482643717205702729318963316425721, by rfl, by rfl⟩
def l023 : Local := ⟨"$receiver11", .bool, "$receiver11"⟩
def k023 : KeyBinding := ⟨⟨l023, 23, 23⟩, 370118972693191454057632743, 370118972693191454057632743, by rfl, by rfl⟩
def l024 : Local := ⟨"$receiver12", (.int .w32 .unsigned .machine), "$receiver12"⟩
def k024 : KeyBinding := ⟨⟨l024, 24, 24⟩, 370118972693191454057632744, 370118972693191454057632744, by rfl, by rfl⟩
def l025 : Local := ⟨"$assignmentRhs13", (.int .w32 .unsigned .machine), "$assignmentRhs13"⟩
def k025 : KeyBinding := ⟨⟨l025, 25, 25⟩, 414867776532086950764889986999425774591, 414867776532086950764889986999425774591, by rfl, by rfl⟩
def l026 : Local := ⟨"$index14", (.int .w64 .unsigned .size), "$index14"⟩
def k026 : KeyBinding := ⟨⟨l026, 26, 26⟩, 21801708294406119082, 21801708294406119082, by rfl, by rfl⟩
def l027 : Local := ⟨"$assignmentRhs15", (.int .w32 .unsigned .machine), "$assignmentRhs15"⟩
def k027 : KeyBinding := ⟨⟨l027, 27, 27⟩, 414867776532086950764889986999425774593, 414867776532086950764889986999425774593, by rfl, by rfl⟩
def l028 : Local := ⟨"$index16", (.int .w64 .unsigned .size), "$index16"⟩
def k028 : KeyBinding := ⟨⟨l028, 28, 28⟩, 21801708294406119084, 21801708294406119084, by rfl, by rfl⟩
def l029 : Local := ⟨"$conversionArg17", (.int .w64 .unsigned .size), "$conversionArg17"⟩
def k029 : KeyBinding := ⟨⟨l029, 29, 29⟩, 414878657922167079934202224390038189309, 414878657922167079934202224390038189309, by rfl, by rfl⟩
def l030 : Local := ⟨"$optionPayload18", (.int .w32 .unsigned .machine), "$optionPayload18"⟩
def k030 : KeyBinding := ⟨⟨l030, 30, 30⟩, 414944482643717205702729318963316425729, 414944482643717205702729318963316425729, by rfl, by rfl⟩
def l031 : Local := ⟨"$receiver19", .bool, "$receiver19"⟩
def k031 : KeyBinding := ⟨⟨l031, 31, 31⟩, 370118972693191454057632751, 370118972693191454057632751, by rfl, by rfl⟩
def l032 : Local := ⟨"$receiver20", (.int .w32 .unsigned .machine), "$receiver20"⟩
def k032 : KeyBinding := ⟨⟨l032, 32, 32⟩, 370118972693191454057632999, 370118972693191454057632999, by rfl, by rfl⟩
def l033 : Local := ⟨"$lhs21", (.int .w32 .unsigned .machine), "$lhs21"⟩
def k033 : KeyBinding := ⟨⟨l033, 33, 33⟩, 330096837839573, 330096837839573, by rfl, by rfl⟩
def l034 : Local := ⟨"$rhs22", (.int .w64 .signed .i53), "$rhs22"⟩
def k034 : KeyBinding := ⟨⟨l034, 34, 34⟩, 330123012661980, 330123012661980, by rfl, by rfl⟩
def l035 : Local := ⟨"$lhs23", (.int .w32 .unsigned .machine), "$lhs23"⟩
def k035 : KeyBinding := ⟨⟨l035, 35, 35⟩, 330096837839575, 330096837839575, by rfl, by rfl⟩
def l036 : Local := ⟨"$rhs24", (.int .w32 .unsigned .machine), "$rhs24"⟩
def k036 : KeyBinding := ⟨⟨l036, 36, 36⟩, 330123012661982, 330123012661982, by rfl, by rfl⟩
def l037 : Local := ⟨"$assignmentRhs25", (.int .w32 .unsigned .machine), "$assignmentRhs25"⟩
def k037 : KeyBinding := ⟨⟨l037, 37, 37⟩, 414867776532086950764889986999425774850, 414867776532086950764889986999425774850, by rfl, by rfl⟩
def l038 : Local := ⟨"$compoundPlace26", (.int .w64 .unsigned .size), "$compoundPlace26"⟩
def k038 : KeyBinding := ⟨⟨l038, 38, 38⟩, 414878657837218568599618539331819792103, 414878657837218568599618539331819792103, by rfl, by rfl⟩
def l039 : Local := ⟨"$assignmentRhs27", (.int .w64 .unsigned .size), "$assignmentRhs27"⟩
def k039 : KeyBinding := ⟨⟨l039, 39, 39⟩, 414867776532086950764889986999425774852, 414867776532086950764889986999425774852, by rfl, by rfl⟩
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
theorem indexed_eq : fn_933.locals.zipIdx = (lc00 ++ (lc01 ++ (lc02 ++ (lc03 ++ (lc04 ++ []))))) := by rfl
theorem bindings_eq : fn_933.locals.zipIdx.foldl bindingStep [] = ks04.map KeyBinding.value := by
  rw [indexed_eq]
  rw [bindCut00, bindCut01, bindCut02, bindCut03, bindCut04]
  rfl
end CheckCost.Contract.Frames.F06
