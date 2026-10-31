import SDscan.Split.Bridge.SliceX1.Access
import SDscan.Split.Quote.ContextBoundary
import SDscan.Split.Quote.Future
import SDscan.Split.Quote.TargetPath

/-! [inferred] Quote's ordinary boundary step with its complete target
footprint, inherited from the supplied source step.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — attach execution and footprint evidence to the same singleton path.
-/
namespace SDscan.Split.Bridge.SliceX1
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false

theorem ordinary : ∀ (run : Run 2) (slots : List Nat), GoodSlots slots →
    ∀ (i j : Nat) (s t : FragmentV1Machine.State) (future : Quote.Future run s),
      Quote.ContextBoundary run i s t → i ≠ 3669 → j ∈ Quote.Dead.next i →
      (Word.exec (Quote.Dead.code i) s).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*j) →
      Word.Safe [Quote.Dead.code i] s →
      (∀ event ∈ Lower.accesses (Quote.Dead.code i) s.machine, event.load = true →
        ∀ byte, byte < event.bytes → Quote.commonByte run.a (event.addr+BitVec.ofNat 64 byte)) →
      Footprint run.a slots (Quote.Dead.code i) s →
      Quote.TargetPath [Quote.Dead.code i] t ∧
        PolicyPath (Footprint run.a slots) [Quote.Dead.code i] t ∧
        Quote.ContextBoundary run j (Word.exec (Quote.Dead.code i) s) (Word.exec (Quote.Dead.code i) t) := by
  intro run slots _good i j s t _future boundary different next pc safe scope source
  obtain ⟨decoded,targetSafe,inCode,successor⟩ :=
    Quote.context_step run i j s t boundary different next pc safe scope
  refine ⟨⟨decoded,targetSafe,inCode,?_⟩,?_,successor⟩
  · intro instruction member
    have equal : instruction = Quote.Dead.code i := by simpa using member
    rw [equal]
    exact (Quote.source_decode_reserved i boundary.bound).2
  · exact ⟨ordinary_footprint run.a slots i boundary.bound s t boundary.registers source,trivial⟩

end SDscan.Split.Bridge.SliceX1
