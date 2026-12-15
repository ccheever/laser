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
