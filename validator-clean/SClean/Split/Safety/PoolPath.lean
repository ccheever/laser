import SClean.Split.Safety.GuardHistory

/-!
[inferred] Global source pool bounds follow from actual path induction,
the checked incoming-edge restriction, and initialized saved-link origins.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — discharge the global source threshold provenance obligation.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def GuardedPath : List Arm64.Instr → FragmentV1Machine.State → Prop
  | [],_ => True
  | instruction::rest,source =>
    GuardHistory (sourceIndex source) source.machine ∧
      GuardedPath rest (Word.exec instruction source)

theorem guarded_append (left right : List Arm64.Instr) (source : FragmentV1Machine.State) :
    GuardedPath (left++right) source ↔ GuardedPath left source ∧ GuardedPath right (Word.execute left source) := by
  induction left generalizing source with
  | nil => simp [GuardedPath,Word.execute]
  | cons instruction rest ih => simp [GuardedPath,Word.execute,ih,and_assoc]

theorem guarded_path (run : Run) (instructions : List Arm64.Instr) (source : FragmentV1Machine.State)
    (entry : source.entry.input.imageBase = BitVec.ofNat 64 run.base)
    (origins : SourceOrigins run.a.frames (BitVec.ofNat 64 run.base) (run.target.machine.x 30) source)
    (history : GuardHistory (sourceIndex source) source.machine)
    (located : Word.Located SPromote.promotedImage instructions source)
    (safe : Word.Safe instructions source)
    (scope : SPromote.AccessClass.Path run.a.frames (BitVec.ofNat 64 run.base)
      SPromote.Context.proposal.taken instructions source) : GuardedPath instructions source := by
  induction instructions generalizing source with
  | nil => trivial
  | cons instruction rest ih =>
    refine ⟨?_,?_⟩
    · exact history
    · cases rest with
      | nil => trivial
      | cons next tail =>
        obtain ⟨index,bound,actual,sourcePC⟩ := source_instruction source instruction located.1
        have coordinate := sourceIndex_of_pc source index bound sourcePC
        rw [coordinate] at history
        have pc : source.machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*index) := by
          simpa only [entry] using sourcePC
        have nextOrigins := source_origins_step run.a.frames (BitVec.ofNat 64 run.base) (run.target.machine.x 30)
          source index bound pc run.entry.frameNoWrap origins (actual.symm ▸ safe.1) (actual.symm ▸ scope.1)
        rw [actual] at nextOrigins
        obtain ⟨nextIndex,nextBound,_nextActual,nextPC⟩ :=
          source_instruction (Word.exec instruction source) next located.2.1
        have nextCoordinate := sourceIndex_of_pc (Word.exec instruction source) nextIndex nextBound nextPC
        have nextLocation : (Word.exec (Position.source index) source).machine.pc =
            BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*nextIndex) := by
          simpa only [actual,Word.exec_entry,entry] using nextPC
        have nextHistory := guard_history_step run source index nextIndex bound pc nextLocation origins.link history
        rw [actual] at nextHistory
        have ready : GuardHistory (sourceIndex (Word.exec instruction source)) (Word.exec instruction source).machine := by
          rw [nextCoordinate]
          exact nextHistory
        exact ih (Word.exec instruction source) entry nextOrigins ready located.2 safe.2 scope.2

theorem run_guarded (run : Run) :
    GuardedPath run.instructions (ReferenceEntry.state run.a run.base run.target) := by
  have root : sourceIndex (ReferenceEntry.state run.a run.base run.target) = 0 := by
    apply sourceIndex_of_pc _ 0 (by decide)
    change BitVec.ofNat 64 run.base = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*0)
    simp
  apply guarded_path run run.instructions _ rfl (source_origins_initial run) ?_ run.located run.safe run.scope
  rw [root]
  exact guard_history_initial _

theorem source_prefix_history (run : Run) (head tail : List Arm64.Instr) (instruction : Arm64.Instr)
    (split : run.instructions = head++instruction::tail) :
    GuardHistory (sourceIndex (Word.execute head (ReferenceEntry.state run.a run.base run.target)))
      (Word.execute head (ReferenceEntry.state run.a run.base run.target)).machine := by
  have guarded := run_guarded run
  rw [split,guarded_append] at guarded
  exact guarded.2.1

theorem source_pool_bound (run : Run) (head tail : List Arm64.Instr) (instruction : Arm64.Instr)
    (split : run.instructions = head++instruction::tail)
    (atPool : sourceIndex (Word.execute head (ReferenceEntry.state run.a run.base run.target)) = 4996) :
    ((Word.execute head (ReferenceEntry.state run.a run.base run.target)).machine.x 9).toNat < 309 := by
  have history := source_prefix_history run head tail instruction split
  rw [atPool] at history
  exact guard_history_bound _ history

end SClean.Split.Safety
