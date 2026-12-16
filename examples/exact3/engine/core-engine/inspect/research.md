# Inspection port study

The first slice takes the unchanged Place and Display implementation directly
from development/mod.rs. Twenty cases exercise empty and non-ASCII names,
zero, both coordinates at u32::MAX and seeded inputs. A private test checks
that a refusal leaves the destination alone. The colon mutation failed.
The fixed 22-byte suffix lets K check capacity before publishing any byte.
The formatter uses base 007 text and radix unchanged. The initial result
does not exercise the containing engine.

## Baseline

[Raw samples](baseline.txt) compare optimized formatting of the same
twenty places with a fresh String per call. Each of eight paired
batches formats 100,000 values and produces 2,630,000 bytes. Order
alternates. The Rust median was 19,574,946 ns and the K median was
17,223,906 ns including allocation, ABI crossing and String conversion.
Combined peak RSS was 10,752 KiB on Linux. Shared-machine noise is
large and the process measurement cannot attribute memory to either
implementation. The samples predate the final table and compilation
providers. Neither participates in formatting.

## Canonical boundary

Synthetic readers expose the original canonical.rs to finite lengths, all
stamp combinations, native and portable configurations and IEEE payloads.
A session double records the exact option projection as its byte, and
contributes a nonzero work delta. This isolates framing from the session
algorithm. The outer K writer checks capacity before writing. It copies a
borrowed session image into the result, incurring an extra copy in the ABI.
The descriptor's u32 work count cannot represent the quadratic seed in
general. The ABI uses u64 throughout.

## Source projection

Use the newest base pull reader, Unicode and radix data. The joined
program includes only the string operations from base JSON so it can
share snapshot's key_quote and avoid duplicate providers. Decimal parsing
and Shortest use exact-num. A declaration lookup scans the immutable
declarations JSON, so repeated queries cost more than Rust's map. No
serde decoder runs in the adapter. The host supplies source bytes and canonicalizes the requested
directory. K compares Unix path components without resolving symlinks. K counts byte columns after validating the whole file.

The original Rust bodies ran in a separate optimized executable for
the parser comparison. The first Cargo selector could not target
serde_json on its own. The first direct rustc link lost a transitive
library because the harness retained just one path per crate. The
corrected command takes every library directory from Cargo's JSON.
One million generated inputs per operation agreed. Private capacity
and UTF-8 cases complement the real app captures.

## Runtime loans

History uses a sorted prefix of u64 turns and CeInspectEntry rows.
Insertion shifts the suffix and eviction compacts both prefixes. A
reusable one-based grant keeps each payload in place. The first span
stores the optional refusal, followed by target, handler and old values.
K validates the requested patch and computes the required byte length
before changing retained cells. It preserves empty strings, masks only
matched old values and returns the grants to release. Rust provides
backing capacity and materializes an owned Detail for the borrowed public
API. The native ABI cannot return that reference from a variable-length
record. See repro/borrow.lsrk and the lead notes.

The path pool keeps raw spelling and component equality separate.
An existing path still succeeds at exact capacity. std::fs::read is a
host operation. K checks the complete file's UTF-8 before determining a
byte column. The mount visitor accepts an ordered child loan per reader
request. The K cursor tracks stale keys, filtering, ancestry and work.
The portable test driver invokes the original generic visitor over a
generated reader as well as running the three application captures.

The exclusion operation borrows CeActiveRegion from shared/views and
ce_instruction from the lead's plan provider. oracle/providers.py selects
the same definitions for the isolated build. The first pass validates
each bytecode body. A malformed tail discards all reads from that body.
A second pass follows the explicit derive stack with a seen set and the
owner or caller's lexical depth. Each live frame holds a sorted set of
name ranks. Shared names across the three plan tables resolve to a
single rank. The first inactive arm stops the traversal. Rust still
lends resolved component arguments, plan strings and the snapshot rows.

## Integrated inputs and suppliers

The source of the three development tests is copied verbatim into a
scratch integration target except for imports and observations. Each
case yields four checkpoints. The 96 canonical observations cover eight
option sets at each point. The adapter records arguments separately.
The original app's bytes, opaque entries, violations, work and order must
match before replay. The 12 successful declaration lookups and three
typed details compare in the Rust driver, as do the three schema digests. The ordinary Rust library
suite runs the original tests without the additional instrumentation.
Real UI events run through the native adapter. Only the captured
boundary inputs run under Pilot, sanitizer and WebAssembly. There is
no claim of a standalone K engine executing these apps.

