import SClean.Split.Safety.CleanupNoncallRow
import SClean.Split.Safety.CleanupControlShape

/-!
[inferred] Calls create separately interpreted return-address names, while
preserving heap permissions and the fixed meanings of both pool bases.
-- @ref LLP 0002.003#34-producers — carry the access-support valuation across relocated actual calls.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Position.target Position.point Position.kept Demand.proposal

theorem cleanup_call_row (run : Run) (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size)
    (before after : Tables.State) (source target : FragmentV1Machine.State) (heap : CleanupHeap run source target)
    (control : CleanupControl run context.block.context (context.block.start+offset) source target) (environment : Environment)
    (related : JointRows.Related (sourceDemand context offset).live (targetDemand context offset).live
      (Tables.interpret before) environment run.a.frames source.machine target.machine)
    (bases : PoolValues.Bases environment (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940) (run.a.imageBase+BitVec.ofNat 64 24108))
    (stable : StepStability.Pair (context.block.start+offset) (Tables.interpret before)) (sourceOffset : Addr)
    (actual : Position.source (context.block.start+offset) = .branch true sourceOffset)
    (afterEq : after = Tables.reify (Tables.keys context.block)
      ⟨Symbolic.update (Tables.interpret before).source 30 (Symbolic.atom 8 (context.block.start+offset) 0),
       Symbolic.update (Tables.interpret before).target 30 (Symbolic.atom 9 (context.block.start+offset) 0)⟩) :
    CleanupRowResult run context offset after source target := by
  let index := context.block.start+offset
  let node := context.node offset bound
  have targetEq := (cleanup_mapped_control index node.codeBound _ actual trivial).2
  change targetOption index = some (.branch true (Position.displacement index sourceOffset)) at targetEq
  have sourceEffects := node.valid.checked
  change DemandSound.CheckedEffects (sourceDemand context offset) (Position.source index) at sourceEffects
  rw [actual] at sourceEffects
  have targetCheck := (cleanup_demands context offset bound).2
  rw [(cleanup_row context offset bound).2,targetEq] at targetCheck
  obtain ⟨effect,targetEffects⟩ := TargetEffects.checked (sourceDemand context offset) (nextTargetDemand context offset) (targetDemand context offset) _ targetCheck
  obtain ⟨nextEnvironment,meaning,preserve⟩ := CallRows.interpret (sourceDemand context offset)
    (TargetEffects.row (sourceDemand context offset) (targetDemand context offset) effect) (Tables.interpret before) environment index stable run.a.frames
    source.machine target.machine related sourceOffset (Position.displacement index sourceOffset) sourceEffects targetEffects
  have raw : ∃ environment, JointRows.Related (sourceDemand context offset).out (targetDemand context offset).out
      ⟨Symbolic.update (Tables.interpret before).source 30 (Symbolic.atom 8 index 0),Symbolic.update (Tables.interpret before).target 30 (Symbolic.atom 9 index 0)⟩
      environment run.a.frames (cleanupSourceStep index source).machine (cleanupTargetStep index target).machine ∧
      PoolValues.Bases environment (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940) (run.a.imageBase+BitVec.ofNat 64 24108) := by
    refine ⟨nextEnvironment,?_,preserve _ _ bases⟩
    change JointRows.Related _ _ _ _ _ (Word.exec (Position.source index) source).machine (execOptional (targetOption index) target).machine
    rw [actual,targetEq]
    exact meaning
  have memory := cleanup_no_stores_memory run index source target heap node.codeBound (by rw [actual]; rfl)
  have safe : OptionalSafe (targetOption index) target := by
    rw [targetEq]
    intro candidate member event access
    have same := List.mem_singleton.mp member
    subst candidate
    contradiction
  have sourceSafe : ∀ event ∈ Lower.accesses (Position.source index) source.machine, AccessAllowed source event := by
    rw [actual]
    intro event member
    contradiction
  apply cleanup_row_assemble run context offset bound after _ source target heap afterEq safe raw memory.1 memory.2 sourceSafe
  · intro nextIndex nextBound nextPC
    change (Word.exec (Position.source index) source).machine.pc = _ at nextPC
    rw [actual] at nextPC
    change ∃ nextContext, (nextContext,nextIndex) ∈ node.row.successors ∧
      CleanupControl run nextContext nextIndex (Word.exec (Position.source index) source) (execOptional (targetOption index) target)
    rw [actual,targetEq]
    exact cleanup_call_next run node source target control sourceOffset actual nextIndex nextBound nextPC
  · intro inside
    have checked := cleanup_internal_fact context offset bound inside
    rw [actual] at checked
    contradiction

end SClean.Split.Safety
