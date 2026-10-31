import SDscan.Split.Quote.SourceCheck1

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — check one bounded literal region in the kernel.
namespace SDscan.Split.Quote
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem source_checked_2 : ∀ j : Fin 8, sourceCheck (16+j.val) = true := by decide +kernel
end SDscan.Split.Quote
