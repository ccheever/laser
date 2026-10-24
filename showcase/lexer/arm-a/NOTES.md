# Arm (a) adaptations

[observed] Source: [`ladder/02-lexer/rust/src/lib.rs`](../../../ladder/02-lexer/rust/src/lib.rs).
The line loop, identifier/vendor scanning, decimal grammar, explicit template
frames, bracket reset, indentation attributes, and refusal recovery remain
in [`src/lib.rs`](src/lib.rs). Adaptations:

- [observed] The entry is the shared unsafe `LexFn`; tokens become packed span
  records in caller memory, and errors become numeric refusal records.
  `token` adds the physical-line byte offset to the ladder's local columns.
- [observed] String scanning validates escapes without constructing values.
  Templates retain the original explicit-frame algorithm, using unused token
  records as scratch. The punctuation lookup returns the fixed kind codes.
- [observed] Number scanning calls `lexer_common::number_overflows` only for
  exponent-bearing literals. Floating-point conversion, string values, error
  messages and lexical JSON exist only in `lexer_common::project`.
- [observed] Two bounded local arrays replace indentation/recovery vectors;
  only initialized prefixes are accessed. The bounds and template scratch
  argument are in [`CONTRACT.md`](../CONTRACT.md#arm-a-stack-storage).
- [observed] Output writes stop after the first refusal. Local first-token
  kinds, scanned-token count and last virtual token preserve the ladder's
  state transitions independently of discarded output. Refused `LexOut.ntok`
  is zero. Recovery consumes through LF (including CRLF), returning that
  endpoint on refusal 20, as the contract requires.
- [observed] The binary delegates to `harness_main("a", lex)`. No owned token
  payloads, message formatting, JSON or heap allocation occur in `lex`;
  [`tests/allocation.rs`](tests/allocation.rs) observes allocator calls on
  representative successful, nested and refused inputs.

[inferred] This is the ordinary scalar baseline; the storage adaptations
follow the shared contract and do not claim a performance improvement or a
machine-code proof.

[observed] Build and test with `RUSTFLAGS="-C target-cpu=native" cargo
build --release --manifest-path showcase/lexer/arm-a/Cargo.toml` (replace
`build` with `test` to run its tests). This also compiles the path dependency
`lexer_common` for the native CPU; Cargo release uses `-C opt-level=3`.
Source: the lane's build/test commands and `../bench/README.md`.
