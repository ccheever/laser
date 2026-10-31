import SDscan.Split.Quote.Proof

/-! [observed] Audit the delivered closed certificates. The requested
unconditional `Quote.proof` is absent; `proof_of_memory` has explicit premises.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — expose the actual trusted base and remaining theorem inputs.
-/
namespace SDscan.Split.Quote
#print axioms SDscan.Split.Quote.proof_of_memory
#print axioms SDscan.Split.Quote.macro_of_entry
#print axioms SDscan.Split.Quote.MemoryPremises.quote_limit
#print axioms SDscan.Split.Quote.Trim.trim_result
#print axioms SDscan.Split.Quote.ReadSites.quote_read
#print axioms SDscan.Split.Quote.source_writes_common
#print axioms SDscan.Split.Quote.Baseline.initial_run
#print axioms SDscan.Split.Quote.safe_shape_need_not_protect_homes
#print axioms SDscan.Split.Quote.permitted_read_need_not_be_common
#print axioms SDscan.Split.Quote.padding_guard_insufficient
end SDscan.Split.Quote
