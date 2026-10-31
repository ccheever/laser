import SDscan.Split.Line.Prior.ByteAt.Actual

/-! [inferred] A finite candidate whose every internal PC has a real decoded
source instruction is a prefix of the actual returning source trace. Its
safety is inherited from that trace, rather than separately assumed.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — connect short callee equations to one actual execution.
-/
namespace SDscan.Split.Line.Prior.ByteAt
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def Fetches (run : Run 3) (code : List Arm64.Instr) (state : FragmentV1Machine.State) : Prop :=
  ∀ head instruction rest, code = head++instruction::rest →
    ∃ i, i < 4423 ∧ codeAt i = some instruction ∧
      (Word.execute head state).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)

theorem fetched_prefix (run : Run 3) (trace : SourceTrace run) (candidate remaining : List Arm64.Instr)
    (source : FragmentV1Machine.State) (history : History run trace remaining source)
    (fetches : Fetches run candidate source) : ∃ rest, remaining = candidate++rest := by
  induction candidate generalizing remaining source with
  | nil => exact ⟨remaining,rfl⟩
  | cons first later ih =>
    obtain ⟨i,bound,pin,pc⟩ := fetches [] first later rfl
    cases remaining with
    | nil =>
      have returned := history.returned
      exact False.elim (host_not_index run i (by omega) (returned.symm.trans pc))
    | cons actual tail =>
      have position := history.position
      have sameIndex := index_unique run.a.imageBase (sourceIndex run source) i (by omega) (by omega)
        (position.2.2.symm.trans pc)
      have pinHere : codeAt (sourceIndex run source) = some first := by rw [sameIndex]; exact pin
      have same : actual = first := Option.some.inj (position.2.1.symm.trans pinHere)
      subst actual
      have nextFetches : Fetches run later (Word.exec first source) := by
        intro head instruction rest split
        obtain ⟨j,small,actual,position⟩ := fetches (first::head) instruction rest (by rw [split]; rfl)
        exact ⟨j,small,actual,position⟩
      obtain ⟨rest,split⟩ := ih tail (Word.exec first source) history.next nextFetches
      exact ⟨rest,by rw [split]; rfl⟩

#print axioms fetched_prefix
end SDscan.Split.Line.Prior.ByteAt
