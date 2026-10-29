import SClean.Split.Safety.CleanupMemoryNext
import SClean.Split.Safety.CleanupAdrOrigins

/-!
[inferred] The pool ADR interprets the two actual PC-derived addresses as
the canonical pool bases, then preserves all local access-support invariants.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — justify relocated pool pointer creation on actual machine PCs.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Position.target Position.point Position.kept Demand.proposal Links.proposal

theorem cleanup_adr_row (run : Run) (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size)
    (before after : Tables.State) (source target : FragmentV1Machine.State) (heap : CleanupHeap run source target)
    (control : CleanupControl run context.block.context (context.block.start+offset) source target) (environment : Environment)
    (related : JointRows.Related (sourceDemand context offset).live (targetDemand context offset).live
      (Tables.interpret before) environment run.a.frames source.machine target.machine)
    (bases : PoolValues.Bases environment (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940) (run.a.imageBase+BitVec.ofNat 64 24108))
    (sourceOffset targetOffset : Addr)
    (actual : Position.source (context.block.start+offset) = .adr false 1 sourceOffset)
    (retained : targetOption (context.block.start+offset) = some (.adr false 1 targetOffset))
    (sourceAddress : (BitVec.ofNat 64 (4*(context.block.start+offset))+sourceOffset).toNat = 35940)
    (targetAddress : (BitVec.ofNat 64 (4*Position.point (context.block.start+offset))+targetOffset).toNat = 24108)
    (afterEq : after = Tables.reify (Tables.keys context.block)
      ⟨Symbolic.update (Tables.interpret before).source 1 (Symbolic.atom 3 0 0),Symbolic.update (Tables.interpret before).target 1 (Symbolic.atom 4 0 0)⟩)
    (sourceSafe : ∀ event ∈ Lower.accesses (Position.source (context.block.start+offset)) source.machine, AccessAllowed source event) :
    CleanupRowResult run context offset after source target := by
  let index := context.block.start+offset
  let node := context.node offset bound
  have sourceEffects := node.valid.checked
  change DemandSound.CheckedEffects (sourceDemand context offset) (Position.source (context.block.start+offset)) at sourceEffects
  rw [actual] at sourceEffects
  have targetCheck := (cleanup_demands context offset bound).2
  rw [(cleanup_row context offset bound).2,retained] at targetCheck
  obtain ⟨effect,targetEffects⟩ := TargetEffects.checked (sourceDemand context offset) (nextTargetDemand context offset) (targetDemand context offset) _ targetCheck
  have leftAddress := RegisterControl.pool_pointer source.machine (BitVec.ofNat 64 run.base) index 35940 sourceOffset control.sourcePC sourceAddress
  have rightAddress := RegisterControl.pool_pointer target.machine run.a.imageBase (Position.point index) 24108 targetOffset control.targetPC targetAddress
  have meaning := cleanup_adr_values (sourceDemand context offset) (TargetEffects.row (sourceDemand context offset) (targetDemand context offset) effect)
    (Tables.interpret before) environment run.a.frames _ _ source.machine target.machine related bases 1 sourceOffset targetOffset
    (adr_carry _ sourceOffset sourceEffects) (adr_carry _ targetOffset targetEffects) leftAddress rightAddress
  have raw : ∃ environment, JointRows.Related (sourceDemand context offset).out (targetDemand context offset).out
      ⟨Symbolic.update (Tables.interpret before).source 1 (Symbolic.atom 3 0 0),Symbolic.update (Tables.interpret before).target 1 (Symbolic.atom 4 0 0)⟩
      environment run.a.frames (cleanupSourceStep index source).machine (cleanupTargetStep index target).machine ∧
      PoolValues.Bases environment (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940) (run.a.imageBase+BitVec.ofNat 64 24108) := by
    refine ⟨environment,?_,bases⟩
    change JointRows.Related _ _ _ _ _ (Word.exec (Position.source index) source).machine (execOptional (targetOption index) target).machine
    rw [actual,retained]
    exact meaning
  have noWrites : SafetyShape.writes (Position.source index) = false := by rw [actual]; rfl
  have memory := cleanup_no_stores_memory run index source target heap node.codeBound noWrites
  have safe : OptionalSafe (targetOption index) target := by
    rw [retained]
    intro candidate member
    have same := List.mem_singleton.mp member
    subst candidate
    intro event member
    contradiction
  apply cleanup_row_assemble run context offset bound after _ source target heap afterEq safe raw memory.1 memory.2 sourceSafe
  · intro nextIndex nextBound nextPC
    have domain := ClassifiedOrigins.names node.facts node.row node.links
    have left := cleanup_adr_origin_frame (ControlExecution.origin (BitVec.ofNat 64 run.base) (run.target.machine.x 30))
      run.a.frames node.facts source.machine 1 sourceOffset (by decide) domain control.sourceOrigins
    have right : LinksSound.Holds (ControlExecution.targetOrigin run.a.imageBase (run.target.machine.x 30)) run.a.frames node.facts
        (execOptional (targetOption node.index) target).machine := by
      change LinksSound.Holds _ _ _ (execOptional (targetOption index) target).machine
      rw [retained]
      exact cleanup_adr_origin_frame _ run.a.frames node.facts target.machine 1 targetOffset (by decide) domain control.targetOrigins
    have linear : ∀ candidate ∈ (targetOption node.index).toList, Recipe.sequential candidate = true := by
      change ∀ candidate ∈ (targetOption index).toList, Recipe.sequential candidate = true
      rw [retained]
      intro candidate member
      have same := List.mem_singleton.mp member
      subst candidate
      rfl
    have sourcePC : (Word.exec (.adr false 1 sourceOffset) source).machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*nextIndex) := by
      change (Word.exec (Position.source index) source).machine.pc = _ at nextPC
      rw [actual] at nextPC
      exact nextPC
    have sourceLinear : Recipe.sequential (.adr false 1 sourceOffset) = true := rfl
    have positions := cleanup_sequential_pc run node nextIndex source target control _ actual sourceLinear linear nextBound sourcePC
    have member : (node.context,nextIndex) ∈ node.row.successors := by
      rw [cleanup_sequential_successors node _ actual sourceLinear,positions.1]
      exact List.mem_cons_self
    have ready := cleanup_unchanged_origin_edge run node source target control (.adr false 1 sourceOffset) (targetOption index) actual
      (adr_lookup_after node.facts node.row 1 sourceOffset) node.context nextIndex member left right sourcePC positions.2
    refine ⟨node.context,member,?_⟩
    change CleanupControl run node.context nextIndex (Word.exec (Position.source index) source) (execOptional (targetOption index) target)
    rw [actual]
    exact ready
  · intro _inside
    change (Arm64.exec (Position.source index) source.machine).pc = _
    rw [actual]
    rfl

end SClean.Split.Safety
