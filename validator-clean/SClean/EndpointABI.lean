import SClean.PathCompletion
import SClean.ReservedPath
import SClean.ReferenceEntry

/-!
[inferred] Only the nonreserved callee-saved scalar results and restored link
need transfer from the reference endpoint. The actual clean path preserves
SP, x18, x29 and v8..v15 by complete-image placement semantics.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — derive the full concrete target ABI from terminal live values and actual reserved execution.
-/
namespace SClean.EndpointABI
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem frame (a : EntryInput) (base : Nat) (target : FragmentV1Machine.State) (sourceFinal : FragmentV1Machine.State)
    (instructions : List Arm64.Instr) (entry : ArtifactEntryFor lexerS3 cleanImage.toArtifact a target)
    (located : Word.Located cleanImage instructions target)
    (sourceAbi : ABIFrame (ReferenceEntry.state a base target).entry.machine sourceFinal.machine)
    (link : (Word.execute instructions target).machine.x 30 = target.entry.machine.x 30)
    (callee : ∀ r : Fin 31, 19 ≤ r.val → r.val < 29 → sourceFinal.machine.x r = (Word.execute instructions target).machine.x r) :
    ABIFrame target.entry.machine (Word.execute instructions target).machine := by
  have reserved := ReservedPath.clean instructions target located
  have snapshot := (PathCompletion.snapshot a target entry).2.2
  refine ⟨reserved.1.trans (congrArg Arm64.State.sp snapshot).symm,link,
    reserved.2.2.1.trans (congrArg (fun s : Arm64.State => s.x 18) snapshot).symm,?_,?_⟩
  · intro r lower upper
    by_cases last : r.val = 29
    · have register : r = 29 := Fin.ext last
      subst r
      exact reserved.2.2.2.1.trans (congrArg (fun s : Arm64.State => s.x 29) snapshot).symm
    · have bound : r.val < 29 := by omega
      exact (callee r lower bound).symm.trans ((sourceAbi.2.2.2.1 r lower upper).trans (congrArg (fun s : Arm64.State => s.x r) snapshot).symm)
  · intro r lower upper
    exact (reserved.2.2.2.2 r lower upper).trans (congrArg (fun s : Arm64.State => s.v r) snapshot).symm

#print axioms frame
end SClean.EndpointABI
