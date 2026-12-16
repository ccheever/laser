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
