# Static web chunk study

## Ratchets

The primary baseline is ratchets256, 50,000 calls over the same 256 logical
spans in preallocated storage. Alternate order for nine pairs and compare
checksums. Report elapsed ns and live input bytes. Both loops allocate
nothing per call. This excludes Rust-to-column conversion and measures
the K binding. The shared machine and differing layouts preclude a parity
claim. Rust uses u128. K divides the bounded scaled total upwards before
comparison to keep the threshold exact for all u64 denominators.

## Headers and integrity

Base snapshot 006 supplies constant-space SHA-256, canonical base64 decoding,
encoding and UTF-8. K maps the two URL digits and removes padding. Keeping
the validator tied to a decoded length of 32 rejects alternate spellings.
The K origin set is a scan of preceding rows, quadratic for many grants.
Reference tests drive the recording entry points in oracle/vectors.rs.
All three builds compare bytes and refusals, including a one-byte-short
destination before each successful write. The browser does no work here.

## Documents

K holds a temporary lowercase copy per HTML slice and a span arena per
document. Map contents are opaque. The two surrounding slices validate
independently. Publication checks each document in supplied order, then
sorts the output index by filename and replaces prior entries of the same
name. The adapter converts that table to the existing Rust Value type.
No JSON parser or serializer runs in the adapter.

Five early refusal replays ran out of output space writing the first valid
document before they could reach a malformed second one. The replay now
reserves that space and compares the second diagnostic. Native generation
composes tags, quotes, Unicode whitespace, raw text, map ranges, broken UTF-8,
controls, digests and origins. The first million iterations agreed for each
of seven policy paths. Each input is checked at run time, with exact errors.

## Closures

No shared ECMAScript parser and scope graph were available. The local
chunk_js fragment uses a token arena with delimiter links, lexical binding
ranges and byte offsets. The first regular function supplies the session.
The close pass stores reference points once per template, unions writes,
then emits modules in key order. Getter fields compare as rendered text.
The seed from the Rust test invokes three extra analyses with empty bindings.
K checks the resulting six calls separately from the ordinary three.

The fragment covers ASCII identifiers, quoted literals, comments, simple
declarations, parameters, assignments, updates, property and shorthand
references. It lacks general ECMAScript syntax checking, full scope rules,
regular expression literals, interpolation, escaped names, general patterns
and Oxc diagnostics. Some unsupported inputs return -12, others can produce
a different result. It cannot safely replace Oxc for arbitrary modules.
The million generated cases vary names, reads, writes and template bodies in
this fragment. They cannot establish parser equivalence. The Rust suite
keeps chunk_closure.rs unchanged. No closure integration credit is claimed.

## Integration evidence

The Cargo wrapper passes generated bindings as a separate library so
the web crate retains its unsafe-code ban. Rustdoc needs the same flags
through RUSTDOCFLAGS. The first run failed to import chunks there, then
the exact compile-fail doctest passed on rerun. Two nested browser
subprocesses emitted extra summaries. Counting unfiltered top-level
summaries gives 1,036 passing web tests, 47 failing and 250 ignored.
The untouched tree failed all 47 selected names on rerun. The routes
dependent reported the same seven failures with and without the adapter.
See [evidence.json](evidence.json) for the failing names and diagnostic
excerpts. The web-bake dependent passed all seven tests. These controls
do not establish a passing integrated crate.

The first library-only run had one additional failure because a symlink
in TMPDIR was observable. Resolving TMPDIR before invocation repaired it.
The optional session-web run reported 6 library passes and 62 failures,
including missing playwright-core, then 1 pass and 2 failures in conformance.
Its CLI tests launch cargo without the required flags and use a temporary
directory outside this workspace. The run was interrupted at those tests.
The first doctest also lacked the external chunks binding. Use the routes
and web-bake dependents for reproduction.

## Cost and tooling

The nine paired measurements in [baseline.csv](oracle/baseline.csv) have
medians of 13,132,965 ns for Rust and 12,848,027 ns for K per 50,000 calls.
All pairs produced checksum 9,050,000. The prepacked Rust input occupies
4,096 bytes and K uses 2,304 input bytes plus 32 error bytes. Neither
loop needs heap allocation. These are storage sizes, not process RSS.
The measurements preceded the larger modules and shared import change.

The initial mixed source join needed consistent indentation. Sibling imports
now let the base files and shared types keep their own indentation. The
Wasm linker expects the generated laser_ prefix. The test arms differ on
nontermination. A lexer fault caused native binaries to spin even though
Pilot has fuel. The per-site campaign now limits process CPU time and
counts that rejection separately from ordinary failing assertions.

A [repeat with sibling imports](oracle/import-bench.csv) under concurrent
load measured medians of 27,666,620 ns in Rust and 33,361,278 ns in K.
K took about 21% longer on this run. Checksums and input sizes were
unchanged. Both implementations varied substantially between runs.

## Faults

The five implementation files received 226 kmutate seeds in total,
counting each campaign's final sample once. The last API campaign refused
65/66 and policy refused 40/40. Document tests refused 36/40 initially.
Additional malformed row and flag tests caught three more on individual
replay. Lexer tests refused 38/40 including one by CPU limit. Closure
tests refused 33/40 initially. Testing each output capacity, odd helper
tables and malformed error names caught all seven on individual replay.
The four [equivalences](mutation-survivors.tsv) remain documented. The
campaign sampled only 40 sites in each file except chunk_api. The
separate fast check injects eleven changes together and requires failures
in the affected test families. Eight adapter bypasses are also probed.

The web suite and its controls used the same production K bodies assembled
in one file with the shared definitions. The standalone build and replay now
import those definitions from unmodified siblings. This changed build JSON.
The check uses lean_total minus lean_approved to count residuals. The
recorded checks were run in stages. The entire integrated suite has not
been repeated with the new assembly.

## Differential results

The final sibling build approved 621 sites and retained 320 residual
checks. All 310 replay and private checks passed under optimized native,
native ASan/UBSan, Pilot and wasm32. The 299 Rust rows include the
constant tuple. The comparison generators checked one million cases per
entry on seven policy and three closure paths in native code. The seeded
bundle failed 91 comparisons and the probes detected all eight bypasses.
See [evidence.json](evidence.json) for the recorded pins, results and
separate integration controls.
