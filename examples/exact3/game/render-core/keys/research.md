# Shader key ownership

## Inherited experiment at 03cc742837

This section preserves the lead’s initial findings. Later sections report
the current implementation. The historical measurements and mutation
receipts can be read at that revision.

The wire format sorts names as UTF-8 and selection words as u32. The
pair 1 and 256 catches a bytewise word comparison. Each row's fixed
overhead is 48 bytes. Successful decode returns the first remaining
byte. The host materializes the public BTreeMap only after the K
prefix check, so an invalid row cannot publish a partial map. Rust still
owns the map, lookup and the builder's conflicting provenance logic.

The 337 vectors include 189 byte-range token checks against the original
Rust lexer and 44 namespace outcomes with and without the deliberate
scope error. The first release-mode oracle could not call assemble_seeded
(E0599). The differential now builds Rust under the pinned dev profile.
The timing still uses release. A for loop ending at slots*4 failed the
Lean cutpoint check. A typed local for the same bound fixed both packing
and reading. The Wasm check also caught a replay loop with a dynamic
end expression after all three native arms agreed.

The K assembler borrows the text and output and retains no heap state.
The input-independent prelude occupies 4,720 bytes. Scope rewriting
uses an eight-byte span and one flag per token, plus output storage.
The two passes copy only into a buffer large enough to hold the answer.
Searching the declaration flags for every word is quadratic in token
count. Profile long declarations before adopting that tradeoff. The
small fixed pack uses 32 bytes per slot plus a four-byte step mask.
The current Rust adapter copies input floats to preserve raw bits.

The no-reviewer and no-remote lane instructions leave Astra 6.3,
Fable and Neon open. No independent confirmation is claimed.

Each of 24 directed mutations failed by output. The generated audit
tried 237 mutations, rejected 232 and left five equivalent changes.
The constant prelude has zero eligible sites. The reasons appear in
mutation-survivors.tsv. Use kmutate with --root . and the command
`python3 oracle/mutate.py keys WORK` from the crate root. WORK is
the absolute path reported by a smoke run.

In 21 paired timings after three warmups, 3,000 assemblies alternating
ordinary and timed modules produced identical checksums in each arm.
K took 42.78% less time than shipping Rust (95% bootstrap interval
42.43 to 43.07% less) but 245.04% more than Rust given the same
prebuilt string (239.59 to 246.54% more). The control reserves output
capacity and copies strings with known UTF-8. K calls the generated
binding twice to query length and then fill a zeroed Vec. The adapter
also validates the UTF-8 it receives. Profile those costs before
considering adoption. The initial results are in oracle/paired.csv at that revision.

The release generator uses seed 849153312. It checked one million
tables, of which 380,634 decoded and 619,366 failed. It checked one
million token streams, namespace expansions, assemblies and pairs of
hashes as well. The process keeps 4,096 static snippet strings because
the public constructor accepts only static source. The earlier overlay
passed the original hourly baked test with a separate archive that
omitted both text units. The fixture checked the link map, scanned
objects and the executable, and matched the production selections.
The two profiles still need Rust macros at downstream call sites.

## Direct validator inputs

A per-test call trace distinguished the four track tests that use
Shader::assemble from the three that inspect literal typing or call
Naga directly. The generated differential now includes the exact
typed and untyped constant definitions and TRACK_WGSL. It compares
assembly bytes and every token range with Rust for all three. The
unmodified tests still check the evaluator result. This provides
no evidence of a K implementation of Naga.

## Lookup checkpoint

The new lookup compares the UTF-8 name first, then each selection word
as a u32. Twelve selection queries use the linked Rust key result,
including words 1 and 256, the empty name, prefix misses and the last
Unicode row. The public Rust map still supplies the ABI input. Re-encoding
it at each lookup adds linear work. Avoid this when preparing a batch.

The initial assembly baseline on 3214567e repeated the same 21 pairs
(oracle/paired.csv at e1ae874726). K took 41.12% less time than shipping Rust and
179.87% more than the flat control. A separate run of the three-arm
benchmark executable reached 2,244,608 bytes maximum resident size
under /usr/bin/time -l. That includes startup and all arms. It cannot
establish allocation parity.

Editing check.sh during the first live differential caused the shell to read a partial line after all 25 faults failed (line 11, p.py: command not found). Repeat from the saved script.

## Builder checkpoint

