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
references. The STEER pass added nested template interpolation, simple
regular-expression contexts, function-scoped var, compound writes, rest
parameters and destructuring patterns. A slash after an operator exposed
a conflict between the regex scanner and /=. Keeping the assignment token
in that case fixed the lexer position test. The binder now accepts a
destructured arrow parameter that previously returned -12. A new Rust
vector checks that exact input and a malformed pattern still fails.
General ECMAScript syntax checking, complete scope rules, escaped names,
regex disambiguation and Oxc diagnostics remain incomplete. Some unsupported inputs return -12, others can produce
a different result. It cannot safely replace Oxc for arbitrary modules.
The million generated cases vary names, reads, writes and template bodies in
this fragment. They cannot establish parser equivalence. The Rust suite
keeps chunk_closure.rs unchanged. No closure integration credit is claimed.

## Earlier integration controls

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

## Earlier faults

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

## STEER audit

The integration checkout and the check environment already used update 4.
The silent-findings list had no group hit. A scan of group sources with
types and the three base modules found 223 top-level declarations, no
duplicates and no unresolved web or base calls. Production contains no
float arithmetic, signed 64-bit slices, exported arenas or large stack
arrays. The largest group-local fixed buffer is 44 bytes. The two policy
comparisons and the token spelling comparison now use base_compare with
checked spans. The replay covers equal, unequal and short windows.
All vendor files match the newest published snapshot, 006. Harness
scripts parse as Python 3.9. Only this group lists the four coverage rows.

Rust reads the prefix and suffix of an import map independently. Changing
one shared range check to two bounds checks lets them overlap. The end
check comes after parsing the prefix, so a comment error there wins over
an out-of-bounds suffix. A missing file now reaches K as a tag. An earlier
diagnostic wins over a later missing file. The adapter reproduces the
panic class for an invalid range or a missing key reached by the original.
The native generator compares five panic/error-order probes with Rust
and varies both map cuts and digest validity.

The [reproducer](repro/escaped.lsrk) uses the escaped spelling of n and
then increments n. The [Rust control](repro/reference.rs) resolves both
to the same binding. K returns -12. The three K comparisons fail. The
direct consumers of Oxc and the module loader span 77 of 183 source
lines. These are lines 8–18, 22–41, 48–78 and 169–183 in the reference.
The whole closure module stays in Rust for integration.

The group module alone verifies with 379 approved and 275 residual sites
on both native64 and wasm32. These are counts from laser verify on the
group root, excluding the sibling imports. The earlier group root alone
had 367 approved of 586. The extra parser paths and index guards added
68 sites, of which 12 additional sites are approved and 56 retain their
checks. The build figures in evidence.json also include the sibling
modules. No check was disabled.

The [STEER repeat](oracle/steer-bench.csv) measured medians of 52,201,065 ns
in Rust and 47,991,414 ns in K with all checksums equal to 9,050,000.
As in the earlier runs, the order alternates and both sides use prepacked
inputs. The variability and concurrent machine load make a performance
conclusion premature.

The aggregate runner originally stopped mutation collection at the
equivalent ratchet edit. A small isolated check confirmed that kmutate
returns 1 when even one change survives. The harness now discards the
old per-file TSV before each run, checks tool status against the fresh
rows, rejects any unexplained survivors and records the passed stages
before requesting the campaign result. Each mutant receives the Rust
replay family that exercises its module. The checked native probe builds
with Lean and forced runtime checks and calls the generated ABI for
each fixture. A timeout also rejects a mutant. The clean and combined
fault checks still exercise all three laser test arms.

## Additional group assembly

Using the web lead's join.build with embed, chunks, facts, images, styles
and modes gave 1,798 approvals and 1,040 residuals on each target.
The 264,782-byte Wasm module passed 189 embed calls. The ten-group,
nine-group and eight-group failures are in [NOTES.md](NOTES.md).
These wider assembly probes are separate from check.sh.

The first STEER integration with the sibling assembly passed 1,037 web
tests including the previously separate doctest. The 47 failures and
250 ignored tests were unchanged. The set of failures matched the
original Rust reruns exactly. All seven chunk tests and all seven bake
tests passed. The routes result was 84 passed, seven failed and 21
ignored. Those seven failures matched the original control too.
Cargo ran every suite even though the mutation worker later propagated
the equivalent-edit exit status when the driver collected its result.

The new JS sample initially left eleven changes undetected. Exact slash
and compound token spans, arrow scope ends and parameter refusals caught
all eleven in a fresh campaign. The current unmodified test inputs are
recorded in 316 Rust rows, including the constant tuple, and the original
source ceiling is checked separately.

## Final differential rerun

The corrected aggregate run reproduced 316 Rust rows and passed 331
tests on native O3, ASan/UBSan, Pilot and wasm32 without exhausting fuel.
The release build including the sibling modules approved 633 sites and
retained 376 runtime checks. The Wasm binary was 92,946 bytes. The eleven
simultaneous mutations caused 102 failing tests. All eight early-return
bypasses disagreed with the Rust oracle. The native generators matched
one million ratchet calls, seven million policy calls and three million
closure calls. Closure results apply only to the supported fragment.

The aggregate mutation pass rejected 65 of 66 ratchet seeds and all 40
each in closure, documents, JS and policy, for 225 of 226 total. The
tool reported zero timeouts. The remaining ratchet expression is
equivalent because both the scaled byte count and denominator constant
are multiples of 25. The other three entries in mutation-survivors.tsv
describe earlier samples. Line numbers for the lexer were updated after
its extension.

## Integration refresh

During the Cargo rerun the integration merge at 74a884c05 changed the
lead's join script. No group K, shared types or Rust sources changed.
The aggregate evidence records the two-group assembly it actually ran
before that merge. [The latest join report](oracle/joined.json) records
the new script's pair and seven-group checks. The new pair verifies
1,100 sites and retains 736. The wider build approves 5,012 and retains
2,546. Each native and Wasm export table contains the 13 chunk functions.
The 34-group assembly still fails in other groups as documented in NOTES.

## Final integration result

The corrected aggregate command completed all stages and exited 1. Its
88 unfiltered web summaries include the passing doctest. The result was
1,037 passed, 47 failed and 250 ignored with all seven chunk tests passing.
The bake dependent passed seven tests. Routes passed 84, failed seven
and ignored 21. A set comparison of the final failures with the earlier
unmodified Rust logs found no additions or omissions for either package.
The original web control selected only those 47 names. Its exact invocation
and the route control are preserved in the earlier evidence at 54f13b643.
The current [evidence](evidence.json) contains the freshly measured results,
including each failing name and diagnostic excerpt. The group remains at
rung 2. The repository checks passed, including 22 budget tests.
