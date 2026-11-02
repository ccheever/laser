import CheckCost.Contract.Keyed
set_option maxRecDepth 65536
set_option maxHeartbeats 0
open Validator.Showcase.FragmentV1 LaserFragment

-- @ref LLP 0010.002#2-choices — verified numeric root search; no hash injectivity assumption.
namespace CheckCost.Contract.Frames.F10
open CheckCost.Contract
def l000 : Local := ⟨"i@265", (.int .w64 .unsigned .size), "i@265"⟩
def k000 : KeyBinding := ⟨⟨l000, 0, 0⟩, 1584683486796, 1584683486796, by rfl, by rfl⟩
def l001 : Local := ⟨"$thresholdNumericDigit0", (.int .w8 .unsigned .machine), "$thresholdNumericDigit0"⟩
def k001 : KeyBinding := ⟨⟨l001, 1, 1⟩, 30729137753576703426778990882579162451165399230040226557, 30729137753576703426778990882579162451165399230040226557, by rfl, by rfl⟩
def lc00 : List (Local × Nat) := [(l000, 0), (l001, 1)]
def hc00 : List KeyBinding := [k000, k001]
def ks00 : List KeyBinding := [k000, k001]
theorem fast00 : hc00.foldlM keyedStep [] = .ok ks00 := by rfl
theorem bindCut00 (tail : List (Local × Nat)) :
    (lc00 ++ tail).foldl bindingStep [] = tail.foldl bindingStep (ks00.map KeyBinding.value) := by
  simpa only [List.map_nil] using keyedCut lc00 tail hc00 [] ks00 (by rfl) fast00
theorem indexed_eq : fn_937.locals.zipIdx = (lc00 ++ []) := by rfl
theorem bindings_eq : fn_937.locals.zipIdx.foldl bindingStep [] = ks00.map KeyBinding.value := by
  rw [indexed_eq]
  rw [bindCut00]
  rfl
end CheckCost.Contract.Frames.F10
