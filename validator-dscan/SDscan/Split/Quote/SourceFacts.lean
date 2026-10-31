import SDscan.Split.Quote.EntryFacts
import SDscan.Split.Quote.HeapMemory
import SDscan.Split.Quote.Dead

/-! [inferred] Source-only contextual obligations for complete execution
transfer. These declarations expose the remaining invariant work and add no
axiom or target-execution premise to the frozen row.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — separate actual source provenance from the simulation.
-/
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false

def SourceReadInvariant (run : Run 2) : Prop := ∀ state i,
  SourceReachable run state → i < 4359 →
  state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i) →
  ∀ event ∈ Lower.accesses (Dead.code i) state.machine, event.load = true →
    ∀ byte, byte < event.bytes → commonByte run.a (event.addr+BitVec.ofNat 64 byte)

def SourceFlowInvariant (run : Run 2) : Prop := ∀ state i,
  SourceReachable run state → i < 4359 →
  state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i) →
  (Word.exec (Dead.code i) state).machine.pc = run.target.entry.machine.x 30 ∨
    ∃ next, next ∈ Dead.next i ∧ (Word.exec (Dead.code i) state).machine.pc =
      run.a.imageBase+BitVec.ofNat 64 (4*next)

structure SourceFacts (run : Run 2) : Prop where
  reads : SourceReadInvariant run
  flow : SourceFlowInvariant run
  quoteEntry : QuoteEntryInvariant run

end SDscan.Split.Quote
