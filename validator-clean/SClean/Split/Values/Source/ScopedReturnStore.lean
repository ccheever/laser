/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedReturnStore.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.LinearUpgrade
import SClean.Split.Values.Source.FreeRecipes
import S4Homes.Recipe.QRet.ReturnMemory

/-!
[inferred] Reuse the exact result-store endpoint and full source relation,
then strengthen its fixed linear segment with private-home scope.
-- @ref LLP 0002.003#118-s4-the-route — retain scope while preparing nested return values.
-/
namespace SClean.Split.Values.Source.ScopedReturn
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open S4Homes S4Homes.Recipe S4Homes.Recipe.QRet S4Homes.Recipe.QRet.ReturnProof
open Validator.Lower.FragmentV1.Recipe
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem encoded_result_store (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.QRet.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : S4Homes.Recipe.QRet.DataRel p image a ir s) (callee : FunctionFrame) (member : callee ∈ image.allocation.frames)
    (offset : Nat) (result : offset ∈ callee.results)
    (located : Word.Located image (compactMemoryAt false .x 0 6 (callee.offset + offset)) s) :
    ∃ t, t = Word.execute (compactMemoryAt false .x 0 6 (callee.offset + offset)) s ∧
      PublicSegments.Segment image scopeFrame codeBase s t ∧ S4Homes.Recipe.QRet.DataRel p image a ir t ∧
      t.machine.mem.readLE (a.frames + BitVec.ofNat 64 (callee.offset + offset)) 8 = s.machine.x 0 ∧
      SlotInitialized t (a.frames + BitVec.ofNat 64 (callee.offset + offset))  := by
  obtain ⟨target,same,segment,data,bits,initialized⟩ := S4Homes.Recipe.QRet.ReturnProof.encoded_result_store
    p candidate image static a ir s data callee member offset result located
  subst target
  have slot : offset ∈ callee.slots := by simp [FunctionFrame.slots,List.mem_append,result,or_true,true_or]
  have bounds := FreeRecipes.allocated_slot p image.allocation static.allocation smallFrame callee member offset slot
  have length := FreeRecipes.frame_length false 0 (callee.offset+offset) bounds.1 bounds.2
  have scopedSegment := LinearUpgrade.segment _ segment smallImage (by rw [length]; omega)
    (compactMemoryAt_linear _ _ _ _ _) located scopeFrame codeBase
    (EntryScope.free_path scopeFrame codeBase _ s (FreeRecipes.frame false 0 _ bounds.1 bounds.2))
  exact ⟨_,rfl,scopedSegment,data,bits,initialized⟩

#print axioms encoded_result_store
end SClean.Split.Values.Source.ScopedReturn
