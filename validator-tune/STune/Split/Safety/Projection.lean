import STune.Split.Safety.Facts
import STune.Split.Safety.Heap
import STune.Lookup

/-! [inferred] The additional projection is applied to the very same clean
words selected by the prior layer's actual traversal. Removed words stutter;
retained words execute once at the composed checked coordinate.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — identify optional local execution with the frozen target projection.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.proposal SClean.Demand.proposal SClean.BlockData.blocks
  SClean.Position.point SClean.Position.kept SClean.Position.source SClean.Position.target
  Certificate.point Certificate.kept Certificate.target Certificate.source

theorem clean_index_bound (index : Nat) (bound : index < 8985) : SClean.Position.point index < 6027 := by
  have last : SClean.Position.point 8984 = 6026 := by decide +kernel
  have before := SClean.PositionSound.monotone index 8984 (by omega) (by decide)
  omega

theorem source_candidate (index : Nat) (instruction : Instr) (actual : Local.sourceOption index = some instruction) :
    SClean.Position.kept index = true ∧ Certificate.source (SClean.Position.point index) = instruction := by
  unfold Local.sourceOption SClean.Split.Safety.targetOption at actual
  split at actual
  · rename_i kept
    exact ⟨kept,by simpa only [Certificate.source,SClean.Position.target] using Option.some.inj actual⟩
  · contradiction

theorem target_candidate (index : Nat) (instruction : Instr) (actual : Local.targetOption index = some instruction) :
    SClean.Position.kept index = true ∧ Certificate.kept (SClean.Position.point index) = true ∧
      Certificate.target (Certificate.point (SClean.Position.point index)) = instruction := by
  unfold Local.targetOption at actual
  split at actual
  · rename_i cleanKept
    unfold Certificate.selected at actual
    split at actual
    · rename_i tuneKept
      exact ⟨cleanKept,tuneKept,Option.some.inj actual⟩
    · contradiction
  · contradiction

theorem target_reserved (index : Nat) (bound : index < 8985) :
    ∀ instruction ∈ (Local.targetOption index).toList, ReservedInstruction instruction := by
  intro instruction member
  have actual := Option.mem_toList.mp member
  obtain ⟨_clean,tuneKept,same⟩ := target_candidate index instruction actual
  have coordinate := Sound.target_bound _ (clean_index_bound index bound) tuneKept
  have found := Lookup.target _ coordinate
  rw [same] at found
  exact tuned_placement.2.2.2.2.2.2.2.2.2.2.1 instruction (List.mem_of_getElem? found)

theorem source_reserved (index : Nat) (bound : index < 8985) :
    ∀ instruction ∈ (Local.sourceOption index).toList, ReservedInstruction instruction := by
  intro instruction member
  obtain ⟨_kept,same⟩ := source_candidate index instruction (Option.mem_toList.mp member)
  have within : SClean.Position.point index < SClean.cleanImage.intentions.length := by
    rw [SClean.DecodeFacts.instruction_count]
    exact clean_index_bound index bound
  have lookup := Lookup.source _ (clean_index_bound index bound)
  rw [List.getElem?_eq_getElem within,Option.getD_some,same] at lookup
  exact SClean.clean_placement.2.2.2.2.2.2.2.2.2.2.1 instruction (lookup ▸ List.getElem_mem within)

theorem source_base (run : Run) (index : Nat) (bound : index < 8985) (source : FragmentV1Machine.State)
    (base : source.machine.x 6 = run.a.frames) :
    (optionalExec (Local.sourceOption index) source).machine.x 6 = run.a.frames := by
  cases actual : Local.sourceOption index with
  | none => exact base
  | some instruction =>
    exact ((source_reserved index bound instruction (by rw [actual]; simp) source.machine).2.1).trans base

theorem source_stack (index : Nat) (bound : index < 8985) (source : FragmentV1Machine.State) :
    (optionalExec (Local.sourceOption index) source).machine.sp = source.machine.sp := by
  cases actual : Local.sourceOption index with
  | none => rfl
  | some instruction => exact (source_reserved index bound instruction (by rw [actual]; simp) source.machine).1

theorem target_base (run : Run) (index : Nat) (bound : index < 8985) (target : FragmentV1Machine.State)
    (base : target.machine.x 6 = run.a.frames) :
    (optionalExec (Local.targetOption index) target).machine.x 6 = run.a.frames := by
  cases actual : Local.targetOption index with
  | none => exact base
  | some instruction =>
    have reserved := target_reserved index bound instruction (by rw [actual]; simp)
    exact ((reserved target.machine).2.1).trans base

theorem target_stack (index : Nat) (bound : index < 8985) (target : FragmentV1Machine.State) :
    (optionalExec (Local.targetOption index) target).machine.sp = target.machine.sp := by
  cases actual : Local.targetOption index with
  | none => rfl
  | some instruction =>
    exact ((target_reserved index bound instruction (by rw [actual]; simp)) target.machine).1

theorem optional_execute (instruction : Option Instr) (state : FragmentV1Machine.State) :
    Word.execute instruction.toList state = optionalExec instruction state := by cases instruction <;> rfl

theorem clean_index (old : SClean.Split.Run) (cursor : Cursor)
    (sources : SClean.Split.Control.Placement old → FragmentV1Machine.State) (source : FragmentV1Machine.State)
    (invariant : SClean.Split.Control.RowInvariant old cursor sources source) :
    STune.sourceIndex source = SClean.Position.point cursor.index := by
  apply sourceIndex_of_pc source _ (clean_index_bound cursor.index cursor.bounds.2.2)
  rw [invariant.heap.targetEntry,old.entry.canonical]
  exact invariant.pcs.2

theorem project_optional (old : SClean.Split.Run) (cursor : Cursor)
    (sources : SClean.Split.Control.Placement old → FragmentV1Machine.State) (source : FragmentV1Machine.State)
    (invariant : SClean.Split.Control.RowInvariant old cursor sources source) :
    project (SClean.Split.Control.selected cursor.index).toList source = (Local.targetOption cursor.index).toList := by
  have coordinate := clean_index old cursor sources source invariant
  unfold SClean.Split.Control.selected Local.targetOption
  cases kept : SClean.Position.kept cursor.index with
  | false => rfl
  | true =>
    simp only [↓reduceIte,Option.toList_some,project,coordinate]
    unfold Certificate.selected
    cases retained : Certificate.kept (SClean.Position.point cursor.index) <;> rfl

theorem project_head (old : SClean.Split.Run) (cursor : Cursor)
    (sources : SClean.Split.Control.Placement old → FragmentV1Machine.State) (source : FragmentV1Machine.State)
    (invariant : SClean.Split.Control.RowInvariant old cursor sources source) (rest : List Instr) :
    project (SClean.Split.project (SClean.Position.source cursor.index::rest)
      (sources (SClean.Split.Control.anchor old))) source =
      (Local.targetOption cursor.index).toList ++
        project (SClean.Split.project rest (SClean.Split.Control.nextSources cursor sources (SClean.Split.Control.anchor old)))
          (SClean.Split.Control.nextTarget cursor source) := by
  rw [SClean.Split.Control.project_head old cursor sources source invariant rest,project_append,
    project_optional old cursor sources source invariant,SClean.Split.Control.optional_execute]
  rfl

end STune.Split.Safety
