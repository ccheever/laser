import SDscan.Split.Quote.LoopBlock

/-! [inferred] Close the repeated quote scan by induction on the actual
remaining source trace. Each repeated block consumes 192 scalar words;
terminal hit/refusal outcomes consume a nonempty real source prefix.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — no separate target termination or completion premise.
-/
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

theorem scan_loop (run : Run 2) (s t : FragmentV1Machine.State) (scan : ScanState run s t) :
    Nonempty (ScanOutcome run s t) := by
  have solve : ∀ n, ∀ (s t : FragmentV1Machine.State) (scan : ScanState run s t),
      scan.future.code.length = n → Nonempty (ScanOutcome run s t) := by
    intro n
    induction n using Nat.strongRecOn with
    | ind n ih =>
      intro s t scan length
      rcases scan_block run s t scan with terminal | more
      · exact terminal
      · obtain ⟨step⟩ := more
        have less : step.next.future.code.length < n := by rw [←length]; exact step.decreases run s t scan
        obtain ⟨rest⟩ := ih step.next.future.code.length less step.source step.target step.next rfl
        exact step.compose run s t scan rest
  exact solve scan.future.code.length s t scan rfl

#print axioms scan_loop
end SDscan.Split.Quote
