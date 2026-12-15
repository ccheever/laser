# Lean proof emission

The initial slice owns Lean literal escaping, prefix searches over the
embedding, type rendering, record discovery and inactive payload defaults.
The adapter passes UTF-8 byte slices and packed Ty and Shapes values.
K chooses the spelling of each variant and follows the field graph.
Rust still parses and checks the source, visits expressions and assembles
the enclosing program. The components and sharing entry points use those
same operations and remain outside the coverage claim.

The prefix reader returns start and exclusive end pairs. A type row has
five words, the variant, two name offsets and a half-open edge range.
A child offset points to a preceding type row. An enum edge is a name
range. Record definitions have the same header with a field range. Each
field has two variant offsets, two key offsets and a child type offset.
A variant header uses the maximum u32 child offset. The inputs come from
Rust types and the graph is trusted. The K stack for defaults needs four
words per active record. A short loan returns -1. Discard its contents
and retry. The two text readers return -2 for invalid UTF-8 before
publishing any output. Rust callers cannot ordinarily supply those bytes.

Run ./check.sh with the parent environment. The harness extracts the
three CLI tests that invoke the public Lean backend and uses the actual
emitted text to harvest function and record references. It also compares
typed trees and string boundaries against the pinned Rust helpers. To
build K on its own, place the three .lsrk files and ../vendor/base/text.lsrk
together in a scratch directory and build each with --release --lean.
