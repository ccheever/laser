import SShape.Split.Values.LocalFacts

-- @ref LLP 0002.003#34-producers — extract proved local CFG paths from the arbitrary actual returning trace.
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem returning_prefix (image : Image) (host : Addr) (localPath instructions : List Instr)
    (source : FragmentV1Machine.State) (small : 4*image.intentions.length < 2^64)
    (outside : ∀ index, index < image.intentions.length →
      source.entry.input.imageBase+BitVec.ofNat 64 (4*index) ≠ host)
    (prefixLocated : Word.Located image localPath source) (located : Word.Located image instructions source)
    (returned : (Word.execute instructions source).machine.pc = host) :
    ∃ rest, instructions = localPath++rest := by
  induction localPath generalizing instructions source with
  | nil => exact ⟨instructions,rfl⟩
  | cons first tail ih =>
    cases instructions with
    | nil =>
      obtain ⟨index,bound,_lookup,pc⟩ := prefixLocated.1
      exact False.elim (outside index bound (pc.symm.trans returned))
    | cons candidate rest =>
      have same := SPromote.LinearUpgrade.instruction_unique image source first candidate small prefixLocated.1 located.1
      subst candidate
      obtain ⟨remaining,split⟩ := ih rest (Word.exec first source) outside prefixLocated.2 located.2 returned
      exact ⟨remaining,by rw [split]; rfl⟩

end SShape.Split.Values
