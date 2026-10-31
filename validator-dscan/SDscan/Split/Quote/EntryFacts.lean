import SDscan.Split.Quote.Future
import SDscan.Split.Quote.Scalar

/-! [inferred] The remaining quote-entry facts are source-only assertions
about actual canonical prefixes. They are named here to expose the exact
contextual obligations; this file does not assert their universal truth.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — distinguish required source provenance from target execution properties.
-/
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false

structure QuoteEntryFacts (run : Run 2) (state : FragmentV1Machine.State) : Prop where
  source : sourcePointer state.machine = run.a.source
  limit : (state.machine.x 9).toNat ≤ run.a.n
  openQuote : state.machine.x 21 = 0#64
  savedReturn : state.machine.mem.readLE (state.machine.x 6+0x49f0) 8 =
    run.a.imageBase+BitVec.ofNat 64 (4*738)

def QuoteEntryInvariant (run : Run 2) : Prop := ∀ state,
  SourceReachable run state → state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*3669) →
    QuoteEntryFacts run state

end SDscan.Split.Quote
