import CheckCost.Contract.Keyed
set_option maxRecDepth 65536
set_option maxHeartbeats 0
open Validator.Showcase.FragmentV1 LaserFragment

-- @ref LLP 0010.002#2-choices — verified numeric root search; no hash injectivity assumption.
namespace CheckCost.Contract.Frames.F15
open CheckCost.Contract
def l000 : Local := ⟨"c@5734", (.int .w8 .unsigned .machine), "c@5734"⟩
def k000 : KeyBinding := ⟨⟨l000, 0, 0⟩, 400536777737597, 400536777737597, by rfl, by rfl⟩
def l001 : Local := ⟨"next@5741", (.int .w8 .unsigned .machine), "next@5741"⟩
def k001 : KeyBinding := ⟨⟨l001, 1, 1⟩, 7011050678138733115354, 7011050678138733115354, by rfl, by rfl⟩
def l002 : Local := ⟨"$equalityLeft0", (.int .w8 .unsigned .machine), "$equalityLeft0"⟩
def k002 : KeyBinding := ⟨⟨l002, 2, 2⟩, 6281543525545230574541137562290012, 6281543525545230574541137562290012, by rfl, by rfl⟩
def l003 : Local := ⟨"$equalityRight1", (.int .w8 .unsigned .machine), "$equalityRight1"⟩
def k003 : KeyBinding := ⟨⟨l003, 3, 3⟩, 1614356686065124257657079097903972561, 1614356686065124257657079097903972561, by rfl, by rfl⟩
def l004 : Local := ⟨"$equalityLeft2", (.int .w8 .unsigned .machine), "$equalityLeft2"⟩
def k004 : KeyBinding := ⟨⟨l004, 4, 4⟩, 6281543525545230574541137562290014, 6281543525545230574541137562290014, by rfl, by rfl⟩
def l005 : Local := ⟨"$equalityRight3", (.int .w8 .unsigned .machine), "$equalityRight3"⟩
def k005 : KeyBinding := ⟨⟨l005, 5, 5⟩, 1614356686065124257657079097903972563, 1614356686065124257657079097903972563, by rfl, by rfl⟩
def l006 : Local := ⟨"$equalityLeft4", (.int .w8 .unsigned .machine), "$equalityLeft4"⟩
def k006 : KeyBinding := ⟨⟨l006, 6, 6⟩, 6281543525545230574541137562290016, 6281543525545230574541137562290016, by rfl, by rfl⟩
def l007 : Local := ⟨"$equalityRight5", (.int .w8 .unsigned .machine), "$equalityRight5"⟩
def k007 : KeyBinding := ⟨⟨l007, 7, 7⟩, 1614356686065124257657079097903972565, 1614356686065124257657079097903972565, by rfl, by rfl⟩
def l008 : Local := ⟨"$equalityLeft6", (.int .w8 .unsigned .machine), "$equalityLeft6"⟩
def k008 : KeyBinding := ⟨⟨l008, 8, 8⟩, 6281543525545230574541137562290018, 6281543525545230574541137562290018, by rfl, by rfl⟩
def l009 : Local := ⟨"$equalityRight7", (.int .w8 .unsigned .machine), "$equalityRight7"⟩
def k009 : KeyBinding := ⟨⟨l009, 9, 9⟩, 1614356686065124257657079097903972567, 1614356686065124257657079097903972567, by rfl, by rfl⟩
def l010 : Local := ⟨"$equalityLeft8", (.int .w8 .unsigned .machine), "$equalityLeft8"⟩
def k010 : KeyBinding := ⟨⟨l010, 10, 10⟩, 6281543525545230574541137562290020, 6281543525545230574541137562290020, by rfl, by rfl⟩
def l011 : Local := ⟨"$equalityRight9", (.int .w8 .unsigned .machine), "$equalityRight9"⟩
def k011 : KeyBinding := ⟨⟨l011, 11, 11⟩, 1614356686065124257657079097903972569, 1614356686065124257657079097903972569, by rfl, by rfl⟩
def l012 : Local := ⟨"$equalityLeft10", (.int .w8 .unsigned .machine), "$equalityLeft10"⟩
def k012 : KeyBinding := ⟨⟨l012, 12, 12⟩, 1614356686065124257657072353508533390, 1614356686065124257657072353508533390, by rfl, by rfl⟩
def l013 : Local := ⟨"$equalityRight11", (.int .w8 .unsigned .machine), "$equalityRight11"⟩
def k013 : KeyBinding := ⟨⟨l013, 13, 13⟩, 414889668318736934217869328161320948227, 414889668318736934217869328161320948227, by rfl, by rfl⟩
def l014 : Local := ⟨"$shortCircuitLeft12", .bool, "$shortCircuitLeft12"⟩
def k014 : KeyBinding := ⟨⟨l014, 14, 14⟩, 7043883131761792356860345365412879587085599017, 7043883131761792356860345365412879587085599017, by rfl, by rfl⟩
def l015 : Local := ⟨"$shortCircuitResult13", .bool, "$shortCircuitResult13"⟩
def k015 : KeyBinding := ⟨⟨l015, 15, 15⟩, 465241436969734623378268951040155728168954300557856, 465241436969734623378268951040155728168954300557856, by rfl, by rfl⟩
def l016 : Local := ⟨"$equalityLeft14", (.int .w8 .unsigned .machine), "$equalityLeft14"⟩
def k016 : KeyBinding := ⟨⟨l016, 16, 16⟩, 1614356686065124257657072353508533394, 1614356686065124257657072353508533394, by rfl, by rfl⟩
def l017 : Local := ⟨"$equalityRight15", (.int .w8 .unsigned .machine), "$equalityRight15"⟩
def k017 : KeyBinding := ⟨⟨l017, 17, 17⟩, 414889668318736934217869328161320948231, 414889668318736934217869328161320948231, by rfl, by rfl⟩
def l018 : Local := ⟨"$equalityLeft16", (.int .w8 .unsigned .machine), "$equalityLeft16"⟩
def k018 : KeyBinding := ⟨⟨l018, 18, 18⟩, 1614356686065124257657072353508533396, 1614356686065124257657072353508533396, by rfl, by rfl⟩
def l019 : Local := ⟨"$equalityRight17", (.int .w8 .unsigned .machine), "$equalityRight17"⟩
def k019 : KeyBinding := ⟨⟨l019, 19, 19⟩, 414889668318736934217869328161320948233, 414889668318736934217869328161320948233, by rfl, by rfl⟩
def l020 : Local := ⟨"$shortCircuitLeft18", .bool, "$shortCircuitLeft18"⟩
def k020 : KeyBinding := ⟨⟨l020, 20, 20⟩, 7043883131761792356860345365412879587085599023, 7043883131761792356860345365412879587085599023, by rfl, by rfl⟩
def l021 : Local := ⟨"$shortCircuitResult19", .bool, "$shortCircuitResult19"⟩
def k021 : KeyBinding := ⟨⟨l021, 21, 21⟩, 465241436969734623378268951040155728168954300557862, 465241436969734623378268951040155728168954300557862, by rfl, by rfl⟩
def l022 : Local := ⟨"$equalityLeft20", (.int .w8 .unsigned .machine), "$equalityLeft20"⟩
def k022 : KeyBinding := ⟨⟨l022, 22, 22⟩, 1614356686065124257657072353508533647, 1614356686065124257657072353508533647, by rfl, by rfl⟩
def l023 : Local := ⟨"$equalityRight21", (.int .w8 .unsigned .machine), "$equalityRight21"⟩
def k023 : KeyBinding := ⟨⟨l023, 23, 23⟩, 414889668318736934217869328161320948484, 414889668318736934217869328161320948484, by rfl, by rfl⟩
def l024 : Local := ⟨"$equalityLeft22", (.int .w8 .unsigned .machine), "$equalityLeft22"⟩
def k024 : KeyBinding := ⟨⟨l024, 24, 24⟩, 1614356686065124257657072353508533649, 1614356686065124257657072353508533649, by rfl, by rfl⟩
def l025 : Local := ⟨"$equalityRight23", (.int .w8 .unsigned .machine), "$equalityRight23"⟩
def k025 : KeyBinding := ⟨⟨l025, 25, 25⟩, 414889668318736934217869328161320948486, 414889668318736934217869328161320948486, by rfl, by rfl⟩
def l026 : Local := ⟨"$shortCircuitLeft24", .bool, "$shortCircuitLeft24"⟩
def k026 : KeyBinding := ⟨⟨l026, 26, 26⟩, 7043883131761792356860345365412879587085599276, 7043883131761792356860345365412879587085599276, by rfl, by rfl⟩
def l027 : Local := ⟨"$shortCircuitResult25", .bool, "$shortCircuitResult25"⟩
def k027 : KeyBinding := ⟨⟨l027, 27, 27⟩, 465241436969734623378268951040155728168954300558115, 465241436969734623378268951040155728168954300558115, by rfl, by rfl⟩
def l028 : Local := ⟨"$equalityLeft26", (.int .w8 .unsigned .machine), "$equalityLeft26"⟩
def k028 : KeyBinding := ⟨⟨l028, 28, 28⟩, 1614356686065124257657072353508533653, 1614356686065124257657072353508533653, by rfl, by rfl⟩
def l029 : Local := ⟨"$equalityRight27", (.int .w8 .unsigned .machine), "$equalityRight27"⟩
def k029 : KeyBinding := ⟨⟨l029, 29, 29⟩, 414889668318736934217869328161320948490, 414889668318736934217869328161320948490, by rfl, by rfl⟩
def l030 : Local := ⟨"$matchScrutinee28", (.int .w8 .unsigned .machine), "$matchScrutinee28"⟩
def k030 : KeyBinding := ⟨⟨l030, 30, 30⟩, 106637831228168297409874076839182995272799, 106637831228168297409874076839182995272799, by rfl, by rfl⟩
def l031 : Local := ⟨"$matchResult29", (.int .w32 .unsigned .machine), "$matchResult29"⟩
def k031 : KeyBinding := ⟨⟨l031, 31, 31⟩, 6282202538120843083700847586761002, 6282202538120843083700847586761002, by rfl, by rfl⟩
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
theorem indexed_eq : fn_951.locals.zipIdx = (lc00 ++ (lc01 ++ (lc02 ++ (lc03 ++ [])))) := by rfl
theorem bindings_eq : fn_951.locals.zipIdx.foldl bindingStep [] = ks03.map KeyBinding.value := by
  rw [indexed_eq]
  rw [bindCut00, bindCut01, bindCut02, bindCut03]
  rfl
end CheckCost.Contract.Frames.F15
