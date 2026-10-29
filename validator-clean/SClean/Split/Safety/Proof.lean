import SClean.Split.Safety.CleanupActive
import SClean.Split.Safety.CleanupPrefixes

/-!
[inferred] Safety of the fixed cleanup projection follows by induction on
the actual source instruction list. Actual source permission and scope feed
each checked row; target safety is proved before advancing the heap invariant.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close the safety row for arbitrary admitted source runs.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Position.target Position.point Position.kept Demand.proposal Links.proposal BlockData.blocks

theorem cleanup_safe_suffix (run : Run) (rest : List Arm64.Instr) :
    ∀ head, run.instructions = head++rest → CleanupActive run (sourceAt run head) (targetAt run head) →
      Word.Safe (project rest (sourceAt run head)) (targetAt run head) := by
  induction rest with
  | nil => intro head split active; trivial
  | cons instruction rest ih =>
    intro head split active
    obtain ⟨context,offset,bound,before,reached,values,heap,control⟩ := active
    let index := context.block.start+offset
    have within := cleanup_instruction_bounds context offset bound
    have coordinate := cleanup_source_coordinate run head index within control.sourcePC
    have actual := cleanup_actual_instruction run head rest instruction split index coordinate
    have facts := source_access_facts run head rest instruction split index coordinate actual
    have sourceSafe := cleanup_source_safe run head rest instruction split
    have primitive := cleanup_source_primitive run head rest instruction split
    rw [←actual] at sourceSafe primitive
    obtain ⟨after,rowStep,nextReached⟩ := cleanup_table_next context offset bound before reached
    obtain ⟨symbolic,checked,afterEq⟩ := cleanup_table_step context.block offset context.block.source[offset] before after rowStep
    rw [(cleanup_row context offset bound).1,(cleanup_row context offset bound).2,←cleanup_source_out context offset bound] at checked
    obtain ⟨environment,related,bases⟩ := values
    have result := cleanup_dispatch run context offset bound before after symbolic (sourceAt run head) (targetAt run head) heap control facts
      environment related bases reached checked afterEq primitive sourceSafe
    have sourceStepEq : sourceAt run (head++[instruction]) = cleanupSourceStep index (sourceAt run head) := by
      rw [sourceAt_snoc]
      change Word.exec instruction (sourceAt run head) = Word.exec (Position.source index) (sourceAt run head)
      rw [actual]
    have targetStepEq : targetAt run (head++[instruction]) = cleanupTargetStep index (targetAt run head) :=
      targetAt_snoc run head instruction index coordinate
    have tailSafe : Word.Safe (project rest (Word.exec instruction (sourceAt run head)))
        (execOptional (targetOption index) (targetAt run head)) := by
      cases rest with
      | nil => trivial
      | cons next tail =>
        have nextSplit : run.instructions = (head++[instruction])++next::tail := by
          simpa only [List.append_assoc,List.singleton_append] using split
        obtain ⟨nextIndex,nextBound,nextPC⟩ := cleanup_next_located run (head++[instruction]) tail next nextSplit
        rw [sourceStepEq] at nextPC
        have stack := projected_stack run (head++[instruction]) (next::tail) nextSplit
        rw [sourceStepEq,targetStepEq] at stack
        have nextActive := cleanup_active_advance run context offset bound before after (sourceAt run head) (targetAt run head)
          control result nextReached nextIndex nextBound nextPC stack
        have completed := ih (head++[instruction]) nextSplit (by rw [sourceStepEq,targetStepEq]; exact nextActive)
        rw [sourceAt_snoc,targetAt_snoc run head instruction index coordinate] at completed
        exact completed
    cases kept : Position.kept index with
    | false =>
      rw [project_deleted instruction rest (sourceAt run head) (by rw [coordinate]; exact kept)]
      have none : targetOption index = none := by simp only [targetOption,kept,Bool.false_eq_true,↓reduceIte]
      rw [none] at tailSafe
      exact tailSafe
    | true =>
      rw [project_kept instruction rest (sourceAt run head) (by rw [coordinate]; exact kept),coordinate]
      have some : targetOption index = some (Position.target (Position.point index)) := by simp only [targetOption,kept,↓reduceIte]
      have safe := result.safe
      change OptionalSafe (targetOption index) (targetAt run head) at safe
      rw [some] at safe tailSafe
      exact ⟨safe _ (List.mem_singleton.mpr rfl),tailSafe⟩

theorem proof : SClean.Split.SafetyRow := by
  intro run
  exact cleanup_safe_suffix run run.instructions [] rfl (cleanup_active_initial run)

end SClean.Split.Safety
