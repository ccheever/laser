import CheckCost.Contract.Keyed
set_option maxRecDepth 65536
set_option maxHeartbeats 0
open Validator.Showcase.FragmentV1 LaserFragment

-- @ref LLP 0010.002#2-choices — verified numeric root search; no hash injectivity assumption.
namespace CheckCost.Contract.Frames.F02
open CheckCost.Contract
def l000 : Local := ⟨"i@698", (.int .w64 .unsigned .size), "i@698"⟩
def k000 : KeyBinding := ⟨⟨l000, 0, 0⟩, 1584683751766, 1584683751766, by rfl, by rfl⟩
def l001 : Local := ⟨"$ifResult0", (.int .w8 .unsigned .machine), "$ifResult0"⟩
def k001 : KeyBinding := ⟨⟨l001, 1, 1⟩, 1439980433541470317440173, 1439980433541470317440173, by rfl, by rfl⟩
def l002 : Local := ⟨"$lhs1", (.int .w64 .unsigned .size), "$lhs1"⟩
def k002 : KeyBinding := ⟨⟨l002, 2, 2⟩, 1284423493538, 1284423493538, by rfl, by rfl⟩
def l003 : Local := ⟨"$rhs2", (.int .w64 .unsigned .size), "$rhs2"⟩
def k003 : KeyBinding := ⟨⟨l003, 3, 3⟩, 1284525341097, 1284525341097, by rfl, by rfl⟩
def l004 : Local := ⟨"$index3", (.int .w64 .unsigned .size), "$index3"⟩
def k004 : KeyBinding := ⟨⟨l004, 4, 4⟩, 84831549783681399, 84831549783681399, by rfl, by rfl⟩
def l005 : Local := ⟨"$loadField4", (.int .w8 .unsigned .machine), "$loadField4"⟩
def k005 : KeyBinding := ⟨⟨l005, 5, 5⟩, 370089816826026312166890984, 370089816826026312166890984, by rfl, by rfl⟩
def lc00 : List (Local × Nat) := [(l000, 0), (l001, 1), (l002, 2), (l003, 3), (l004, 4), (l005, 5)]
def hc00 : List KeyBinding := [k000, k001, k002, k003, k004, k005]
def ks00 : List KeyBinding := [k000, k001, k002, k003, k004, k005]
theorem fast00 : hc00.foldlM keyedStep [] = .ok ks00 := by rfl
theorem bindCut00 (tail : List (Local × Nat)) :
    (lc00 ++ tail).foldl bindingStep [] = tail.foldl bindingStep (ks00.map KeyBinding.value) := by
  simpa only [List.map_nil] using keyedCut lc00 tail hc00 [] ks00 (by rfl) fast00
theorem indexed_eq : fn_944.locals.zipIdx = (lc00 ++ []) := by rfl
theorem bindings_eq : fn_944.locals.zipIdx.foldl bindingStep [] = ks00.map KeyBinding.value := by
  rw [indexed_eq]
  rw [bindCut00]
  rfl
end CheckCost.Contract.Frames.F02
