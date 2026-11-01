import Layout.Dscan.SlicePR.IdentifierOrdinary
import SDscan.Split.Bridge.IdentifierAssembly
import SDscan.Split.Bridge.Replay
import SDscan.Split.Bridge.SliceP.Shape
import SDscan.Split.Bridge.SliceE

/-! [inferred] One complete stage-2 path carries the stronger byte monitor.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — deterministic prefix transfer applies to every supplied source history.
-/
namespace Layout.Dscan.SlicePR.Identifiers
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SDscan SDscan.Split SDscan.Split.Bridge
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

theorem completed_path (c : IdentifierContext) : ∃ code,
    Word.Decodes code c.run.target ∧ Word.InCode (before 2).toArtifact code c.run.target ∧
    PolicyPath (ReadGuard c.old.a) code c.run.target ∧
    (Word.execute code c.run.target).machine.pc = c.run.target.entry.machine.x 30 := by
  have good : GoodSlots [] := by intro offset member; contradiction
  have sourcePolicy := SliceP.shaped_policy c.old [] good
  have localReplay : LocalReplay c.old.shaped (before 2) c.run.target
      (IdentifierRelated c []) (ReadGuard c.old.a) := by
    refine ⟨SliceO.initial c [] good,?_⟩
    intro head instruction tail target split related
    have advance : ReadAdvance c [] head instruction tail target := by
      by_cases helper : (Word.execute head c.old.target).machine.pc = c.old.a.imageBase+7328
      · exact helper_advance c [] head instruction tail target split related helper
      · by_cases inlineSite : (Word.execute head c.old.target).machine.pc = c.old.a.imageBase+13440
        · exact inline_advance c [] head instruction tail target split related inlineSite
        · exact ordinary c [] good sourcePolicy head instruction tail target split related helper inlineSite
    obtain ⟨consumed,remaining,emitted,splitChunk,positive,path,guard,after⟩ := advance
    exact ⟨consumed,remaining,emitted,splitChunk,positive,⟨path.decoded,path.inCode,guard⟩,after⟩
  obtain ⟨code,path,finished⟩ := replay_principle _ _ _ _ _ localReplay
  exact ⟨code,path.decoded,path.inCode,path.holds,(e_slice c [] good _ finished).returned⟩

theorem prefix_reads (a : EntryInput) (memory : Mem) (initial : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (machine : MachineEntry lexerS3 (before 2).machine.mem (before 2).machine.initialized
      (before 2).machine.reg a memory initial)
    (entry : ArtifactEntryFor lexerS3 (before 2).toArtifact a initial) :
    PrefixPolicy (before 2) initial (ReadGuard a) := by
  obtain ⟨c,input,target⟩ := identifier_context a memory initial contract machine entry
  obtain ⟨code,decoded,inCode,guard,returned⟩ := completed_path c
  have oldInput := c.input.trans input
  rw [oldInput,target] at guard
  rw [target] at decoded inCode returned
  apply prefix_policy (before 2) initial (ReadGuard a) code decoded inCode guard returned
  have input : initial.entry.input = a := by rw [entry.canonical]; rfl
  have snapshot : initial.entry.machine = initial.machine := by rw [entry.canonical]; rfl
  simpa only [input,snapshot] using entry.returnOutside

#print axioms completed_path
#print axioms prefix_reads
end Layout.Dscan.SlicePR.Identifiers
