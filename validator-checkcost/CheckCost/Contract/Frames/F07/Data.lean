import CheckCost.Contract.Keyed
set_option maxRecDepth 65536
set_option maxHeartbeats 0
open Validator.Showcase.FragmentV1 LaserFragment

-- @ref LLP 0010.002#2-choices — verified numeric root search; no hash injectivity assumption.
namespace CheckCost.Contract.Frames.F07
open CheckCost.Contract
def l000 : Local := ⟨"c@606", (.int .w8 .unsigned .machine), "c@606"⟩
def k000 : KeyBinding := ⟨⟨l000, 0, 0⟩, 1558508927045, 1558508927045, by rfl, by rfl⟩
def l001 : Local := ⟨"$eagerPredicateArgument0", (.int .w8 .unsigned .machine), "$eagerPredicateArgument0"⟩
def k001 : KeyBinding := ⟨⟨l001, 1, 1⟩, 7895820162143274229274192096830653123469914007812378245957, 7895820162143274229274192096830653123469914007812378245957, by rfl, by rfl⟩
def l002 : Local := ⟨"$lhs1", (.int .w8 .unsigned .machine), "$lhs1"⟩
def k002 : KeyBinding := ⟨⟨l002, 2, 2⟩, 1284423493538, 1284423493538, by rfl, by rfl⟩
def l003 : Local := ⟨"$rhs2", (.int .w8 .unsigned .machine), "$rhs2"⟩
def k003 : KeyBinding := ⟨⟨l003, 3, 3⟩, 1284525341097, 1284525341097, by rfl, by rfl⟩
def l004 : Local := ⟨"$shortCircuitLeft3", .bool, "$shortCircuitLeft3"⟩
def k004 : KeyBinding := ⟨⟨l004, 4, 4⟩, 27408105571057557808795118153357508120955640, 27408105571057557808795118153357508120955640, by rfl, by rfl⟩
def l005 : Local := ⟨"$shortCircuitResult4", .bool, "$shortCircuitResult4"⟩
def k005 : KeyBinding := ⟨⟨l005, 5, 5⟩, 1810277964862780635713108758911111782758577044975, 1810277964862780635713108758911111782758577044975, by rfl, by rfl⟩
def l006 : Local := ⟨"$lhs5", (.int .w8 .unsigned .machine), "$lhs5"⟩
def k006 : KeyBinding := ⟨⟨l006, 6, 6⟩, 1284423493542, 1284423493542, by rfl, by rfl⟩
def l007 : Local := ⟨"$rhs6", (.int .w8 .unsigned .machine), "$rhs6"⟩
def k007 : KeyBinding := ⟨⟨l007, 7, 7⟩, 1284525341101, 1284525341101, by rfl, by rfl⟩
def l008 : Local := ⟨"$shortCircuitLeft7", .bool, "$shortCircuitLeft7"⟩
def k008 : KeyBinding := ⟨⟨l008, 8, 8⟩, 27408105571057557808795118153357508120955644, 27408105571057557808795118153357508120955644, by rfl, by rfl⟩
def l009 : Local := ⟨"$shortCircuitResult8", .bool, "$shortCircuitResult8"⟩
def k009 : KeyBinding := ⟨⟨l009, 9, 9⟩, 1810277964862780635713108758911111782758577044979, 1810277964862780635713108758911111782758577044979, by rfl, by rfl⟩
def l010 : Local := ⟨"$lhs9", (.int .w8 .unsigned .machine), "$lhs9"⟩
def k010 : KeyBinding := ⟨⟨l010, 10, 10⟩, 1284423493546, 1284423493546, by rfl, by rfl⟩
def l011 : Local := ⟨"$rhs10", (.int .w8 .unsigned .machine), "$rhs10"⟩
def k011 : KeyBinding := ⟨⟨l011, 11, 11⟩, 330123012661721, 330123012661721, by rfl, by rfl⟩
def l012 : Local := ⟨"$shortCircuitLeft11", .bool, "$shortCircuitLeft11"⟩
def k012 : KeyBinding := ⟨⟨l012, 12, 12⟩, 7043883131761792356860345365412879587085599016, 7043883131761792356860345365412879587085599016, by rfl, by rfl⟩
def l013 : Local := ⟨"$shortCircuitResult12", .bool, "$shortCircuitResult12"⟩
def k013 : KeyBinding := ⟨⟨l013, 13, 13⟩, 465241436969734623378268951040155728168954300557855, 465241436969734623378268951040155728168954300557855, by rfl, by rfl⟩
def l014 : Local := ⟨"$lhs13", (.int .w8 .unsigned .machine), "$lhs13"⟩
def k014 : KeyBinding := ⟨⟨l014, 14, 14⟩, 330096837839318, 330096837839318, by rfl, by rfl⟩
def l015 : Local := ⟨"$rhs14", (.int .w8 .unsigned .machine), "$rhs14"⟩
def k015 : KeyBinding := ⟨⟨l015, 15, 15⟩, 330123012661725, 330123012661725, by rfl, by rfl⟩
def l016 : Local := ⟨"$shortCircuitLeft15", .bool, "$shortCircuitLeft15"⟩
def k016 : KeyBinding := ⟨⟨l016, 16, 16⟩, 7043883131761792356860345365412879587085599020, 7043883131761792356860345365412879587085599020, by rfl, by rfl⟩
def l017 : Local := ⟨"$shortCircuitResult16", .bool, "$shortCircuitResult16"⟩
def k017 : KeyBinding := ⟨⟨l017, 17, 17⟩, 465241436969734623378268951040155728168954300557859, 465241436969734623378268951040155728168954300557859, by rfl, by rfl⟩
def l018 : Local := ⟨"$eagerPredicateArgument17", (.int .w8 .unsigned .machine), "$eagerPredicateArgument17"⟩
def k018 : KeyBinding := ⟨⟨l018, 18, 18⟩, 2029225781670821476923467368885477852731767900007781209211262, 2029225781670821476923467368885477852731767900007781209211262, by rfl, by rfl⟩
def l019 : Local := ⟨"$lhs18", (.int .w8 .unsigned .machine), "$lhs18"⟩
def k019 : KeyBinding := ⟨⟨l019, 19, 19⟩, 330096837839323, 330096837839323, by rfl, by rfl⟩
def l020 : Local := ⟨"$rhs19", (.int .w8 .unsigned .machine), "$rhs19"⟩
def k020 : KeyBinding := ⟨⟨l020, 20, 20⟩, 330123012661730, 330123012661730, by rfl, by rfl⟩
def l021 : Local := ⟨"$shortCircuitLeft20", .bool, "$shortCircuitLeft20"⟩
def k021 : KeyBinding := ⟨⟨l021, 21, 21⟩, 7043883131761792356860345365412879587085599272, 7043883131761792356860345365412879587085599272, by rfl, by rfl⟩
def l022 : Local := ⟨"$shortCircuitResult21", .bool, "$shortCircuitResult21"⟩
def k022 : KeyBinding := ⟨⟨l022, 22, 22⟩, 465241436969734623378268951040155728168954300558111, 465241436969734623378268951040155728168954300558111, by rfl, by rfl⟩
def l023 : Local := ⟨"$lhs22", (.int .w8 .unsigned .machine), "$lhs22"⟩
def k023 : KeyBinding := ⟨⟨l023, 23, 23⟩, 330096837839574, 330096837839574, by rfl, by rfl⟩
def l024 : Local := ⟨"$rhs23", (.int .w8 .unsigned .machine), "$rhs23"⟩
def k024 : KeyBinding := ⟨⟨l024, 24, 24⟩, 330123012661981, 330123012661981, by rfl, by rfl⟩
def l025 : Local := ⟨"$shortCircuitLeft24", .bool, "$shortCircuitLeft24"⟩
def k025 : KeyBinding := ⟨⟨l025, 25, 25⟩, 7043883131761792356860345365412879587085599276, 7043883131761792356860345365412879587085599276, by rfl, by rfl⟩
def l026 : Local := ⟨"$shortCircuitResult25", .bool, "$shortCircuitResult25"⟩
def k026 : KeyBinding := ⟨⟨l026, 26, 26⟩, 465241436969734623378268951040155728168954300558115, 465241436969734623378268951040155728168954300558115, by rfl, by rfl⟩
def l027 : Local := ⟨"$equalityLeft26", (.int .w8 .unsigned .machine), "$equalityLeft26"⟩
def k027 : KeyBinding := ⟨⟨l027, 27, 27⟩, 1614356686065124257657072353508533653, 1614356686065124257657072353508533653, by rfl, by rfl⟩
def l028 : Local := ⟨"$equalityRight27", (.int .w8 .unsigned .machine), "$equalityRight27"⟩
def k028 : KeyBinding := ⟨⟨l028, 28, 28⟩, 414889668318736934217869328161320948490, 414889668318736934217869328161320948490, by rfl, by rfl⟩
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
def lc03 : List (Local × Nat) := [(l024, 24), (l025, 25), (l026, 26), (l027, 27), (l028, 28)]
def hc03 : List KeyBinding := [k024, k025, k026, k027, k028]
def ks03 : List KeyBinding := [k000, k001, k002, k003, k004, k005, k006, k007, k008, k009, k010, k011, k012, k013, k014, k015, k016, k017, k018, k019, k020, k021, k022, k023, k024, k025, k026, k027, k028]
theorem fast03 : hc03.foldlM keyedStep ks02 = .ok ks03 := by rfl
theorem bindCut03 (tail : List (Local × Nat)) :
    (lc03 ++ tail).foldl bindingStep (ks02.map KeyBinding.value) = tail.foldl bindingStep (ks03.map KeyBinding.value) := by
  simpa only [List.map_nil] using keyedCut lc03 tail hc03 ks02 ks03 (by rfl) fast03
theorem indexed_eq : fn_943.locals.zipIdx = (lc00 ++ (lc01 ++ (lc02 ++ (lc03 ++ [])))) := by rfl
theorem bindings_eq : fn_943.locals.zipIdx.foldl bindingStep [] = ks03.map KeyBinding.value := by
  rw [indexed_eq]
  rw [bindCut00, bindCut01, bindCut02, bindCut03]
  rfl
end CheckCost.Contract.Frames.F07
