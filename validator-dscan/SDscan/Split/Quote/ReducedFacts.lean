import SDscan.Split.Quote.OriginFacts
import SDscan.Split.Quote.Transfer

/-! [inferred] Reduce the remaining whole-run premises to dynamic source
provenance. Static direct-frame reads, immediate control flow and the quote
flag are already checked. These arguments are not asserted universally.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — state the exact remaining source-only invariants.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

structure QuoteHomes (run : Run 2) (state : FragmentV1Machine.State) : Prop where
  source : sourcePointer state.machine = run.a.source
  limit : (state.machine.x 9).toNat ≤ run.a.n
  savedReturn : state.machine.mem.readLE (state.machine.x 6+0x49f0) 8 =
    run.a.imageBase+BitVec.ofNat 64 (4*738)

def QuoteHomesInvariant (run : Run 2) : Prop := ∀ state,
  SourceReachable run state → state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*3669) → QuoteHomes run state

theorem source_facts_of_reduced (run : Run 2) (reads : IndirectReadInvariant run)
    (returns : ReturnOriginInvariant run) (homes : QuoteHomesInvariant run) : SourceFacts run := by
  have flow := source_flow_of_returns run returns
  refine ⟨source_reads_of_indirect run reads,flow,?_⟩
  intro state reached pc
  have data := homes state reached pc
  exact ⟨data.source,data.limit,open_quote_of_flow run flow state reached pc,data.savedReturn⟩

theorem quoteRow_of_reduced (reads : ∀ run : Run 2, IndirectReadInvariant run)
    (returns : ∀ run : Run 2, ReturnOriginInvariant run) (homes : ∀ run : Run 2, QuoteHomesInvariant run) : QuoteRow :=
  quoteRow_of_source_facts (fun run => source_facts_of_reduced run (reads run) (returns run) (homes run))

#print axioms quoteRow_of_reduced
end SDscan.Split.Quote
