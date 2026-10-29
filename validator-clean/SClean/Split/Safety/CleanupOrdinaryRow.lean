import SClean.Split.Safety.CleanupOrdinaryParts

/-!
[inferred] An ordinary checked row proves its actual target head safe,
preserves public bytes and all caller ghosts, interprets demanded outputs,
and carries the local control/origin invariant to each located successor.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — compose private and scalar zero/one-step safety.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Position.target Position.point Position.kept Demand.proposal Links.proposal BlockData.blocks

theorem cleanup_ordinary_row (run : Run) (context : CleanupBlock) (offset : Nat) (bound : offset < context.block.source.size)
    (before after : Tables.State) (result : Symbolic.Pair) (source target : FragmentV1Machine.State)
    (heap : CleanupHeap run source target)
    (control : CleanupControl run context.block.context (context.block.start+offset) source target)
    (environment : Environment)
    (related : JointRows.Related (sourceDemand context offset).live (targetDemand context offset).live
      (Tables.interpret before) environment run.a.frames source.machine target.machine)
    (bases : PoolValues.Bases environment (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940) (run.a.imageBase+BitVec.ofNat 64 24108))
    (checked : Symbolic.pairedOrdinary (Position.source (context.block.start+offset)) (targetOption (context.block.start+offset))
      (Tables.interpret before) = some result)
    (afterEq : after = Tables.reify (Tables.keys context.block) result)
    (sourceSafe : ∀ event ∈ Lower.accesses (Position.source (context.block.start+offset)) source.machine, AccessAllowed source event) :
    CleanupRowResult run context offset after source target := by
  let index := context.block.start+offset
  let node := context.node offset bound
  have within : index < 8985 := cleanup_instruction_bounds context offset bound
  obtain ⟨left,right,leftFound,rightFound,_resultEq⟩ := paired_ordinary_parts _ _ _ result checked
  have kind := ordinary_kind _ _ left leftFound
  have headSafe := cleanup_ordinary_safety run index source target heap within _ right rightFound sourceSafe
  have memory := cleanup_ordinary_memory run index source target heap within kind
  have resources := cleanup_row_bases run index source target heap within
  have heapNext := cleanup_heap_advance run source target heap (Position.source index) (targetOption index)
    resources.1 resources.2 memory.1 memory.2 sourceSafe headSafe
  have sourceLinear := OrdinaryPC.ordinary _ _ left leftFound
  have targetLinear := cleanup_optional_linear _ _ right rightFound
  refine ⟨headSafe,?_,heapNext,?_,?_⟩
  · have actual := cleanup_row context offset bound
    have arrayChecked := checked
    rw [←actual.1,←actual.2] at arrayChecked
    have interpreted := cleanup_ordinary_values context offset bound _ result environment run.a.frames source.machine target.machine
      heap.sourceBase heap.targetBase run.entry.frameNoWrap related arrayChecked
    rw [actual.1,actual.2] at interpreted
    have raw : JointRows.Related (sourceDemand context offset).out (targetDemand context offset).out result environment run.a.frames
        (Word.exec (Position.source index) source).machine (execOptional (targetOption index) target).machine := by
      simpa only [Word.exec,execOptional_machine] using interpreted
    refine ⟨environment,?_,bases⟩
    rw [afterEq]
    exact cleanup_reify_values context offset bound result environment run.a.frames _ _ raw
  · intro nextIndex nextBound nextPC
    have positions := cleanup_sequential_pc run node nextIndex source target control _ rfl sourceLinear targetLinear nextBound nextPC
    have member : (node.context,nextIndex) ∈ node.row.successors := by
      rw [cleanup_sequential_successors node _ rfl sourceLinear,positions.1]
      exact List.mem_cons_self
    cases cleanup_link_cases index (cleanup_link_form context offset bound) with
    | call callOffset actual =>
      rw [actual] at leftFound
      change none = some left at leftFound
      contradiction
    | saved load address actual _kept targetEq _member =>
      rw [actual] at leftFound
      obtain ⟨slot,addressEq⟩ := ordinary_saved_slot load address _ left leftFound
      have sourceSaved : Position.source index = .memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val))) := by rw [actual,addressEq]
      have sourcePC : (Word.exec (.memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source).machine.pc =
          BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*nextIndex) := by
        have ready := nextPC
        change (Word.exec (Position.source index) source).machine.pc = _ at ready
        rw [sourceSaved] at ready
        exact ready
      have targetPC : (Word.exec (.memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) target).machine.pc =
          run.a.imageBase+BitVec.ofNat 64 (4*Position.point nextIndex) := by
        have ready := positions.2
        change (execOptional (targetOption index) target).machine.pc = _ at ready
        rw [targetEq,sourceSaved] at ready
        exact ready
      refine ⟨node.context,member,?_⟩
      change CleanupControl run node.context nextIndex (Word.exec (Position.source index) source) (execOptional (targetOption index) target)
      rw [targetEq,sourceSaved]
      exact cleanup_saved_origin_edge run node source target control load slot sourceSaved heap.sourceBase heap.targetBase
        node.context nextIndex member sourcePC targetPC
    | ordinary sourceOrdinary targetOrdinary =>
      have domain := ClassifiedOrigins.names node.facts node.row node.links
      have leftHolds := cleanup_ordinary_origin_frame (ControlExecution.origin (BitVec.ofNat 64 run.base) (run.target.machine.x 30))
        run.a.frames node.facts source.machine (Position.source index) kind sourceOrdinary heap.sourceBase run.entry.frameNoWrap domain control.sourceOrigins
      have rightHolds := optional_ordinary_origins (ControlExecution.targetOrigin run.a.imageBase (run.target.machine.x 30))
        run.a.frames node.facts target (targetOption index) _ right heap.targetBase run.entry.frameNoWrap domain control.targetOrigins targetOrdinary rightFound
      refine ⟨node.context,member,?_⟩
      exact cleanup_unchanged_origin_edge run node source target control _ _ rfl
        (cleanup_ordinary_lookup node.facts node.row _ kind sourceOrdinary) node.context nextIndex member leftHolds rightHolds nextPC positions.2
  · intro _inside
    change (Arm64.exec (Position.source index) source.machine).pc = _
    exact Recipe.sequential_pc _ _ sourceLinear

end SClean.Split.Safety
