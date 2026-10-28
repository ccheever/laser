/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedCallStore.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.LinearUpgrade
import SClean.Split.Values.Source.FreeRecipes
import S4Homes.Recipe.CallRows.CallEntry.PrivateStore

/-!
[inferred] Strengthen actual call-entry storage paths with public scope while
retaining the configured source, allocation and complete home-relation proofs.
-- @ref LLP 0002.003#118-s4-the-route — retain scope through private call setup and callee ingress.
-/
namespace SClean.Split.Values.Source.ScopedCall
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Alloc FragmentV1Machine
open S4Homes S4Homes.R3 S4Homes.Recipe S4Homes.Recipe.CallRows S4Homes.Recipe.CallRows.CallEntry
open Validator.Lower.FragmentV1.Recipe Simulation.Frames
open Simulation.Frames.CallEntry
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem encoded_argument_store (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.CallRows.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (callee : FunctionFrame) (member : callee ∈ image.allocation.frames)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (offset : Nat) (slot : offset ∈ callee.slots)
    (rt : Fin 31) (scratch : rt ≠ 17)
    (located : Word.Located image (compactMemoryAt false .x rt 6 (callee.offset + offset)) s) :
    ∃ t, t = Word.execute (compactMemoryAt false .x rt 6 (callee.offset + offset)) s ∧
      PublicSegments.Segment image scopeFrame codeBase s t ∧ DataRel p image a ir t ∧
      t.machine.mem.readLE (a.frames + BitVec.ofNat 64 (callee.offset + offset)) 8 = s.machine.x rt ∧
      SlotInitialized t (a.frames + BitVec.ofNat 64 (callee.offset + offset))  := by
  obtain ⟨target,same,segment,next,bits,initialized⟩ := S4Homes.Recipe.CallRows.CallEntry.encoded_argument_store
    p candidate image static a ir s data callee member fresh offset slot rt scratch located
  subst target
  have bounds := FreeRecipes.allocated_slot p image.allocation static.allocation smallFrame callee member offset slot
  have length := FreeRecipes.frame_length false rt (callee.offset+offset) bounds.1 bounds.2
  exact ⟨_,rfl,LinearUpgrade.segment _ segment smallImage (by rw [length]; omega)
    (compactMemoryAt_linear _ _ _ _ _) located scopeFrame codeBase
    (EntryScope.free_path scopeFrame codeBase _ s (FreeRecipes.frame false rt _ bounds.1 bounds.2)),next,bits,initialized⟩

#print axioms encoded_argument_store
end SClean.Split.Values.Source.ScopedCall
