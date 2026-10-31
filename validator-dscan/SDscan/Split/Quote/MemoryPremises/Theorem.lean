import SDscan.Split.Quote.MemoryPremises.Callbacks

/-! [inferred] The complete quote row now follows from just two explicit
source public-memory invariants. The entire numeric end bound is derived.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — do not disguise remaining provenance obligations as a closed row.
-/
namespace SDscan.Split.Quote.MemoryPremises
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

theorem source_flow (run : Run 2) (stores : Stores run) : SourceFlowInvariant run :=
  source_flow_of_returns run (source_returns_of_stores run
    (protected_link_stores run (quote_store_protected run (FramePointer.source_quote_stores run
      (RootEnd.base_stores run (base_stores run stores))))))

theorem quoteRow_of_memory (reads : ∀ run : Run 2, Reads run) (stores : ∀ run : Run 2, Stores run) : QuoteRow := by
  apply RootEnd.quoteRow_of_public_and_trim reads (fun run => base_stores run (stores run))
  intro run
  exact Trim.trim_result run (source_flow run (stores run)) (length_stores run (stores run)) (trim_stores run (stores run))

theorem quote_limit (run : Run 2) (stores : Stores run) : QuoteLimitInvariant run := by
  have base := base_stores run stores
  have frame := RootEnd.base_stores run base
  have quote := FramePointer.source_quote_stores run frame
  have links := protected_link_stores run (quote_store_protected run quote)
  have trimmed := Trim.trim_result run (source_flow run stores) (length_stores run stores) (trim_stores run stores)
  have root := RootEnd.root_limit run links (RootEnd.root_stores run base) trimmed
  exact source_quote_limit_of_root run (source_flow run stores) (quote_store_end run quote) root

#print axioms quoteRow_of_memory
#print axioms quote_limit
end SDscan.Split.Quote.MemoryPremises
