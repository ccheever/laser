import CheckCost.Contract.Keyed
set_option maxRecDepth 65536
set_option maxHeartbeats 0
open Validator.Showcase.FragmentV1 LaserFragment

-- @ref LLP 0010.002#2-choices — verified numeric root search; no hash injectivity assumption.
namespace CheckCost.Contract.Frames.F03
open CheckCost.Contract
def l000 : Local := ⟨"c@264", (.int .w8 .unsigned .machine), "c@264"⟩
def k000 : KeyBinding := ⟨⟨l000, 0, 0⟩, 1558508664389, 1558508664389, by rfl, by rfl⟩
def l001 : Local := ⟨"$lhs0", (.int .w8 .unsigned .machine), "$lhs0"⟩
def k001 : KeyBinding := ⟨⟨l001, 1, 1⟩, 1284423493537, 1284423493537, by rfl, by rfl⟩
def l002 : Local := ⟨"$rhs1", (.int .w8 .unsigned .machine), "$rhs1"⟩
def k002 : KeyBinding := ⟨⟨l002, 2, 2⟩, 1284525341096, 1284525341096, by rfl, by rfl⟩
def l003 : Local := ⟨"$shortCircuitLeft2", .bool, "$shortCircuitLeft2"⟩
def k003 : KeyBinding := ⟨⟨l003, 3, 3⟩, 27408105571057557808795118153357508120955639, 27408105571057557808795118153357508120955639, by rfl, by rfl⟩
def l004 : Local := ⟨"$shortCircuitResult3", .bool, "$shortCircuitResult3"⟩
def k004 : KeyBinding := ⟨⟨l004, 4, 4⟩, 1810277964862780635713108758911111782758577044974, 1810277964862780635713108758911111782758577044974, by rfl, by rfl⟩
def l005 : Local := ⟨"$lhs4", (.int .w8 .unsigned .machine), "$lhs4"⟩
def k005 : KeyBinding := ⟨⟨l005, 5, 5⟩, 1284423493541, 1284423493541, by rfl, by rfl⟩
def l006 : Local := ⟨"$rhs5", (.int .w8 .unsigned .machine), "$rhs5"⟩
def k006 : KeyBinding := ⟨⟨l006, 6, 6⟩, 1284525341100, 1284525341100, by rfl, by rfl⟩
def l007 : Local := ⟨"$shortCircuitLeft6", .bool, "$shortCircuitLeft6"⟩
def k007 : KeyBinding := ⟨⟨l007, 7, 7⟩, 27408105571057557808795118153357508120955643, 27408105571057557808795118153357508120955643, by rfl, by rfl⟩
def l008 : Local := ⟨"$shortCircuitResult7", .bool, "$shortCircuitResult7"⟩
def k008 : KeyBinding := ⟨⟨l008, 8, 8⟩, 1810277964862780635713108758911111782758577044978, 1810277964862780635713108758911111782758577044978, by rfl, by rfl⟩
def l009 : Local := ⟨"$lhs8", (.int .w8 .unsigned .machine), "$lhs8"⟩
def k009 : KeyBinding := ⟨⟨l009, 9, 9⟩, 1284423493545, 1284423493545, by rfl, by rfl⟩
def l010 : Local := ⟨"$rhs9", (.int .w8 .unsigned .machine), "$rhs9"⟩
def k010 : KeyBinding := ⟨⟨l010, 10, 10⟩, 1284525341104, 1284525341104, by rfl, by rfl⟩
def l011 : Local := ⟨"$shortCircuitLeft10", .bool, "$shortCircuitLeft10"⟩
def k011 : KeyBinding := ⟨⟨l011, 11, 11⟩, 7043883131761792356860345365412879587085599015, 7043883131761792356860345365412879587085599015, by rfl, by rfl⟩
def l012 : Local := ⟨"$shortCircuitResult11", .bool, "$shortCircuitResult11"⟩
def k012 : KeyBinding := ⟨⟨l012, 12, 12⟩, 465241436969734623378268951040155728168954300557854, 465241436969734623378268951040155728168954300557854, by rfl, by rfl⟩
def l013 : Local := ⟨"$lhs12", (.int .w8 .unsigned .machine), "$lhs12"⟩
def k013 : KeyBinding := ⟨⟨l013, 13, 13⟩, 330096837839317, 330096837839317, by rfl, by rfl⟩
def l014 : Local := ⟨"$rhs13", (.int .w8 .unsigned .machine), "$rhs13"⟩
def k014 : KeyBinding := ⟨⟨l014, 14, 14⟩, 330123012661724, 330123012661724, by rfl, by rfl⟩
def lc00 : List (Local × Nat) := [(l000, 0), (l001, 1), (l002, 2), (l003, 3), (l004, 4), (l005, 5), (l006, 6), (l007, 7)]
def hc00 : List KeyBinding := [k000, k001, k002, k003, k004, k005, k006, k007]
def ks00 : List KeyBinding := [k000, k001, k002, k003, k004, k005, k006, k007]
theorem fast00 : hc00.foldlM keyedStep [] = .ok ks00 := by rfl
theorem bindCut00 (tail : List (Local × Nat)) :
    (lc00 ++ tail).foldl bindingStep [] = tail.foldl bindingStep (ks00.map KeyBinding.value) := by
  simpa only [List.map_nil] using keyedCut lc00 tail hc00 [] ks00 (by rfl) fast00
def lc01 : List (Local × Nat) := [(l008, 8), (l009, 9), (l010, 10), (l011, 11), (l012, 12), (l013, 13), (l014, 14)]
def hc01 : List KeyBinding := [k008, k009, k010, k011, k012, k013, k014]
def ks01 : List KeyBinding := [k000, k001, k002, k003, k004, k005, k006, k007, k008, k009, k010, k011, k012, k013, k014]
theorem fast01 : hc01.foldlM keyedStep ks00 = .ok ks01 := by rfl
theorem bindCut01 (tail : List (Local × Nat)) :
    (lc01 ++ tail).foldl bindingStep (ks00.map KeyBinding.value) = tail.foldl bindingStep (ks01.map KeyBinding.value) := by
  simpa only [List.map_nil] using keyedCut lc01 tail hc01 ks00 ks01 (by rfl) fast01
theorem indexed_eq : fn_939.locals.zipIdx = (lc00 ++ (lc01 ++ [])) := by rfl
theorem bindings_eq : fn_939.locals.zipIdx.foldl bindingStep [] = ks01.map KeyBinding.value := by
  rw [indexed_eq]
  rw [bindCut00, bindCut01]
  rfl
end CheckCost.Contract.Frames.F03
