import CheckCost.Contract.Keyed
set_option maxRecDepth 65536
set_option maxHeartbeats 0
open Validator.Showcase.FragmentV1 LaserFragment

-- @ref LLP 0010.002#2-choices — verified numeric root search; no hash injectivity assumption.
namespace CheckCost.Contract.Frames.F01
open CheckCost.Contract
def l000 : Local := ⟨"c@536", (.int .w8 .unsigned .machine), "c@536"⟩
def k000 : KeyBinding := ⟨⟨l000, 0, 0⟩, 1558508861767, 1558508861767, by rfl, by rfl⟩
def l001 : Local := ⟨"$equalityLeft0", (.int .w8 .unsigned .machine), "$equalityLeft0"⟩
def k001 : KeyBinding := ⟨⟨l001, 1, 1⟩, 6281543525545230574541137562290012, 6281543525545230574541137562290012, by rfl, by rfl⟩
def l002 : Local := ⟨"$equalityRight1", (.int .w8 .unsigned .machine), "$equalityRight1"⟩
def k002 : KeyBinding := ⟨⟨l002, 2, 2⟩, 1614356686065124257657079097903972561, 1614356686065124257657079097903972561, by rfl, by rfl⟩
def l003 : Local := ⟨"$shortCircuitLeft2", .bool, "$shortCircuitLeft2"⟩
def k003 : KeyBinding := ⟨⟨l003, 3, 3⟩, 27408105571057557808795118153357508120955639, 27408105571057557808795118153357508120955639, by rfl, by rfl⟩
def l004 : Local := ⟨"$shortCircuitResult3", .bool, "$shortCircuitResult3"⟩
def k004 : KeyBinding := ⟨⟨l004, 4, 4⟩, 1810277964862780635713108758911111782758577044974, 1810277964862780635713108758911111782758577044974, by rfl, by rfl⟩
def l005 : Local := ⟨"$equalityLeft4", (.int .w8 .unsigned .machine), "$equalityLeft4"⟩
def k005 : KeyBinding := ⟨⟨l005, 5, 5⟩, 6281543525545230574541137562290016, 6281543525545230574541137562290016, by rfl, by rfl⟩
def l006 : Local := ⟨"$equalityRight5", (.int .w8 .unsigned .machine), "$equalityRight5"⟩
def k006 : KeyBinding := ⟨⟨l006, 6, 6⟩, 1614356686065124257657079097903972565, 1614356686065124257657079097903972565, by rfl, by rfl⟩
def lc00 : List (Local × Nat) := [(l000, 0), (l001, 1), (l002, 2), (l003, 3), (l004, 4), (l005, 5), (l006, 6)]
def hc00 : List KeyBinding := [k000, k001, k002, k003, k004, k005, k006]
def ks00 : List KeyBinding := [k000, k001, k002, k003, k004, k005, k006]
theorem fast00 : hc00.foldlM keyedStep [] = .ok ks00 := by rfl
theorem bindCut00 (tail : List (Local × Nat)) :
    (lc00 ++ tail).foldl bindingStep [] = tail.foldl bindingStep (ks00.map KeyBinding.value) := by
  simpa only [List.map_nil] using keyedCut lc00 tail hc00 [] ks00 (by rfl) fast00
theorem indexed_eq : fn_942.locals.zipIdx = (lc00 ++ []) := by rfl
theorem bindings_eq : fn_942.locals.zipIdx.foldl bindingStep [] = ks00.map KeyBinding.value := by
  rw [indexed_eq]
  rw [bindCut00]
  rfl
end CheckCost.Contract.Frames.F01
