import SDscan.Split.Line.Conditional
import SDscan.Split.Line.ScopedStores

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — only actual source memory footprints remain in this conditional whole-row theorem.
namespace SDscan.Split.Line

theorem proof_of_memory_provenance
    (memory : ∀ (run : Run 3) (trace : SourceTrace run), MemoryProvenance run trace) : LineRow :=
  proof_of_source_provenance (fun run trace => memory_source_provenance run trace (memory run trace))

#print axioms proof_of_memory_provenance
end SDscan.Split.Line
