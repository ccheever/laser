# Clipboard port study

The first slice uses Base snapshot 005 checksum.lsrk unchanged. The Rust
harness feeds the shared PNG chunk type and payload pairs, empty input,
the full byte alphabet and seeded inputs through the original CRC function.
The native optimized, sanitizer, Pilot and wasm32 replays match all 21
distinct cases. Changing the polynomial family fails the comparison.
The macOS 27 SDK caused an lld TAPI error during the first native link.
The driver uses the schema lane's installed SDK discovery for macOS 26.

The second slice preserves PNG refusal order, including a bad CRC on stripped
metadata, the length overflow case and the actual four offending bytes. The
schema comparison checks all serialized fields and ordering. K holds the
declaration in ROM. The Base 005 byte helpers and schema wire writer are
vendored unchanged. Door and doubles interface sources are preserved for
reference. The external ModuleDoor and Reducer trait remain Rust callers.

The initial CRC baseline (oracle/baseline.json) returned identical checksums
over 7 pairs. Median elapsed time was 92.64 ms for Rust and 100.08 ms for K.
Both median peak process RSS readings were 2,064 KiB. Pair order changes the
winner. Shared load and whole-process RSS limit interpretation.

The HTML scanner keeps offsets in one private record and canonical tag
identifiers in a 256-entry stack. The caller lends one link workspace,
reused after each attribute. The expansion buffer can be retried. The
plain-text projection is compared with the original reducer's published
text for every HTML case. The 197-case checkpoint includes all shared
fixtures, malformed UTF-8, nesting over the limit, entity extremes, all tag
names and seeded mixtures. It passed in four execution modes and refused
15 mutations. Lean approved 271 sites and retained 184 checks. The first
harness compile rejected an owned chunk type where a borrow was required.

The serial writer specializes the private door to its one real binding, no
competing owner, no predicates and one capability. The only unsupported target
is tvOS. A foreground denial consumes a request id. Short, null and busy calls
do not reach admission. A failed pasteboard write still completes the pending
request. Fourteen target/grant traces, status and pointer probes and two
private checks bring the checkpoint to 231 cases with 20 mutations refused.
The native wrapper can move an opaque Box across the C boundary. JNI still
needs the VM to marshal arrays and throw. The K ABI accepts borrowed slices
with u32 lengths. No test supplies a valid allocation larger than 4 GiB.

The reducer uses typed loans for Rust enum and JSON variants, and K chooses
the input key, validates PNG integers, runs sanitization and selects the
replacement and reply. The initial state is K data. Tracker entries own
expiry and order in K. Rust projects platform Path components and holds
PathBuf handles, preserving the first spelling on equal keys. Replacement,
missing discard, below and at expiry, and repeated destroy are covered.
The 250-case checkpoint passed with 25 named mutations refused.
