import SClean.Split.Safety.CleanupFacts
import SClean.Split.Safety.SourcePath
import SClean.Split.Safety.PoolAccess

/-!
[inferred] Reserved SP and frame-base preservation follows directly from the
literal selected instructions, independently of target location or safety.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain reserved resources along the fixed split projection.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Position.target Position.point Position.kept
  SPromote.promotedImage SClean.cleanImage

theorem selected_reserved (index : Nat) (bound : index < 8985) (kept : Position.kept index = true) :
    ReservedInstruction (Position.target (Position.point index)) := by
  have checked := PositionSound.row_checked index bound
  simp only [Position.rowCheck,Bool.and_eq_true] at checked
  have within : Position.point index < 6027 := by
    simpa only [kept,Bool.not_true,Bool.false_or,decide_eq_true_eq] using checked.1.2
  exact ReservedRows.target _ within

theorem project_reserved (instructions : List Arm64.Instr) (source : FragmentV1Machine.State)
    (located : Word.Located SPromote.promotedImage instructions source) :
    ∀ instruction ∈ project instructions source, ReservedInstruction instruction := by
  induction instructions generalizing source with
  | nil => intro _ member; contradiction
  | cons instruction rest ih =>
    obtain ⟨index,bound,_actual,pc⟩ := source_instruction source instruction located.1
    have coordinate := sourceIndex_of_pc source index bound pc
    intro candidate member
    unfold project at member
    rw [coordinate] at member
    dsimp only at member
    split at member
    · rename_i kept
      rcases List.mem_cons.mp member with rfl | later
      · exact selected_reserved index bound kept
      · exact ih (Word.exec instruction source) located.2 candidate later
    · exact ih (Word.exec instruction source) located.2 candidate member

theorem source_reserved (instructions : List Arm64.Instr) (source : FragmentV1Machine.State)
    (located : Word.Located SPromote.promotedImage instructions source) :
    ∀ instruction ∈ instructions, ReservedInstruction instruction := by
  intro instruction member
  exact SPromote.promoted_placement.2.2.2.2.2.2.2.2.2.2.1 instruction
    (Word.located_member SPromote.promotedImage instructions source located instruction member)

theorem projected_resources (run : Run) (head tail : List Arm64.Instr) (split : run.instructions = head++tail) :
    ReservedPath.Final run.target.machine (sourceAt run head).machine ∧
      ReservedPath.Final run.target.machine (targetAt run head).machine := by
  have located := run.located
  rw [split,Word.located_append] at located
  have left := ReservedPath.execute head (ReferenceEntry.state run.a run.base run.target) (source_reserved head _ located.1)
  have right := ReservedPath.execute (project head (ReferenceEntry.state run.a run.base run.target)) run.target
    (project_reserved head _ located.1)
  exact ⟨left,right⟩

theorem projected_stack (run : Run) (head tail : List Arm64.Instr) (split : run.instructions = head++tail) :
    (sourceAt run head).machine.sp = (targetAt run head).machine.sp :=
  (projected_resources run head tail split).1.1.trans (projected_resources run head tail split).2.1.symm

end SClean.Split.Safety
