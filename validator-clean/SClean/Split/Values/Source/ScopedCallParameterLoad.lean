/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedCallParameterLoad.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.FreeRecipes
import S4Homes.Recipe.CallRows.CallEntry.ParameterLoad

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

theorem typed_parameter_load (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.CallRows.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (a : EntryInput) (s : FragmentV1Machine.State)
    (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames)
    (home : Home) (hm : home ∈ callee.homes) (r : Fin 31) (register : home.register = some r)
    (snapshot : s.entry.input = a) (base : s.machine.x 6 = a.frames)
    (region : frameRegion p a ∈ s.entry.regions)
    (noWrap : a.frames.toNat + p.entry.frameBytes ≤ 2^64)
    (initialized : SlotInitialized s (homeAddress a callee home))
    (start finish : Nat)
    (window : S4Homes.Recipe.CallRows.CallEntry.Window whole (memoryAt true .x (homeRegister r) 6 (callee.offset + home.offset)) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t, PublicSegments.Segment image scopeFrame codeBase s t ∧ t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      t.machine.x r = s.machine.mem.readLE (homeAddress a callee home) 8 ∧
      t.machine.mem = s.machine.mem ∧ t.initialized = s.initialized ∧
      (∀ q : Fin 31, q ≠ r → q ≠ 17 → t.machine.x q = s.machine.x q) := by
  let code := compactMemoryAt true .x r 6 (callee.offset + home.offset)
  have sizeNotQ : Arm64.Size.x ≠ .q := by decide
  have slice := S4Homes.Recipe.CallRows.CallEntry.window_resolved p candidate image static whole labels all bytes gathered pools resolved _ start finish window
  obtain ⟨finishAt, aligned, _, instructions⟩ := S4Homes.Recipe.CallRows.CallEntry.ActionSliceAt.code image labels all _ start finish code
    (R3.action_memoryAt true .x r 6 (callee.offset + home.offset)) slice
  have located := Simulation.Expressions.located_slice image a s start code (compactMemoryAt_linear _ _ _ _ _) instructions aligned snapshot pc
  have allowed := slot_access p a s (callee.offset + home.offset) true base region noWrap
    (allocation_slot_bound p image.allocation static.allocation callee member home.offset (home_is_slot callee home hm))
    (fun _ => initialized)
  have safe : Word.Safe code s := compactSlot_safe p a s r _ true base region noWrap
    (allocation_slot_bound p image.allocation static.allocation callee member home.offset (home_is_slot callee home hm))
    (fun _ => initialized)
  have slot : home.offset ∈ callee.slots := by simp [FunctionFrame.slots,List.mem_map.mpr ⟨home,hm,rfl⟩]
  have bounds := FreeRecipes.allocated_slot p image.allocation static.allocation smallFrame callee member home.offset slot
  have scope := EntryScope.free_path scopeFrame codeBase code s (FreeRecipes.frame true r _ bounds.1 bounds.2)
  refine ⟨Word.execute code s,⟨code,rfl,located,safe,scope⟩, ?_, ?_, ?_, ?_, ?_⟩
  · rw [Word.execute_machine, linear_pc _ _ (compactMemoryAt_linear _ _ _ _ _), pc, finishAt,
      BitVec.ofNat_add, BitVec.add_assoc]
  · rw [Word.execute_machine, compactMemoryAt_load _ _ _ _ _ sizeNotQ (by decide), base]
    rfl
  · rw [Word.execute_machine]
    exact compactMemoryAt_load_mem _ _ _ _ _ sizeNotQ
  · exact execute_no_stores code s (Simulation.Expressions.compactLoad_noStores _ _ _ _)
  · intro q different scratch
    rw [Word.execute_machine]
    exact compactMemoryAt_load_other _ _ _ _ _ _ sizeNotQ different scratch

#print axioms typed_parameter_load
end SClean.Split.Values.Source.ScopedCall
