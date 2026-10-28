import SPromote.CopySafety
import SPromote.PathCompletion

/-!
[inferred] Frame permissions come from the raw target artifact entry and stay
unchanged through execution, because the snapshot is immutable.
-- @ref LLP 0002.003#118-s4-the-route — reuse the real target frame region for inserted and retained accesses.
-/
namespace SPromote.FrameRuntime
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem extent : lexerS3.entry.frameBytes = 25904 := by decide +kernel

structure Valid (frame : Addr) (state : FragmentV1Machine.State) : Prop where
  inputFrames : state.entry.input.frames = frame
  member : Recipe.frameRegion lexerS3 state.entry.input ∈ state.entry.regions
  nowrap : state.entry.input.frames.toNat+lexerS3.entry.frameBytes ≤ 2^64

theorem after (frame : Addr) (state : FragmentV1Machine.State) (instructions : List Arm64.Instr) (valid : Valid frame state) :
    Valid frame (Word.execute instructions state) := by
  refine ⟨?_,?_,?_⟩
  · simpa only [Word.execute_entry] using valid.inputFrames
  · simpa only [Word.execute_entry] using valid.member
  · simpa only [Word.execute_entry] using valid.nowrap

theorem entry (a : EntryInput) (state : FragmentV1Machine.State)
    (entry : FragmentV1Machine.ArtifactEntryFor lexerS3 promotedImage.toArtifact a state) : Valid a.frames state := by
  have snapshot := PathCompletion.snapshot a state entry
  refine ⟨by rw [snapshot.1],?_,?_⟩
  · rw [snapshot.1,snapshot.2.1]
    exact privateFrameRegion_mem lexerS3 a
  · rw [snapshot.1]
    exact entry.frameNoWrap

theorem copy (frame : Addr) (state : FragmentV1Machine.State) (operation : CopyMachine.Copy 3238)
    (valid : Valid frame state) (base : state.machine.x 6 = frame) (needed : CopySafety.Needs frame state operation) :
    ∀ event ∈ Lower.accesses operation.instruction state.machine, FragmentV1Machine.AccessAllowed state event := by
  apply CopySafety.copy_safe lexerS3 state.entry.input state operation (base.trans valid.inputFrames.symm) valid.member valid.nowrap
    (by rw [extent]; omega)
  simpa only [valid.inputFrames] using needed

#print axioms copy
end SPromote.FrameRuntime
