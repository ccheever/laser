import S4Homes.Recipe.Transport
import Validator.Lower.FragmentV1.Simulation.Expressions.Spill
import S4Homes.Recipe.Data.FieldStore
import S4Homes.Recipe.Data.Spill

/-!
[observed] Syntax port of `S4Homes/R3/Data/Temporary.lean` to the atomic recipe builder.

[inferred] Store addresses occupy depth zero. The depth-one EvaluationFrame
protects all eight saved address bytes across value evaluation.
-- @ref LLP 0002.003#34-producers — preserve the store address through the separate value recipeExpression.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 FragmentV1Alloc Validator.Lower.FragmentV1.Recipe Simulation.Frames
open Simulation.Statements (bind_ok)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def tempOffset (ctx : Context) : Nat := ctx.frame.offset+ctx.frame.temporaries[0]!

theorem temp_zero_bound {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : Static atomicWide p candidate image) {ir : Config} {ctx : Context} (context : ContextAt atomicWide p image ir ctx) :
    0 < ctx.frame.temporaries.length ∧ tempOffset ctx+8 ≤ p.entry.frameBytes := by
  have length := (static.allocation.2.2.1 ctx.frame context.2.2.2.2.2.1).2.2.2.2.1
  have zero : 0 < ctx.frame.temporaries.length := by omega
  exact ⟨zero, Simulation.Expressions.temporary_bound p image.allocation static.allocation ctx.frame context.2.2.2.2.2.1 0 zero⟩

theorem save_address {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : Static atomicWide p candidate image) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (ctx : Context) (context : ContextAt atomicWide p image ir ctx) (data : DataRel p image a ir s)
    (start : Nat) (slice : CodeSlice image (compactMemoryAt false .x 0 6 (tempOffset ctx)) start)
    (pc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start) :
    ∃ t, Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase+BitVec.ofNat 64 (start+4*(compactMemoryAt false .x 0 6 (tempOffset ctx)).length) ∧
      SlotInitialized t (a.frames+BitVec.ofNat 64 (tempOffset ctx)) ∧
      t.machine.mem.readLE (a.frames+BitVec.ofNat 64 (tempOffset ctx)) 8 = s.machine.x 0 := by
  obtain ⟨oldPC, related⟩ := data
  let code := compactMemoryAt false .x 0 6 (tempOffset ctx)
  have linear : Validator.Lower.FragmentV1.Recipe.linear code = true := compactMemoryAt_linear _ _ _ _ _
  have base : s.machine.x 6 = a.frames := related.frameBase
  have safe : Word.Safe code s := by
    refine compactSlot_safe p a s 0 _ false base ?_ related.artifactEntry.frameNoWrap (temp_zero_bound static context).2 (by simp)
    rw [show s.entry.regions = entryRegions p a from related.snapshot.2]
    exact privateFrameRegion_mem p a
  refine ⟨Word.execute code s, ⟨_, rfl, CodeSlice.located (s := s) slice linear related.snapshot.1 pc, safe⟩,
    spill_dataRel p candidate image static a ir s ctx context ⟨oldPC, related⟩ 0 (temp_zero_bound static context).1,
    ?_, ?_, ?_⟩
  · rw [Word.execute_machine, linear_pc _ _ linear, pc, BitVec.ofNat_add, BitVec.add_assoc]
  · simpa only [base] using compactMemoryAt_initializes s 0 6 (tempOffset ctx) (by decide)
  · rw [Word.execute_machine, compactMemoryAt_store _ _ _ _ _ (by decide) (by decide) (by decide), base]
    exact readLE_writeLE _ _ 8 _ (by decide)

theorem evaluation_preserves_address {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : Static atomicWide p candidate image) {a : EntryInput} {ir : Config} {s t : FragmentV1Machine.State}
    (ctx : Context) (context : ContextAt atomicWide p image ir ctx) (data : DataRel p image a ir s)
    (frame : EvaluationFrame a ctx 1 s t) : SlotSame s t (a.frames+BitVec.ofNat 64 (tempOffset ctx)) := by
  obtain ⟨pc, related⟩ := data
  have bytes (i : Nat) (hi : i < 8) := frame (a.frames+BitVec.ofNat 64 (tempOffset ctx)+BitVec.ofNat 64 i)
    (fun k lower bound j hj => Simulation.Expressions.temporary_separate p image.allocation static.allocation a
      related.artifactEntry.frameNoWrap ctx.frame context.2.2.2.2.2.1 0 k (temp_zero_bound static context).1 bound (by omega) i hi j hj)
  exact ⟨Lower.readLE_congr _ _ _ _ (fun i hi => (bytes i hi).1), fun i hi => (bytes i hi).2⟩

theorem reload_address {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : Static atomicWide p candidate image) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (ctx : Context) (context : ContextAt atomicWide p image ir ctx) (data : DataRel p image a ir s)
    (initialized : SlotInitialized s (a.frames+BitVec.ofNat 64 (tempOffset ctx)))
    (start : Nat) (slice : CodeSlice image (compactMemoryAt true .x 1 6 (tempOffset ctx)) start)
    (pc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start) :
    ∃ t, Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase+BitVec.ofNat 64 (start+4*(compactMemoryAt true .x 1 6 (tempOffset ctx)).length) ∧
      t.machine.x 1 = s.machine.mem.readLE (a.frames+BitVec.ofNat 64 (tempOffset ctx)) 8 ∧
      t.machine.x 0 = s.machine.x 0 := by
  obtain ⟨oldPC, related⟩ := data
  let code := compactMemoryAt true .x 1 6 (tempOffset ctx)
  have scratch : Scratch code := Scratch.load .x 1 6 _ (by decide) (Or.inr (Or.inl rfl))
  have base : s.machine.x 6 = a.frames := related.frameBase
  have safe : Word.Safe code s := by
    refine compactSlot_safe p a s 1 _ true base ?_ related.artifactEntry.frameNoWrap (temp_zero_bound static context).2 (fun _ => initialized)
    rw [show s.entry.regions = entryRegions p a from related.snapshot.2]
    exact privateFrameRegion_mem p a
  obtain ⟨segment, data⟩ := scratch.execute static ⟨oldPC, related⟩ (CodeSlice.located (s := s) slice scratch.linear related.snapshot.1 pc) safe
  refine ⟨_, segment, data, ?_, ?_, ?_⟩
  · rw [Word.execute_machine, linear_pc _ _ scratch.linear, pc, BitVec.ofNat_add, BitVec.add_assoc]
  · rw [Word.execute_machine, compactMemoryAt_load _ .x 1 6 _ (by decide) (by decide), base]
    rfl
  · rw [Word.execute_machine]
    exact compactMemoryAt_load_other _ .x 1 6 0 _ (by decide) (by decide) (by decide)

#print axioms evaluation_preserves_address
#print axioms reload_address
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
