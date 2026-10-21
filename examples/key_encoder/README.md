# Conditional key encoder oracle

[inferred] This unverified systems-profile example implements LLP 0001.002
§17.2's conditional item 25. Tags order Null, Bool, Int, String. Integers use
big-endian two's-complement bytes with the high sign bit flipped. UTF-8 strings
escape zero as `00 FF` and terminate with `00 00`. Atoms concatenate to encode
tuples. Decode refuses malformed tags, truncated integers, invalid booleans,
unterminated/invalid escapes, and invalid UTF-8.

[observed] `tests.lsr` contains hand-written expected bytes for signed extrema,
-1, 0, 1, empty strings, embedded zeros, prefixes, and Unicode; roundtrip,
ordering, tuple-prefix, and malformed-input assertions. These are independent
of compiler output. They have not run: the parser/checker/evaluator are stubs.
The current prelude does not declare a view `len` method; implementation must
supply its builtin view operation or reject this conditional example clearly.

[observed] No Rust test claims this Laser program passes. After integration:
`laser test examples/key_encoder`; conditional support must not displace the
subscription slice.
