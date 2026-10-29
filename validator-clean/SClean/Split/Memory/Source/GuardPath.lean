import SClean.Split.Memory.Source.GuardHistory

/-!
[inferred] Carry the concrete guard history along every visited source PC.
This is a source-only fact and does not assert any projected-path correctness.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — derive the actual pool bound at every reached source load.
-/
namespace SClean.Split.Memory.Source
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def GuardPath : List Arm64.Instr → FragmentV1Machine.State → Prop
  | [],_ => True
  | instruction::rest,source => GuardHistory (sourceIndex source) source.machine ∧
      GuardPath rest (Word.exec instruction source)

theorem guard_path (run : Run) (instructions : List Arm64.Instr)
    (source : FragmentV1Machine.State)
    (entry : source.entry.input.imageBase = BitVec.ofNat 64 run.base)
    (origins : SourceOrigins run.a.frames (BitVec.ofNat 64 run.base)
      (run.target.machine.x 30) source)
    (history : GuardHistory (sourceIndex source) source.machine)
    (located : Word.Located SPromote.promotedImage instructions source)
    (safe : Word.Safe instructions source)
    (scope : SPromote.AccessClass.Path run.a.frames (BitVec.ofNat 64 run.base)
      SPromote.Context.proposal.taken instructions source) : GuardPath instructions source := by
  induction instructions generalizing source with
  | nil => trivial
  | cons instruction rest ih =>
    refine ⟨history,?_⟩
    obtain ⟨index,bound,actual,pc⟩ := source_instruction source instruction located.1
    have indexEq := sourceIndex_of_pc source index bound pc
    rw [entry] at pc
    have nextOrigins := source_origins_step _ _ _ source index bound pc run.entry.frameNoWrap
      origins (actual.symm ▸ safe.1) (actual.symm ▸ scope.1)
    rw [actual] at nextOrigins
    cases rest with
    | nil => trivial
    | cons next tail =>
      obtain ⟨nextIndex,nextBound,_nextActual,nextPC⟩ :=
        source_instruction (Word.exec instruction source) next located.2.1
      have nextEq := sourceIndex_of_pc (Word.exec instruction source) nextIndex nextBound nextPC
      rw [Word.exec_entry,entry] at nextPC
      have nextHistory : GuardHistory nextIndex (Word.exec instruction source).machine := by
        rw [indexEq] at history
        rw [←actual] at nextPC ⊢
        exact guard_history_step run source index nextIndex bound pc nextPC origins.link history
      have nextHistory : GuardHistory (sourceIndex (Word.exec instruction source))
          (Word.exec instruction source).machine := by rw [nextEq]; exact nextHistory
      exact ih _ entry nextOrigins nextHistory located.2 safe.2 scope.2

theorem run_guard_path (run : Run) :
    GuardPath run.instructions (ReferenceEntry.state run.a run.base run.target) := by
  have zero : sourceIndex (ReferenceEntry.state run.a run.base run.target) = 0 := by
    apply sourceIndex_of_pc _ 0 (by decide)
    change BitVec.ofNat 64 run.base = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*0)
    simp
  exact guard_path run run.instructions _ rfl (source_origins_initial run)
    (by rw [zero]; exact guard_history_initial _) run.located run.safe run.scope

theorem guard_path_prefix (head : List Arm64.Instr) (instruction : Arm64.Instr)
    (tail : List Arm64.Instr) (source : FragmentV1Machine.State)
    (path : GuardPath (head++instruction::tail) source) :
    GuardHistory (sourceIndex (Word.execute head source)) (Word.execute head source).machine := by
  induction head generalizing source with
  | nil => exact path.1
  | cons first rest ih => exact ih (Word.exec first source) path.2

theorem source_pool_index_bound (run : Run) (head : List Arm64.Instr)
    (instruction : Arm64.Instr) (tail : List Arm64.Instr)
    (split : run.instructions = head++instruction::tail)
    (atLoad : sourceIndex (Word.execute head (ReferenceEntry.state run.a run.base run.target)) = 4996) :
    ((Word.execute head (ReferenceEntry.state run.a run.base run.target)).machine.x 9).toNat < 309 := by
  have path := run_guard_path run
  rw [split] at path
  have history := guard_path_prefix head instruction tail _ path
  rw [atLoad] at history
  exact guard_history_bound _ history

#print axioms source_pool_index_bound
end SClean.Split.Memory.Source
