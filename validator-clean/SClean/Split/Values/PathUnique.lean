import SClean.Split.Projection
import SPromote.LinearUpgrade

/-!
[inferred] A new source monitor may be proved on its own canonical path.
Located returning paths from the same machine are unique, so that monitor
then applies to the arbitrary path packaged by the frozen Run interface.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — transfer reached-source facts without strengthening Run.
-/
namespace SClean.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem returning_paths_unique (image : Image) (host : Addr) (left right : List Arm64.Instr)
    (source : FragmentV1Machine.State) (small : 4*image.intentions.length < 2^64)
    (outside : ∀ index, index < image.intentions.length →
      source.entry.input.imageBase+BitVec.ofNat 64 (4*index) ≠ host)
    (locatedLeft : Word.Located image left source) (locatedRight : Word.Located image right source)
    (returnedLeft : (Word.execute left source).machine.pc = host)
    (returnedRight : (Word.execute right source).machine.pc = host) : left = right := by
  induction left generalizing right source with
  | nil =>
    cases right with
    | nil => rfl
    | cons instruction rest =>
      obtain ⟨index,bound,_actual,pc⟩ := locatedRight.1
      exact False.elim (outside index bound (pc.symm.trans returnedLeft))
  | cons instruction rest ih =>
    cases right with
    | nil =>
      obtain ⟨index,bound,_actual,pc⟩ := locatedLeft.1
      exact False.elim (outside index bound (pc.symm.trans returnedRight))
    | cons other tail =>
      have same := SPromote.LinearUpgrade.instruction_unique image source instruction other small locatedLeft.1 locatedRight.1
      subst other
      exact congrArg (List.cons instruction) (ih tail (Word.exec instruction source) outside locatedLeft.2 locatedRight.2
        returnedLeft returnedRight)

#print axioms returning_paths_unique
end SClean.Split.Values
