import SDscan.Split.Line.Prior.Prefix

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain actual initialized bytes along a scalar-matched common prefix.
namespace SDscan.Split.Line.Prior
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem ghosts_step (run : Run 3) (trace : SourceTrace run) (instruction : Instr) (rest : List Instr)
    (source scalar : FragmentV1Machine.State) (history : History run trace (instruction::rest) source)
    (related : Mirror run source scalar) (ghosts : source.initialized = scalar.initialized) :
    (Word.exec instruction source).initialized = (Word.exec instruction scalar).initialized := by
  have position := history.position
  have form := context_form instruction (source_context _ position.1 instruction position.2.1).2
  have shape := context_data_shape instruction form
  cases shape with
  | free _ checked =>
    rw [no_stores_ghosts instruction source (data_free_effects instruction checked source.machine).2,
      no_stores_ghosts instruction scalar (data_free_effects instruction checked scalar.machine).2]
    exact ghosts
  | memory load size rt rn mode plain =>
    exact memory_ghosts source scalar load size rt rn mode
      (memory_addresses Empty.allKeys source.machine scalar.machine related.data related.stack load size rt rn mode
        (inputs _ position.1 _ position.2.1)) ghosts

theorem ghosts_prefix (run : Run 3) (trace : SourceTrace run) (old : SShape.Run)
    (input : old.a = run.a) (entry : old.target = Baseline.scalar run)
    (head tail : List Instr) (source scalar : FragmentV1Machine.State)
    (history : History run trace (head++tail) source) (path : Path run head source)
    (related : Mirror run source scalar) (ghosts : source.initialized = scalar.initialized)
    (cursor : Empty.ScalarCursor old history.headCode scalar) :
    (Word.execute head source).initialized = (Word.execute head scalar).initialized := by
  induction head generalizing source scalar with
  | nil => exact ghosts
  | cons first later ih =>
    obtain ⟨remaining,split⟩ := current run trace old entry first (later++tail) source scalar history path.1 related cursor
    have nextRelated := step run trace old input first (later++tail) source scalar history path.1 related cursor remaining split
    have nextGhosts := ghosts_step run trace first (later++tail) source scalar history related ghosts
    exact ih (Word.exec first source) (Word.exec first scalar) history.next path.2 nextRelated nextGhosts (cursor.next first remaining split)

theorem at_prefix_ghosts (run : Run 3) (trace : SourceTrace run) (old : SShape.Run)
    (input : old.a = run.a) (entry : old.target = Baseline.scalar run)
    (remaining : List Instr) (source scalar : FragmentV1Machine.State)
    (history : History run trace remaining source) (path : Path run history.headCode (Reference.state 3 run.a run.target))
    (cursor : Empty.ScalarCursor old history.headCode scalar) : source.initialized = scalar.initialized := by
  let initial : History run trace (history.headCode++remaining) (Reference.state 3 run.a run.target) := ⟨[],history.split,rfl⟩
  have ghosts := ghosts_prefix run trace old input entry history.headCode remaining _ (Baseline.scalar run)
    initial path (initial_mirror run) rfl ⟨old.shaped,rfl,entry.symm⟩
  rw [←history.atState,←entry,←cursor.atState] at ghosts
  exact ghosts

#print axioms at_prefix_ghosts
end SDscan.Split.Line.Prior
