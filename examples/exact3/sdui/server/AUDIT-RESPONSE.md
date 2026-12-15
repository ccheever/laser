# SDUI server audit response

This response records the audit checkpoint at e71a64cb1. The later
ownership pass in research.md supersedes the scope and counts below.

Both reviews examined the port at f80f3cf76. Neither reported a
Rust/K answer difference or trap on the unmodified port. Both found
changes to K that the previous check would accept. The checks below
run under ./check.sh unless a separate command is named.

## F1 in both reviews

The case names below omit the test_ss_ prefix in oracle/vectors.txt
and oracle/guards.txt. The Rust harness reharvests the public answers
and requires byte equality with the committed vectors. The corresponding
faults in oracle/mutations.tsv each have to fail their named test.

| Review and fault | Cases and observable result |
|---|---|
| Later N6, comparison precedence | formula_87–89 and 96 check both orders of equality and ordering operators, including the original form-feed and Unicode example. The expected AST distinguishes the two groupings. |
| Later N7, exponent marker | formula_90–92 and 97 check 1E5, 1e5, incomplete 1E and a negative exponent, including the number bits or error text. |
| Later N9, zero sequence | snapshot_7–9 cover a fresh hub with last sequence MAX or zero and the first update with last sequence zero. snapshot_10 repeats the exact epoch 5 and ID 9 boundary. Wrapping subtraction incorrectly permits the first resume. |
| Earlier M1, compressed IPv6 | url_89–91 distinguish seven and eight explicit fields after compression and the valid uncompressed form. They check the URL policy result and K message. |
| Earlier M3, first math failure | rulelimit_12–13 combine a point at 200000 with NaN or finite thickness. The former must report the non-finite float before the range error. |
| Earlier M7, inclusive maximum | rulelimit_14–16 check width 100000 and adjacent f32 values. The exact limit succeeds with the full 22-byte encoding. |

The later review's N1 is also a fixed differential now. formula_93–94
distinguish form feed from vertical tab. For N3, formula_guard_0 calls
ss_enter at depths 16 and 17 and checks the stack pointer. A later
depth check can hide this distinction at the public entry. The other
review mutations already failed in the original suite. The generated
grammar also varies the exponent, comparative operators and IPv6 forms.

The separate ./check.sh seeds sample uses kmutate on each of the 31
implementation files. The changed emphasis branch in ss_preset_hint
survived initially. presetguard_2 and the public style probe now check
that “captio” suggests “caption” for emphasis and has no such suggestion
for padding. The fault is also in the regular suite. oracle/kmutate.tsv
records the per-file sample. oracle/kmutate-review.tsv and
mutation-survivors.tsv preserve the earlier trials and their equivalence
arguments, including ones for the former linear channel directory and the old
fixed-length digest guard.

## F2 in both reviews

The original 40 tests did not call the public expression parser.
oracle/adapter/run.py retains their 57-entry gate and adds separate
public API tests in the disposable checkout. The same tests run against
the original crate and the adapter. The printed results must agree.
Each named test must independently reach its entries in probes.tsv.
In particular, both formula and interpolation must reach ss_parse_formula
and ss_formula_error. The unmodified Rust control must lack every
required observation, including the new probe calls.

Instrumentation runs after each native call. A direct Rust return from
either parser fails that test's trace even when it supplies the right
answer. oracle/grammar.rs also checks the parse and error counters per
generated input. I tested the reviewer's bypass in two scratch copies.
Replacing parse_formula with its Rust answer failed on
`abs(-2012)&&65299` with 25 calls where 26 were expected. Replacing
parse_interp alone failed on `{abs(-2012)&&65299}` with 26 where 27
were expected. Both answers compared equal before the counter check.

The other probe exercises diagram labels, demo payloads,
math and URL refusals, push errors, styles, hints and preview diagnostics.
The new probes are separate from the original test count and replay
claims. Internal K helpers and example transport routines have direct
tests. The public probes do not imply every exported helper ran via Cargo.

## Later F3 and the earlier build interruption

Refreshed codec, digest, ignore, json, number, pull, radix and
toml/reader from base snapshot 006. oracle/snapshot.py compares each
vendored file with published snapshots and fails before compilation if
any file is edited, missing from the latest snapshot or matches only an
older one. Dependency sources and generated tables are checked in.
The K replay needs no Rust source tree. The full comparison locates its
tools, reference tree and output directories via the environment.

The reviewer saw E0463 when another build replaced the release rlib.
The runner isolates release artifacts under CARGO_TARGET_DIR/sdui-server,
uses Cargo's reported artifact paths and disables release LTO for the
standalone links. The original integration tests use a separate target.
The compiler version must match K_PIN before and after the run.
The complete check passed in about 46 minutes on this host. It still
exceeded the earlier review's 15-minute budget. Both K libraries
also built separately from an archive containing no Rust sources.

## Earlier F3 and later F4

* The parser stores pending operators at the back of the output tape.
  ss_fold_chain moves a chain's operands once per bounded precedence
  frame. Successive left-associative operators no longer shift the
  full prefix each time. formula_95 checks mixed operator order.
* Channel names use a compressed binary trie with stable handles, a
  three-word header and five words per handle. Each branch advances to
  another bit. A separate bit distinguishes the end of a name from NUL.
* Manifest rows use in-place heapsort with insertion order as a tie
  breaker for components and field offsets for action signatures.
  A forward pass collapses duplicate keys. typeguard_2 checks equal
  components and replacement by the last nonempty signature.

oracle/scaling.rs checks the complete chain tape, channel insertion,
retrieval and duplicate handles, and reverse-ordered theme keys from
100 to 5,000 entries. oracle/scaling.csv records five-run medians.
Timing is descriptive. The check asserts the outputs at each size.

## Earlier F4 and later F4

ss_url_message and ss_diagram_message construct the error text in K,
including the offending names and edges. Rust retains static storage
for the URL API. url_90 and diagram_5, 22 and 23 reject changes to
the messages. The public probe compares both APIs against Rust.
K now also supplies template error codes and Display. The demo adapter
still converts K-emitted JSON to the public serde_json::Value.

## Scope after the reviews

The four partial rows in coverage.csv still name the missing work.
The updated JSONL path preserves syntax reasons and locations across
rollback. The preview retains the node index and evaluation error.
Fixed syntax cases, generated malformed lines and dry_run_widget
probes at 512, 513 and 600 bytes exercise these changes. Nested patch
paths, some inner causes and suggestions, external serde and callback
surfaces, and the static site build remain open. Five test files have
incomplete observed calls. The workspace has no dependent to run for
rung 3.