K merges two sorted streams and keeps the first registration bytes in
a parallel length-prefixed string stream. A conflict compares all 40
payload bytes, emits a counted refusal and keeps the existing pair.
The next image includes all nonconflicting inserts even on a failed
merge. The seven three-operation traces compare table bytes and every
diagnostic byte. They exercise a digest-only difference, a changed key,
empty tables, duplicate registrations, a zero word and u32::MAX.
The adapter carries one opaque image between calls. Sizing and filling
each perform the merge. This is linear per call and can be quadratic
across many inserts. K drops all three intermediate arenas at return.

The decimal writer is local because the lead's provider selection includes
gd_copy and gd_put but excludes the base digit writer. It emits only u32
selection words. Rust still formats the remaining key refusals.

## Snippet checkpoint

rc_scope now allocates Arena[u64] token pairs and Arena[u8] marks,
borrows both for rewriting and returns just one span on shadowing.
Pilot, optimized, forced checks and Wasm agreed on the 44 scope outcomes
including the exact identifier in the original panic. The constructor
consumes ordered reflected names and blend tags. Sixteen constructor
vectors compare both creation modes, digest, count and refusal class.
The host reflects T::shape(), retains static references, materializes
Rust result containers and raises panics from K decisions. Rust's release
game profile checks integer overflow, including the 33rd mask bit.

The first builder sweep accepted eight faults including an unconditional
publication and missing UTF-8 validation. Added short output sentinels,
malformed provenance and a sweep of bounded diagnostic arenas.

## Prepared transactions

Each Rust slot lends one immutable result. K stages successful keys,
joins failures in slot order, discovers the optional pixel entry and
writes RcPreparedKeys only on success. Commit revalidates owner, slots,
offsets and length before publishing any key. The host translates the
result into the live renderer fields. Eight preparations using the
original producer from key_refusals exercise no producers, successful
installs, optional clear, missing and wrong keys. Thirteen additional
diagnostics compare all bytes including stale text and non-ASCII names.
The 22 native and Wasm tests matched. K prepares at most a u32 byte
image. The public facade and the session outside this group still
need the Rust map between calls.


## Shared declarations and provider boundaries

The updated K uses RcShaderSnippet, RcPreparedKeys, RcRow and
RcShaderKeys from the frozen schema. Imports refer to types.lsrk and
the lead strips them only in the scratch join. This leaves the digest,
binary codec, UTF-8 and manifest functions in their existing provider
order. The lead's base text file matched snapshot 007 byte for byte.
The new code uses no private copies of the directory or layout graph
examples. Their reserve-before-publication discipline also works for
these much smaller linear tables.

The slot snapshot and static metadata use generated record bindings.
A large read-only RcPreparedKeys arrives by reference, unlike a small
numeric record that can arrive by value. The first joined compile
failed at keyed.rs:115 with E0308, expected &RcPreparedKeys, found
RcPreparedKeys. The corrected adapter borrows the snapshot. Two early
development runs that edited a running shell script ended in shell
errors after the differential (line 11, p.py command not found and
line 13, syntax error near unexpected token right parenthesis).
Those runs do not count as passing checks.

The mutation sweep found two missing scope contexts and a token at
offset zero. Additional Rust cases include an ordinary builtin call,
a nested declaration in a structure and an early use of effect.
The scanner is deliberately exercised outside well-formed WGSL. Naga
remains a test dependency. Other additions exercise names that resemble
pixel-clear, a word-list prefix containing zero, invalid query counts,
truncated images and a mismatched prepared payload length. The independent
edge replay checks an empty field name, a missing second length, malformed
diagnostic queries and an eight-byte diagnostic arena. That final test
rebuilds the same writer with a bounded arena in the test module only.

## Timing and memory

Use 3,000 plain and timed assemblies alternately, one fixed producer
string, rotating arm order and three warmups. The statistic is the
median of 21 paired percentage changes, using the group runner's
10,000 bootstrap resamples. Compare with optimized shipping Rust and
a Rust control with a prebuilt prelude. Each sample must have checksum
236869. Raw values are in oracle/paired.csv. In this shared-machine
run K took 47.12% less time than shipping Rust (95% interval 46.96%
to 89.46% less), and 219.37% more time than flat Rust (207.26% to
225.47% more). Some Rust samples took tens of milliseconds, so this
is a noisy baseline. Do not infer a shipping advantage.

Each arm was then run in a separate process. Peak resident size was
2,228,224 bytes for shipping Rust, 2,113,536 for K and 2,129,920 for
flat Rust (oracle/memory.csv). The same executable includes startup
and binding costs. It constructs the base string in all three modes.
These measurements do not isolate allocations or measure the integrated
renderer. K assembly borrows output and allocates no heap. The host
queries the size, allocates the exact result and checks UTF-8. For the
builder, two passes plus a fresh table for each insertion can become
quadratic. Measure repeated inserts and lookups before adoption.
