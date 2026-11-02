import CheckCost.Contract.Keyed
set_option maxRecDepth 65536
set_option maxHeartbeats 0
open Validator.Showcase.FragmentV1 LaserFragment

-- @ref LLP 0010.002#2-choices — verified numeric root search; no hash injectivity assumption.
namespace CheckCost.Contract.Frames.F14
open CheckCost.Contract
def l000 : Local := ⟨"c@429", (.int .w8 .unsigned .machine), "c@429"⟩
def k000 : KeyBinding := ⟨⟨l000, 0, 0⟩, 1558508795464, 1558508795464, by rfl, by rfl⟩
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
def l018 : Local := ⟨"$lhs17", (.int .w8 .unsigned .machine), "$lhs17"⟩
def k018 : KeyBinding := ⟨⟨l018, 18, 18⟩, 330096837839322, 330096837839322, by rfl, by rfl⟩
def l019 : Local := ⟨"$rhs18", (.int .w8 .unsigned .machine), "$rhs18"⟩
def k019 : KeyBinding := ⟨⟨l019, 19, 19⟩, 330123012661729, 330123012661729, by rfl, by rfl⟩
def l020 : Local := ⟨"$shortCircuitLeft19", .bool, "$shortCircuitLeft19"⟩
def k020 : KeyBinding := ⟨⟨l020, 20, 20⟩, 7043883131761792356860345365412879587085599024, 7043883131761792356860345365412879587085599024, by rfl, by rfl⟩
def l021 : Local := ⟨"$shortCircuitResult20", .bool, "$shortCircuitResult20"⟩
def k021 : KeyBinding := ⟨⟨l021, 21, 21⟩, 465241436969734623378268951040155728168954300558110, 465241436969734623378268951040155728168954300558110, by rfl, by rfl⟩
def l022 : Local := ⟨"$lhs21", (.int .w8 .unsigned .machine), "$lhs21"⟩
def k022 : KeyBinding := ⟨⟨l022, 22, 22⟩, 330096837839573, 330096837839573, by rfl, by rfl⟩
def l023 : Local := ⟨"$rhs22", (.int .w8 .unsigned .machine), "$rhs22"⟩
def k023 : KeyBinding := ⟨⟨l023, 23, 23⟩, 330123012661980, 330123012661980, by rfl, by rfl⟩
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
theorem indexed_eq : fn_941.locals.zipIdx = (lc00 ++ (lc01 ++ (lc02 ++ []))) := by rfl
theorem bindings_eq : fn_941.locals.zipIdx.foldl bindingStep [] = ks02.map KeyBinding.value := by
  rw [indexed_eq]
  rw [bindCut00, bindCut01, bindCut02]
  rfl
end CheckCost.Contract.Frames.F14
