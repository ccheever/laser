import STune.Split.Memory.Cursor

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — initialize the actual trace with equal ordinary entry values and retained bytes.
namespace STune.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem entry_view (run : Run) (q : Nat) (small : q < 34) :
    SClean.Interpretation.view run.a.frames (Reference.state run.a run.target).machine q =
      SClean.Interpretation.view run.a.frames run.target.machine q := by
  exact SClean.StoreInterpretation.small_view run.a.frames run.target.machine _ run.target.machine.pc q (by omega)

theorem initial_cursor (all : AllChecked) (run : Run) :
    Nonempty (Cursor run (Reference.state run.a run.target) run.target) := by
  have fields := Blocks.root_fields
  have bounds := Blocks.shape 0 (by decide) Blocks.root Blocks.root_found
  have checked : Metadata.check Blocks.root = true := all 0 (by decide)
  have shared : Boundary.Shared run.a.frames Blocks.root.start (Reference.state run.a run.target).machine run.target.machine := by
    intro q data _ _ _
    exact entry_view run q (ScalarMeaning.small q data)
  have incoming : Boundary.Incoming run.a.frames Blocks.root (Reference.state run.a run.target).machine run.target.machine := by
    refine ⟨fun _ => entry_view run 32 (by decide),?_⟩
    intro claim member
    rw [fields.2.1] at member
    contradiction
  have meaning := Boundary.snapshot run.a.frames run.a.imageBase (ScalarReplay.initial Blocks.root) _ _
    (Boundary.initial run.a.frames run.a.imageBase Blocks.root _ _ shared rfl incoming)
  refine ⟨⟨0,by decide,Blocks.root,Blocks.root_found,checked,0,by omega,
    ScalarReplay.snapshot (ScalarReplay.initial Blocks.root),rfl,?_,meaning⟩⟩
  simpa only [fields.1,Nat.add_zero] using Machine.initial run

end STune.Split.Memory
