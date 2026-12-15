# Edit study

The first slice compares role IDs with the declaration locations returned
by the stock lookup for eleven case, prefix and missing-name probes.
The packet holds one system flag per length-prefixed spelling. ASCII
comparison avoids allocation of temporary lowercase strings. The first
slice does not test ambiguous or duplicate declarations.

The group uses the lead's joined grammar for the ABI and shared private
helpers. The shared names in types.lsrk appear once. The port keeps
byte offsets and row IDs at u32 and uses u64 for byte totals, following
LLP 0041.004. No external serialization or floating-point math is needed
to look up a role.

Five 600,000-lookup samples in baseline.json include the generated ABI
and conversion back to an owned spelling on both sides. The K table
and Rust role vector are prepared outside the loop. K took 7.51 to
8.24 ms with 1.99 to 2.02 MB peak process RSS. This excludes packing
and whole-document costs. The first benchmark build inherited the
library's ban on generated unsafe bindings. The benchmark harness
isolates that restriction to the stock library.

The document arena preserves original physical indices and keeps a
separate sibling link for conditional lines. A new row never moves an
existing source offset. Restore generation compares whole physical
lines from each end without crossing the common prefix. Duplicate
condition keys and long axis lists use open addressing. Lean verified
the helpers in isolation from the eventual entry. Differential and
integrated evidence is still needed for those operations.