The parser harness reuses the original private functions, the native
event match and the generated scene schema. The 203 cases include all
40 event discriminants. A separate deterministic million-iteration
native comparison exercises keys, declarations, UTF-8 positions and
two Unix path operations in every iteration. Synthetic canonical
vectors also cover the exact_native branch. The engine is built in
the portable development configuration.

Vendored base 007 supplies text, radix, pull parsing and hashing. Support
contains the string parts of the same JSON source, snapshot's identical
quote helper and two cursor helpers from Contract locations. The latter
are cli_loc_copy and cli_loc_raw, selected from encode and declarations
to avoid importing the unrelated encoder. A single ABI shim exposes
the private node count. The updated Contract table also uses the exact
CliDevelopmentLocation and CliDevelopmentTable declarations and the
supplier's shared/development operations. Only the arena helpers lose
public visibility in the flattened source. The check regenerates this
excerpt for comparison. The original table and digest modules validate
XST, reject bad envelopes, retain offset order and resolve extents.
The scratch Contract overlay uses the supplier's existing typed mirror.
No supplier file in its own group is edited. Plan observation supplies
value encoding and schema calculation. Exact-num supplies decimal parsing
and rendering. These imports also eliminate a duplicate implementation
of JSON quoting in the production graph.

## Faults and weak evidence

The seven earlier sweeps at 3214567e rejected 267 of 277 faults.
[The pin ledger](oracle/mutation-pins.tsv) records the source digest,
compiler and measured totals. Their K source and replay vectors did
not change. [The raw reports](oracle/mutations/) distinguish these from
the new files. Each sweep builds its affected tests on WebAssembly.
The targeted checks in check.sh require failed K tests and reject a
compiler or link error as evidence of detection.

Initial survivors exposed short raw epoch buffers, inconsistent closed
session data, the optional maximum node ID, unrelated declaration fields,
row address width, a missing leading slash and strict prefix ordering.
New inputs or private tests cover those distinctions. Two assembly
errors also stopped the driver. Including ce_inspect_eq twice gave
LSR0102. A comparison used to seed path ordering appeared three times
after adding the providers. The reduced join now includes the helper
once and targets the unique duplicate branch.

The main scaling risks are rescanning declarations, copying a plan
fragment and moving a contiguous suffix on insertion. Subject reads
use binary search followed by a shift for each new string. The operation
can be quadratic, unlike the reference balanced tree. Retained callback
and component-map lifetimes still require the provider work in NOTES.
No platform math function is substituted. Float fields travel as bits.

One intermediate development sweep reported 40 refusals, including
some runs much shorter than a successful build. Repeating in a fresh
scratch directory with just the affected providers and tests showed
38 refusals. The two additional survivors are recorded in the ledger.
The last complete sweep supplies the counts above.

## Untouched baseline

At compiler 3214567e and Exact3 fa6a2bcc the joined inspection source
has 1,174 Lean approvals and 702 residual sites per target. The optimized
native, sanitizer, Pilot and WebAssembly runs passed 405 tests each.
All 13 targeted mutants produced a failed K test. The regenerated Rust
vectors and typed observations agreed. The adapter failed each of 25
independent per-entry skip controls, then passed again with all entries
enabled. This covers calls actually exercised in the three apps.
For example it proves runtime use of the table validator and lookup,
observation encoder and schema, history index, compiler selection and
canonical projection. It does not show that every constructor and edit
mode runs in a real app. The combined engine including all landed groups
also passed laser check with zero diagnostics.

The earlier separate K-only invocation with a nonexistent RUST_TREE replayed
the same 405 tests per arm and rejected all 13 targeted mutants. It
used the committed sources and vectors. The scratch mirror compiled
with the state-schema feature. Cargo warned that the engine's original
optional exact-plan-observe dependency was unused after replacement.

## Integration limits

The complete engine development command exits 101 before running the
contract target. Stock and adapted builds both emit

```text
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
  |
1 | exact_core_plan::Links {
  | ^^^^^^^^^^^^^^^^^^^^^^ missing `clipboard`
```

Running the library and every other integration target together passed
254 tests with six ignored, including all three original development
cases and all 14 Lean-reference tests. The dependent
exact-engine-origin-development passed five tests. Those totals do not
establish rung 3 while contract is blocked.

The additional exact-session-verify exact_state target passed 15 of
16 tests. The one failure is
closed_statics_and_thread_local_inventory_covers_five_crates at
session/verify/tests/exact_state.rs:433. The test and the referenced
file match the pin byte for byte.

```text
unlisted non-test statics in 5-crate runtime:
engine/core-link/src/development.rs:14: unlisted static `ACCOUNT_SOURCES`
```

The check preserves both failure outputs in evidence.json and exits
nonzero. No fixture, inventory or original assertion was relaxed.
