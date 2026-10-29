import SShape.Split.Memory.Machine

/-! [inferred] A known located region is a prefix of the admitted returning
source trace. It cannot be cut short at an internal source location.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — connect proposed macro paths to the actual admitted instruction list.
-/
namespace SShape.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem located_prefix (expected actual : List Instr) (source : FragmentV1Machine.State) (host : Addr)
    (known : Word.Located STune.tunedImage expected source) (located : Word.Located STune.tunedImage actual source)
    (returned : (Word.execute actual source).machine.pc = host)
    (outside : ∀ i, i < 4419 → host ≠ source.entry.input.imageBase+BitVec.ofNat 64 (4*i)) :
    ∃ rest, actual = expected++rest := by
  induction expected generalizing actual source with
  | nil => exact ⟨actual,rfl⟩
  | cons word rest ih =>
    cases actual with
    | nil =>
      obtain ⟨i,bound,found,pc⟩ := known.1
      rw [STune.DecodeFacts.instruction_count] at bound
      exact False.elim (outside i bound (returned.symm.trans pc))
    | cons other tail =>
      obtain ⟨i,bound,found,pc⟩ := known.1
      obtain ⟨j,inside,present,atPC⟩ := located.1
      rw [STune.DecodeFacts.instruction_count] at bound inside
      have same := STune.Split.Memory.PC.unique source.entry.input.imageBase i j (by omega) (by omega) (pc.symm.trans atPC)
      subst j
      have same : word = other := Option.some.inj (found.symm.trans present)
      subst other
      obtain ⟨suffix,eq⟩ := ih tail (Word.exec word source) known.2 located.2 returned outside
      exact ⟨suffix,by simp only [List.cons_append,eq]⟩

end SShape.Split.Memory
