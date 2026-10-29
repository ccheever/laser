import SClean.Split.Safety.CleanupMemoryNext

/-!
[inferred] An erased indirect load performs no target access. Its actual
source effect still extends the shared valuation, and the checked target
demand is carried without execution.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — compose deletion as genuine zero-step target safety.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Position.target Position.point Position.kept Demand.proposal Links.proposal

theorem cleanup_deleted_load_row (run : Run) (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size)
    (before after : Tables.State) (source target : FragmentV1Machine.State) (heap : CleanupHeap run source target)
    (control : CleanupControl run context.block.context (context.block.start+offset) source target)
    (environment : Environment)
    (related : JointRows.Related (sourceDemand context offset).live (targetDemand context offset).live
      (Tables.interpret before) environment run.a.frames source.machine target.machine)
    (stable : StepStability.Pair (context.block.start+offset) (Tables.interpret before))
    (bases : PoolValues.Bases environment (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940) (run.a.imageBase+BitVec.ofNat 64 24108))
    (size : Arm64.Size) (destination base : Fin 31) (addressOffset : Addr) (scalar : size ≠ .q)
    (actual : Position.source (context.block.start+offset) = .memory true size (Recipe.reg destination) (Recipe.reg base) (.offset addressOffset))
    (nonframe : base.val ≠ 6) (ordinary : destination.val ≠ 30)
    (deleted : targetOption (context.block.start+offset) = none)
    (afterEq : after = Tables.reify (Tables.keys context.block)
      ⟨Symbolic.update (Tables.interpret before).source destination.val (Symbolic.atom 2 (context.block.start+offset) 0),(Tables.interpret before).target⟩)
    (sourceSafe : ∀ event ∈ Lower.accesses (Position.source (context.block.start+offset)) source.machine, AccessAllowed source event) :
    CleanupRowResult run context offset after source target := by
  let index := context.block.start+offset
  let node := context.node offset bound
  have sourceEffects := node.valid.checked
  change DemandSound.CheckedEffects (sourceDemand context offset) (Position.source (context.block.start+offset)) at sourceEffects
  rw [actual] at sourceEffects
  have targetCheck := (cleanup_demands context offset bound).2
  rw [(cleanup_row context offset bound).2,deleted] at targetCheck
  obtain ⟨nextEnvironment,meaning,preserved⟩ := cleanup_load_deleted (sourceDemand context offset) (targetDemand context offset) (nextTargetDemand context offset)
    (Tables.interpret before) environment index stable run.a.frames source.machine target.machine related
    size destination base addressOffset scalar nonframe ordinary sourceEffects targetCheck
  have raw : ∃ nextEnvironment, JointRows.Related (sourceDemand context offset).out (targetDemand context offset).out
      ⟨Symbolic.update (Tables.interpret before).source destination.val (Symbolic.atom 2 index 0),(Tables.interpret before).target⟩
      nextEnvironment run.a.frames (cleanupSourceStep index source).machine (cleanupTargetStep index target).machine ∧
      PoolValues.Bases nextEnvironment (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940) (run.a.imageBase+BitVec.ofNat 64 24108) := by
    refine ⟨nextEnvironment,?_,preserved _ _ bases⟩
    change JointRows.Related _ _ _ _ _ (Word.exec (Position.source index) source).machine (execOptional (targetOption index) target).machine
    rw [actual,deleted]
    exact meaning
  have noWrites : SafetyShape.writes (Position.source index) = false := by rw [actual]; rfl
  have memory := cleanup_no_stores_memory run index source target heap node.codeBound noWrites
  have safe : OptionalSafe (targetOption index) target := by rw [deleted]; intro candidate member; contradiction
  apply cleanup_row_assemble run context offset bound after _ source target heap afterEq safe raw memory.1 memory.2 sourceSafe
  · intro nextIndex nextBound nextPC
    have domain := ClassifiedOrigins.names node.facts node.row node.links
    have left := SPromote.OriginMemory.load (ControlExecution.origin (BitVec.ofNat 64 run.base) (run.target.machine.x 30))
      run.a.frames node.facts source.machine size destination base addressOffset scalar ordinary domain control.sourceOrigins
    have right : LinksSound.Holds (ControlExecution.targetOrigin run.a.imageBase (run.target.machine.x 30)) run.a.frames node.facts
        (execOptional (targetOption node.index) target).machine := by
      change LinksSound.Holds _ _ _ (execOptional (targetOption index) target).machine
      rw [deleted]
      exact control.targetOrigins
    have linear : ∀ candidate ∈ (targetOption node.index).toList, Recipe.sequential candidate = true := by
      change ∀ candidate ∈ (targetOption index).toList, Recipe.sequential candidate = true
      rw [deleted]
      intro candidate member
      contradiction
    have sourcePC : (Word.exec (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset addressOffset)) source).machine.pc =
        BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*nextIndex) := by
      change (Word.exec (Position.source index) source).machine.pc = _ at nextPC
      rw [actual] at nextPC
      exact nextPC
    have ready := cleanup_memory_next run node source target control true size destination base addressOffset actual ordinary linear left right nextIndex nextBound sourcePC
    refine ⟨node.context,ready.1,?_⟩
    change CleanupControl run node.context nextIndex (Word.exec (Position.source index) source) (execOptional (targetOption index) target)
    rw [actual]
    exact ready.2
  · intro _inside
    change (Arm64.exec (Position.source index) source.machine).pc = _
    rw [actual]
    rfl

end SClean.Split.Safety
