/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedDataTemporary.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.FreeRecipes
import S4Homes.Recipe.Data.Temporary

/-!
[inferred] Strengthen existing scalar data execution with public scope while
retaining its checked source inversion, values and complete home relation.
-- @ref LLP 0002.003#34-producers — compose scoped data recipes at actual instruction slices.
-/
namespace SClean.Split.Values.Source.ScopedData
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Alloc
open S4Homes S4Homes.R3 S4Homes.Recipe S4Homes.Recipe.Data
open Validator.Lower.FragmentV1.Recipe Simulation.Frames
open Simulation.Statements (bind_ok load_allowed store_allowed)
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem save_address (scopeFrame codeBase : Addr) {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : S4Homes.Recipe.Static S4Homes.atomicWide p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (ctx : S4Homes.Context) (context : S4Homes.Recipe.ContextAt S4Homes.atomicWide p image ir ctx) (data : DataRel p image a ir s)
    (start : Nat) (slice : S4Homes.Recipe.Data.CodeSlice image (compactMemoryAt false .x 0 6 (S4Homes.Recipe.Data.tempOffset ctx)) start)
    (pc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start) :
    ∃ t, PublicSegments.Segment image scopeFrame codeBase s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase+BitVec.ofNat 64 (start+4*(compactMemoryAt false .x 0 6 (S4Homes.Recipe.Data.tempOffset ctx)).length) ∧
      SlotInitialized t (a.frames+BitVec.ofNat 64 (S4Homes.Recipe.Data.tempOffset ctx)) ∧
      t.machine.mem.readLE (a.frames+BitVec.ofNat 64 (S4Homes.Recipe.Data.tempOffset ctx)) 8 = s.machine.x 0 := by
  obtain ⟨oldPC, related⟩ := data
  let code := compactMemoryAt false .x 0 6 (S4Homes.Recipe.Data.tempOffset ctx)
  have linear : Validator.Lower.FragmentV1.Recipe.linear code = true := compactMemoryAt_linear _ _ _ _ _
  have base : s.machine.x 6 = a.frames := related.frameBase
  have safe : Word.Safe code s := by
    refine compactSlot_safe p a s 0 _ false base ?_ related.artifactEntry.frameNoWrap (S4Homes.Recipe.Data.temp_zero_bound static context).2 (by simp)
    rw [show s.entry.regions = entryRegions p a from related.snapshot.2]
    exact privateFrameRegion_mem p a
  have bounds := FreeRecipes.allocated_temporary p image.allocation static.allocation smallFrame ctx.frame context.2.2.2.2.2.1 0 (S4Homes.Recipe.Data.temp_zero_bound static context).1
  have scope := EntryScope.free_path scopeFrame codeBase code s (FreeRecipes.frame false 0 _ bounds.1 bounds.2)
  refine ⟨Word.execute code s, ⟨_, rfl, S4Homes.Recipe.Data.CodeSlice.located (s := s) slice linear related.snapshot.1 pc,safe,scope⟩,
    S4Homes.Recipe.Data.spill_dataRel p candidate image static a ir s ctx context ⟨oldPC, related⟩ 0 (S4Homes.Recipe.Data.temp_zero_bound static context).1,
    ?_, ?_, ?_⟩
  · rw [Word.execute_machine, linear_pc _ _ linear, pc, BitVec.ofNat_add, BitVec.add_assoc]
  · simpa only [base] using compactMemoryAt_initializes s 0 6 (S4Homes.Recipe.Data.tempOffset ctx) (by decide)
  · rw [Word.execute_machine, compactMemoryAt_store _ _ _ _ _ (by decide) (by decide) (by decide), base]
    exact readLE_writeLE _ _ 8 _ (by decide)

theorem reload_address (scopeFrame codeBase : Addr) {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : S4Homes.Recipe.Static S4Homes.atomicWide p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (ctx : S4Homes.Context) (context : S4Homes.Recipe.ContextAt S4Homes.atomicWide p image ir ctx) (data : DataRel p image a ir s)
    (initialized : SlotInitialized s (a.frames+BitVec.ofNat 64 (S4Homes.Recipe.Data.tempOffset ctx)))
    (start : Nat) (slice : S4Homes.Recipe.Data.CodeSlice image (compactMemoryAt true .x 1 6 (S4Homes.Recipe.Data.tempOffset ctx)) start)
    (pc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start) :
    ∃ t, PublicSegments.Segment image scopeFrame codeBase s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase+BitVec.ofNat 64 (start+4*(compactMemoryAt true .x 1 6 (S4Homes.Recipe.Data.tempOffset ctx)).length) ∧
      t.machine.x 1 = s.machine.mem.readLE (a.frames+BitVec.ofNat 64 (S4Homes.Recipe.Data.tempOffset ctx)) 8 ∧
      t.machine.x 0 = s.machine.x 0 := by
  obtain ⟨oldPC, related⟩ := data
  let code := compactMemoryAt true .x 1 6 (S4Homes.Recipe.Data.tempOffset ctx)
  have scratch : S4Homes.Recipe.Data.Scratch code := S4Homes.Recipe.Data.Scratch.load .x 1 6 _ (by decide) (Or.inr (Or.inl rfl))
  have base : s.machine.x 6 = a.frames := related.frameBase
  have safe : Word.Safe code s := by
    refine compactSlot_safe p a s 1 _ true base ?_ related.artifactEntry.frameNoWrap (S4Homes.Recipe.Data.temp_zero_bound static context).2 (fun _ => initialized)
    rw [show s.entry.regions = entryRegions p a from related.snapshot.2]
    exact privateFrameRegion_mem p a
  obtain ⟨segment, data⟩ := scratch.execute static ⟨oldPC, related⟩ (S4Homes.Recipe.Data.CodeSlice.located (s := s) slice scratch.linear related.snapshot.1 pc) safe
  have bounds := FreeRecipes.allocated_temporary p image.allocation static.allocation smallFrame ctx.frame context.2.2.2.2.2.1 0 (S4Homes.Recipe.Data.temp_zero_bound static context).1
  have scope := EntryScope.free_path scopeFrame codeBase code s (FreeRecipes.frame true 1 _ bounds.1 bounds.2)
  refine ⟨_,⟨code,rfl,S4Homes.Recipe.Data.CodeSlice.located (s := s) slice scratch.linear related.snapshot.1 pc,safe,scope⟩,data,?_,?_,?_⟩
  · rw [Word.execute_machine, linear_pc _ _ scratch.linear, pc, BitVec.ofNat_add, BitVec.add_assoc]
  · rw [Word.execute_machine, compactMemoryAt_load _ .x 1 6 _ (by decide) (by decide), base]
    rfl
  · rw [Word.execute_machine]
    exact compactMemoryAt_load_other _ .x 1 6 0 _ (by decide) (by decide) (by decide)

#print axioms save_address
#print axioms reload_address
end SClean.Split.Values.Source.ScopedData
