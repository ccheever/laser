import SClean.Split.Safety.CleanupMemoryNext

/-!
[inferred] A retained indirect store writes common data, preserves saved
links by its actual classified footprint, and supplies every local row field.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close common-store permission and memory propagation locally.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Position.target Position.point Position.kept Demand.proposal Links.proposal

theorem cleanup_store_row (run : Run) (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size)
    (before after : Tables.State) (source target : FragmentV1Machine.State) (heap : CleanupHeap run source target)
    (control : CleanupControl run context.block.context (context.block.start+offset) source target) (environment : Environment)
    (related : JointRows.Related (sourceDemand context offset).live (targetDemand context offset).live
      (Tables.interpret before) environment run.a.frames source.machine target.machine)
    (stable : StepStability.Pair (context.block.start+offset) (Tables.interpret before))
    (bases : PoolValues.Bases environment (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940) (run.a.imageBase+BitVec.ofNat 64 24108))
    (size : Arm64.Size) (input base : Fin 31) (addressOffset : Addr) (scalar : size ≠ .q)
    (actual : Position.source (context.block.start+offset) = .memory false size (Recipe.reg input) (Recipe.reg base) (.offset addressOffset))
    (nonframe : base.val ≠ 6) (ordinary : input.val ≠ 30)
    (retained : targetOption (context.block.start+offset) = some (Position.source (context.block.start+offset)))
    (addressEqual : Symbolic.same ((Tables.interpret before).source base.val) ((Tables.interpret before).target base.val) = true)
    (valueEqual : Symbolic.same ((Tables.interpret before).source input.val) ((Tables.interpret before).target input.val) = true)
    (shared : (sourceDemand context offset).out.all (fun q => if 100000 ≤ q then
      Symbolic.same ((Tables.interpret before).source q) ((Tables.interpret before).target q) else true) = true)
    (classified : SPromote.AccessClass.Classified run.a.frames (BitVec.ofNat 64 run.base) SPromote.Context.proposal.taken
      ⟨false,source.machine.x base+addressOffset,size.bytes⟩)
    (afterEq : after = Tables.reify (Tables.keys context.block)
      ⟨StoreInterpretation.reset false (context.block.start+offset) (sourceDemand context offset).out (Tables.interpret before).source,
        StoreInterpretation.reset true (context.block.start+offset) (sourceDemand context offset).out (Tables.interpret before).target⟩)
    (sourceSafe : ∀ event ∈ Lower.accesses (Position.source (context.block.start+offset)) source.machine, AccessAllowed source event) :
    CleanupRowResult run context offset after source target := by
  let index := context.block.start+offset
  let node := context.node offset bound
  have sourceEffects := node.valid.checked
  change DemandSound.CheckedEffects (sourceDemand context offset) (Position.source (context.block.start+offset)) at sourceEffects
  rw [actual] at sourceEffects
  have targetCheck := (cleanup_demands context offset bound).2
  rw [(cleanup_row context offset bound).2,retained,actual] at targetCheck
  obtain ⟨address,value,allowed,memory,ghosts,nextEnvironment,meaning,preserved⟩ :=
    cleanup_indirect_store run index source target heap (sourceDemand context offset) (targetDemand context offset) (nextTargetDemand context offset)
      (Tables.interpret before) environment related stable bases size input base addressOffset scalar actual nonframe ordinary sourceEffects targetCheck
      addressEqual valueEqual shared sourceSafe
  have safe : OptionalSafe (targetOption index) target := by
    rw [retained,actual]
    intro candidate member
    have same := List.mem_singleton.mp member
    subst candidate
    exact allowed
  have raw : ∃ nextEnvironment, JointRows.Related (sourceDemand context offset).out (targetDemand context offset).out
      ⟨StoreInterpretation.reset false index (sourceDemand context offset).out (Tables.interpret before).source,
        StoreInterpretation.reset true index (sourceDemand context offset).out (Tables.interpret before).target⟩
      nextEnvironment run.a.frames (cleanupSourceStep index source).machine (cleanupTargetStep index target).machine ∧
      PoolValues.Bases nextEnvironment (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940) (run.a.imageBase+BitVec.ofNat 64 24108) := by
    refine ⟨nextEnvironment,?_,preserved⟩
    change JointRows.Related _ _ _ _ _ (Word.exec (Position.source index) source).machine (execOptional (targetOption index) target).machine
    rw [retained,actual]
    exact meaning
  have framed : MachineMemory.EqualOn (MachineMemory.Visible run.a) (cleanupSourceStep index source) (cleanupTargetStep index target) := by
    change MachineMemory.EqualOn _ (Word.exec (Position.source index) source) (execOptional (targetOption index) target)
    rw [retained,actual]
    exact memory
  have ghostFrame : ∀ address, MachineMemory.Ordinary run.a address →
      (cleanupSourceStep index source).initialized address = (cleanupTargetStep index target).initialized address := by
    change ∀ address, MachineMemory.Ordinary run.a address → (Word.exec (Position.source index) source).initialized address = (execOptional (targetOption index) target).initialized address
    rw [retained,actual]
    exact ghosts
  apply cleanup_row_assemble run context offset bound after _ source target heap afterEq safe raw framed ghostFrame sourceSafe
  · intro nextIndex nextBound nextPC
    have domain := ClassifiedOrigins.names node.facts node.row node.links
    have origins := ClassifiedOrigins.store (ControlExecution.origin (BitVec.ofNat 64 run.base) (run.target.machine.x 30))
      (ControlExecution.targetOrigin run.a.imageBase (run.target.machine.x 30)) run.a.frames (BitVec.ofNat 64 run.base) node.facts
      source.machine target.machine size input base addressOffset scalar run.entry.frameNoWrap domain classified address control.sourceOrigins control.targetOrigins
    have right : LinksSound.Holds (ControlExecution.targetOrigin run.a.imageBase (run.target.machine.x 30)) run.a.frames node.facts
        (execOptional (targetOption node.index) target).machine := by
      change LinksSound.Holds _ _ _ (execOptional (targetOption index) target).machine
      rw [retained,actual]
      exact origins.2
    have linear : ∀ candidate ∈ (targetOption node.index).toList, Recipe.sequential candidate = true := by
      change ∀ candidate ∈ (targetOption index).toList, Recipe.sequential candidate = true
      rw [retained,actual]
      intro candidate member
      have same := List.mem_singleton.mp member
      subst candidate
      rfl
    have sourcePC : (Word.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset addressOffset)) source).machine.pc =
        BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*nextIndex) := by
      change (Word.exec (Position.source index) source).machine.pc = _ at nextPC
      rw [actual] at nextPC
      exact nextPC
    have ready := cleanup_memory_next run node source target control false size input base addressOffset actual ordinary linear origins.1 right nextIndex nextBound sourcePC
    refine ⟨node.context,ready.1,?_⟩
    change CleanupControl run node.context nextIndex (Word.exec (Position.source index) source) (execOptional (targetOption index) target)
    rw [actual]
    exact ready.2
  · intro _inside
    change (Arm64.exec (Position.source index) source.machine).pc = _
    rw [actual]
    rfl

end SClean.Split.Safety
