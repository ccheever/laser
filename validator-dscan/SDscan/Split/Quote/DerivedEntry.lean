import SDscan.Split.Quote.SourceHomeMonitor
import SDscan.Split.Quote.SourceInit
import SDscan.Split.Quote.Transfer

/-! [inferred] All quote-entry facts except the numeric trimmed-end bound
follow from actual descriptor stores, call origins and protected home bytes.
The three remaining source invariants are explicit conditional arguments.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — isolate the exact residual premises of the whole-row proof.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

def QuoteLimitInvariant (run : Run 2) : Prop := ∀ state,
  SourceReachable run state → state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*3669) →
    (state.machine.x 9).toNat ≤ run.a.n

theorem source_quote_pointer_all (run : Run 2) (stores : ProtectedStoreInvariant run) (state : FragmentV1Machine.State)
    (reached : SourceReachable run state) (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*3669)) :
    sourcePointer state.machine = run.a.source := by
  have initialized := source_quote_initialized run (protected_link_stores run stores) state reached pc
  have known := (source_home_state run stores state reached).homes 0x47c8 (by simp [sourceHomes]) initialized
  unfold sourcePointer
  rw [reached.frame run state]
  exact known

theorem source_entry_of_limit (run : Run 2) (stores : ProtectedStoreInvariant run) (limit : QuoteLimitInvariant run) :
    QuoteEntryInvariant run := by
  intro state reached pc
  have links := protected_link_stores run stores
  have flow := source_flow_of_returns run (source_returns_of_stores run links)
  exact ⟨source_quote_pointer_all run stores state reached pc,limit state reached pc,
    open_quote_of_flow run flow state reached pc,source_quote_saved run links state reached pc⟩

theorem quoteRow_of_source_invariants (reads : ∀ run : Run 2, IndirectReadInvariant run)
    (stores : ∀ run : Run 2, ProtectedStoreInvariant run) (limits : ∀ run : Run 2, QuoteLimitInvariant run) : QuoteRow := by
  apply quoteRow_of_source_facts
  intro run
  exact ⟨source_reads_of_indirect run (reads run),
    source_flow_of_returns run (source_returns_of_stores run (protected_link_stores run (stores run))),
    source_entry_of_limit run (stores run) (limits run)⟩

#print axioms source_quote_pointer_all
#print axioms quoteRow_of_source_invariants
end SDscan.Split.Quote
