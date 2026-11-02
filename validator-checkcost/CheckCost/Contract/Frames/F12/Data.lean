import CheckCost.Contract.Keyed
set_option maxRecDepth 65536
set_option maxHeartbeats 0
open Validator.Showcase.FragmentV1 LaserFragment

-- @ref LLP 0010.002#2-choices — verified numeric root search; no hash injectivity assumption.
namespace CheckCost.Contract.Frames.F12
open CheckCost.Contract
def l000 : Local := ⟨"at@1288", (.int .w64 .unsigned .size), "at@1288"⟩
def k000 : KeyBinding := ⟨⟨l000, 0, 0⟩, 102420026203231984, 102420026203231984, by rfl, by rfl⟩
def l001 : Local := ⟨"depth@1298", (.int .w32 .unsigned .machine), "depth@1298"⟩
def k001 : KeyBinding := ⟨⟨l001, 1, 1⟩, 1752929381558297410332212, 1752929381558297410332212, by rfl, by rfl⟩
def l002 : Local := ⟨"$index0", (.int .w64 .unsigned .size), "$index0"⟩
def k002 : KeyBinding := ⟨⟨l002, 2, 2⟩, 84831549783681396, 84831549783681396, by rfl, by rfl⟩
def l003 : Local := ⟨"$assignmentRhs1", (.int .w32 .unsigned .machine), "$assignmentRhs1"⟩
def k003 : KeyBinding := ⟨⟨l003, 3, 3⟩, 1614271504015902532159105007779866827, 1614271504015902532159105007779866827, by rfl, by rfl⟩
def l004 : Local := ⟨"$index2", (.int .w64 .unsigned .size), "$index2"⟩
def k004 : KeyBinding := ⟨⟨l004, 4, 4⟩, 84831549783681398, 84831549783681398, by rfl, by rfl⟩
def l005 : Local := ⟨"$assignmentRhs3", (.int .w32 .unsigned .machine), "$assignmentRhs3"⟩
def k005 : KeyBinding := ⟨⟨l005, 5, 5⟩, 1614271504015902532159105007779866829, 1614271504015902532159105007779866829, by rfl, by rfl⟩
def l006 : Local := ⟨"$index4", (.int .w64 .unsigned .size), "$index4"⟩
def k006 : KeyBinding := ⟨⟨l006, 6, 6⟩, 84831549783681400, 84831549783681400, by rfl, by rfl⟩
def l007 : Local := ⟨"$assignmentRhs5", (.int .w32 .unsigned .machine), "$assignmentRhs5"⟩
def k007 : KeyBinding := ⟨⟨l007, 7, 7⟩, 1614271504015902532159105007779866831, 1614271504015902532159105007779866831, by rfl, by rfl⟩
def l008 : Local := ⟨"$index6", (.int .w64 .unsigned .size), "$index6"⟩
def k008 : KeyBinding := ⟨⟨l008, 8, 8⟩, 84831549783681402, 84831549783681402, by rfl, by rfl⟩
def l009 : Local := ⟨"$assignmentRhs7", (.int .w32 .unsigned .machine), "$assignmentRhs7"⟩
def k009 : KeyBinding := ⟨⟨l009, 9, 9⟩, 1614271504015902532159105007779866833, 1614271504015902532159105007779866833, by rfl, by rfl⟩
def lc00 : List (Local × Nat) := [(l000, 0), (l001, 1), (l002, 2), (l003, 3), (l004, 4), (l005, 5), (l006, 6), (l007, 7)]
def hc00 : List KeyBinding := [k000, k001, k002, k003, k004, k005, k006, k007]
def ks00 : List KeyBinding := [k000, k001, k002, k003, k004, k005, k006, k007]
theorem fast00 : hc00.foldlM keyedStep [] = .ok ks00 := by rfl
theorem bindCut00 (tail : List (Local × Nat)) :
    (lc00 ++ tail).foldl bindingStep [] = tail.foldl bindingStep (ks00.map KeyBinding.value) := by
  simpa only [List.map_nil] using keyedCut lc00 tail hc00 [] ks00 (by rfl) fast00
def lc01 : List (Local × Nat) := [(l008, 8), (l009, 9)]
def hc01 : List KeyBinding := [k008, k009]
def ks01 : List KeyBinding := [k000, k001, k002, k003, k004, k005, k006, k007, k008, k009]
theorem fast01 : hc01.foldlM keyedStep ks00 = .ok ks01 := by rfl
theorem bindCut01 (tail : List (Local × Nat)) :
    (lc01 ++ tail).foldl bindingStep (ks00.map KeyBinding.value) = tail.foldl bindingStep (ks01.map KeyBinding.value) := by
  simpa only [List.map_nil] using keyedCut lc01 tail hc01 ks00 ks01 (by rfl) fast01
theorem indexed_eq : fn_946.locals.zipIdx = (lc00 ++ (lc01 ++ [])) := by rfl
theorem bindings_eq : fn_946.locals.zipIdx.foldl bindingStep [] = ks01.map KeyBinding.value := by
  rw [indexed_eq]
  rw [bindCut00, bindCut01]
  rfl
end CheckCost.Contract.Frames.F12
