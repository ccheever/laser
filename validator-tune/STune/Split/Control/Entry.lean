import STune.Split.Control.Invariant
import STune.Split.Control.Partition

/-!
[inferred] The initial machine shares all data views. Its root block has no
Boolean claims, and its saved link cells are uninitialized.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — establish the actual admitted replay entry.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true

theorem root_shape : (blockAt 0).start = 0 ∧ (blockAt 0).claims = [] ∧ (blockAt 0).flagsEqual = true := by decide +kernel

attribute [local irreducible] proposal controlLive bundle SClean.bundle

theorem host_initial (run : Run) : host run = run.target.machine.x 30 := by
  unfold host
  rw [run.entry.canonical]
  rfl

theorem reference_host (run : Run) : (Reference.state run.a run.target).entry.machine.x 30 = host run :=
  (host_initial run).symm

theorem initial_active (verified : ∀ n, n < 964 → replayCheck (blockAt n) = true) (run : Run) :
    Active run (Reference.state run.a run.target) run.target := by
  let cursor : Cursor := {
    number := 0, bound := by decide, replayed := verified 0 (by decide), offset := 0,
    inside := by have bounds := block_bounds 0 (by decide); have start := root_shape.1; omega,
    before := replayInitial (blockAt 0), reached := rfl }
  have root : cursor.index = 0 := by
    change (blockAt 0).start+0 = 0
    rw [root_shape.1]
  have claims : cursor.block.claims = [] := root_shape.2.1
  have bounded : ∀ claim ∈ cursor.block.claims, claim.1 < 31 := by
    intro claim member
    rw [claims] at member
    contradiction
  let source := Reference.state run.a run.target
  have meanings := initial_meaning cursor.block run.a.imageBase source.machine run.target.machine
    (freshValue cursor.block source) bounded
    (by intros; rfl) (by intros; rfl) (by intro claim member; rw [claims] at member; contradiction)
  refine ⟨cursor,⟨⟨initial_heap run,?_,?_⟩⟩⟩
  · rw [root]
    unfold PCs
    rw [Sound.root]
    exact ⟨run.entry.pc,run.entry.pc⟩
  · exact ⟨source,run.target,rfl,meanings.1,meanings.2⟩

end STune.Split.Control
