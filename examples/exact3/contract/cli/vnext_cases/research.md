# Fixture replay findings

The first six LLP 1259 tests called compile 20 times. The original
contract library returned the plans and diagnostics in the vector file.
Each input independently went through the contract-syntax scanner in K.
All five fields of each token matched under native optimization, forced
checks with sanitizers and Pilot. A separate refusal case covers missing
storage, malformed text and bad expectations. No compiler result is
credited to this lexical comparison.

Source order follows the syntax owner's shared declarations, grammar
table, text helpers and raw scanner, then scan.lsrk and the vector tests.
The owners' K files under vendor are unchanged. Base snapshot 007
supplies UTF-8 validation and digit classification via sibling imports.
The syntax fragments use two-space indentation and private record types,
so they share a module. The generated Rust bindings stay in scratch.

## Runner observations and repairs

The K view helper accepts the runner's ordered IDs and returns the first
one, preserving the entire unsigned range. A missing lookup is distinct.
The text helper receives the property on the selected node followed by
its direct children's properties. The kernel still supplies that list.
K distinguishes absent and empty text, validates UTF-8 and copies the
selected bytes into a borrowed destination. The capture includes 53 text
reads, ten view lookups and four supplemental unavailable-source results.
A separate K check varies range order, destination size and invalid fields.

The test copy recorded eight individual passes from six check-and-fix
calls. Each pass begins with a new Rust report, including its exact
revision, applicability and byte ranges. The local K stand-in in
repairs.lsrk selects machine edits, verifies the original SHA-256
revision using base 007, applies ordered single-file replacements and
returns a count and the new length. It rejects malformed or overlapping
ranges and never publishes the scratch buffer on failure. The actual
files are written by the Rust oracle. Sorting, deduplication, multi-file
transactions, suggestion synthesis and the decision to recheck still
belong to edits. The caller checks every recorded output and reports the
two-step repair separately. The check for a short prefix initially let
an off-by-one mutation pass. An exact-fit empty insertion now detects it.
