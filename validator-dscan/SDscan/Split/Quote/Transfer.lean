import SDscan.Split.Quote.TransferTools
import SDscan.Split.Quote.Macro
import SDscan.Split.Quote.SourceFacts

/-! [inferred] Conditional whole-run transfer. The three source invariants
are explicit arguments, not axioms. The frozen QuoteRow remains unproved
until those invariants are derived from canonical source reachability.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — expose all remaining assumptions in a checked reduction.
-/
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem transfer_of_source_facts (run : Run 2) (facts : SourceFacts run)
    (i : Nat) (s t : FragmentV1Machine.State) (future : Future run s)
    (boundary : ContextBoundary run i s t) : Nonempty (FutureResult run s t future) := by
  have solve : ∀ n, ∀ (i : Nat) (s t : FragmentV1Machine.State) (future : Future run s),
      ContextBoundary run i s t → future.code.length = n → Nonempty (FutureResult run s t future) := by
    intro n
    induction n using Nat.strongRecOn with
    | ind n ih =>
      intro i s t future boundary length
      by_cases changed : i = 3669
      · subst i
        have entryFacts := facts.quoteEntry s future.history boundary.sourcePC
        obtain ⟨outcome⟩ := macro_of_entry run s t future boundary entryFacts
        obtain ⟨next,split⟩ := future.consume run s outcome.sourceCode outcome.located
        have less : next.code.length < n := by
          rw [←length]
          exact consumed_shorter _ _ _ split outcome.progress
        obtain ⟨rest⟩ := ih next.code.length less outcome.join _ _ next outcome.boundary rfl
        exact FutureResult.prepend run s t future outcome.sourceCode outcome.targetCode next split outcome.path rest
      · have nonempty := future_nonempty run i s t future boundary
        cases shape : future.code with
        | nil => exact False.elim (nonempty shape)
        | cons instruction tail =>
          have actual := future_head run i s t future boundary instruction tail shape
          subst instruction
          cases tail with
          | nil => exact terminal_result run i s t future boundary changed shape
          | cons second rest =>
            have located := boundary_current_located run i s t future boundary
            obtain ⟨next,split⟩ := future.consume run s [Dead.code i] located
            have nextShape : next.code = second::rest := by
              rw [shape] at split
              exact (List.cons.inj split).2.symm
            have safe := future.safe
            rw [split,Word.safe_append] at safe
            have notHost := next.not_host run _ (by rw [nextShape]; simp)
            have flow := facts.flow s i future.history boundary.bound boundary.sourcePC
            rcases flow with returned | ⟨j,edge,pc⟩
            · exact False.elim (notHost returned)
            · have scope := facts.reads s i future.history boundary.bound boundary.sourcePC
              obtain ⟨decoded,safeTarget,inCode,nextBoundary⟩ := context_step run i j s t boundary changed edge pc safe.1 scope
              have path : TargetPath [Dead.code i] t := ⟨decoded,safeTarget,inCode,by
                intro instruction member
                have actual : instruction = Dead.code i := by simpa using member
                rw [actual]
                exact (source_decode_reserved i boundary.bound).2⟩
              have less : next.code.length < n := by
                rw [←length]
                exact consumed_shorter _ _ _ split (by simp)
              obtain ⟨result⟩ := ih next.code.length less j _ _ next nextBoundary rfl
              exact FutureResult.prepend run s t future [Dead.code i] [Dead.code i] next split path result
  exact solve future.code.length i s t future boundary rfl

theorem quoteRow_of_source_facts (facts : ∀ run : Run 2, SourceFacts run) : QuoteRow := by
  intro run
  obtain ⟨source⟩ := source_path run
  obtain ⟨future⟩ := initial_future run source
  obtain ⟨result⟩ := transfer_of_source_facts run (facts run) 0 _ _ future (initial_context run)
  exact completion_of_future_result run future result

#print axioms transfer_of_source_facts
#print axioms quoteRow_of_source_facts
end SDscan.Split.Quote
