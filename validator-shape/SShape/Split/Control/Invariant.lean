import SShape.Split.Control.HeapSteps
import SShape.Split.Control.Scalar
import SShape.Split.Control.Checks
import SShape.Split.Control.Locations
import SShape.Split.Control.CoordinateMap

/-! [inferred] Boundary equality covers only live data registers and flags.
Actual LR values and saved LR words retain paired code origins. A finished
boundary records the common external return PC explicitly.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — actual-state invariant for this control row alone.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

structure Normal (run : Run) (index : Nat) (source target : FragmentV1Machine.State) : Prop where
  bound : index < 4419
  boundary : boundary index = true
  sourcePC : source.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*index)
  targetPC : target.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*coordinate index)
  data : Agree (live index) source.machine target.machine

structure Boundary (run : Run) (source target : FragmentV1Machine.State) : Prop where
  heap : Heap run source target
  route : (∃ index, Normal run index source target) ∨
    (source.machine.pc = host run ∧ target.machine.pc = host run)

 theorem boundary_entry (run : Run) (source target : FragmentV1Machine.State) (related : Boundary run source target) :
    source.entry = (Reference.state run.a run.target).entry := related.heap.sourceEntry

 theorem boundary_finish (run : Run) (source target : FragmentV1Machine.State) (related : Boundary run source target)
    (pc : source.machine.pc = run.target.entry.machine.x 30) : target.machine.pc = run.target.entry.machine.x 30 := by
  rcases related.route with ⟨index,normal⟩ | finished
  · exact False.elim (host_not_index run index normal.bound (pc.symm.trans normal.sourcePC))
  · exact finished.2

 theorem initial_boundary (run : Run) : Boundary run (Reference.state run.a run.target) run.target := by
  have offset : shapedImage.entryOffset = 0 := rfl
  refine ⟨initial_heap run,Or.inl ⟨0,?_,?_,?_,?_,?_⟩⟩
  · decide
  · decide +kernel
  · have pc := run.entry.pc
    simpa [Reference.state,Reference.raw,FragmentV1Machine.lift,offset] using pc
  · have pc := run.entry.pc
    simpa [coordinate,MacroChecks.point_start,offset] using pc
  · exact ⟨fun _ _ => rfl,fun _ => rfl⟩

end SShape.Split.Control
