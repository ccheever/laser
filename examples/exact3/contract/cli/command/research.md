# Command group experiment for LLP 0042

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Compiler, Interop
**Author:** Codex
**Date:** 2026-12-15

## Scope and decision rule

[observed] The command group owns eight paths in the CLI plan. The
assignment counts newline characters. The incoming ledger included
one extra empty segment per file. Use the assigned 2,640 lines.

[inferred] Use the Rust options test and generated argv as the primary
section workload. Measure alternating pairs of optimized runs including
ABI costs with already materialized argument storage, and a Rust repeat
as noise control. Report paired medians, uncertainty and memory. Require
a clear win on both the section and the integrated command before
adoption. A missing integration or an inconclusive interval retains Rust.

[observed] Relevant current studies are LLP 0041#parallel-handoff and
LLP 0041.004#conversions. The frozen group interface uses u32 for indices,
u64 for totals. LLP 0037#can-the-writer-describe-its-result motivates
checking output bytes and counts independently. No new syntax proposed.
The lane brief excludes reviewers and remote commands. Astra 6.3, Fable
and Neon seats remain open. All assessments here are the author's.

## Build options

[observed] The original five options tests supply the first five
vectors. Extraction appends an observer to an unchanged build module
in scratch. An initial extraction included a dangling doc comment
("this doc comment doesn't document anything"). Ending at the warning
helper's closing brace fixed the oracle. The 65 differential cases
and a short-loan and malformed-input test passed all three arms and
Wasm. A seeded million additional native comparisons accepted 101,307
and refused the remainder. The parser allocates no heap and publishes
only after validating all constraints. It borrows text.lsrk from base
007 for validation. Repeated byte ranges are less concise than the Rust
iterator but leave no stored references to argv.

[observed] [Raw samples](oracle/options/bench.txt) include 15 triples
of 130,000 calls. Rust's result occupies 104 bytes and the K caller
reserves 32 output bytes. K also needs the flat argv. Both inputs were
already packed. Rust string validity is given and K checks UTF-8.
This is a loss on the section, with no evidence of integrated parity.
Retain shipping Rust. No language change proposed.

[observed] Median paired K/Rust time was 11.16× (range 2.61–31.69×).
The Rust repeat median was 672,167 ns vs 674,292 ns for the first arm.
The first audit reported "40 seeded, 39 refused, 0 timed out, 1 SURVIVED"
for cli_arg_end with < changed to <=. A direct empty and unterminated
slice check raised the total to 67 cases and refused all 40 changes.

## Verify

[observed] The pinned contract binary invokes the harness as its Cargo
program. The harness observes cwd and argv, including repeated flags
and values identical to the selected file. A harness build initially
failed with E0283 at ExitCode::from(...parse()). The child now parses
a u8. Paths under scratch are normalized to /sdk and mycargo in the
transcript. The original command unit supplies the fallback invocation.
K replays canonicalization, marker and process requests, stderr/stdout,
signal fallback, saturation and short loans. The 73 initial replays pass
native, sanitizers, Pilot and Wasm. A separate million-case generated
run compares the verbatim Rust parsing prefix up to canonicalization.
It selects 59,324 paths. The generated arm captures output macros and
does not perform I/O.

[inferred] Replaying up to three completions avoids a retained OS handle
or interior view. It also repeats the UTF-8 scan and reparses flags.
A typed value for history would remove packing, but no language change
is indicated. K requires a 40-byte ticket buffer, up to 120 bytes of
history, an output loan and borrowed path bytes. No timing parity claimed.

[observed] The first verify mutation sample refused 37 of 40. The
unchecked boundaries were meta length, maximum errno and maximum result
length. Splitting out the length comparison allowed testing 2^32-1
without allocating 4 GiB. The next sample missed an extra separator in
the error for a trailing slash. Empty-root and slash-root regressions
and a non-Unicode display check brought the total to 76 replays and
40 of 40 refusals. Raw bytes are preserved except for display.

## TypeScript build results

[observed] The three driver payloads in build_refusals and generated
cases exercise the original decode_hex, verify_ibc_header and the
selection expression of build. K and Rust agreed on 24 fixed cases
and 1,000,000 generated arrays (214,485 accepted). Two further tests
cover short storage and sidecar order. An unchanged-copy kmutate
control timed out after 180 seconds before seeding. The same host
timed out running rustc, cargo and Laser version probes.

[inferred] Keep the base 007 codec, fields and number modules unchanged.
Reject plus explicitly before base_unhex because Rust decodes each nibble
with to_digit. The extra scan is a cost to measure. No language change
suggested. K borrows a half-input output loan and error storage. The initial Rust
adapter deserialized Result<Vec<String>,Value>, chose the executable,
selected plan sources and operated the child. The update 7 results
below supersede that division of work.

## Dispatch, reporting and producer boundaries

[observed] Rust supplies the verb ordering and handler parsing prefixes.
The command oracle stops before the first filesystem or compiler call.
For check, two early exits inside the I/O branches are modeled explicitly.
The oracle compares the selected verb and action on one million generated
argument lists. The initial observer's local println macro suppressed its
summary ("ValueError: not enough values to unpack"). Qualifying the
observer's output with std restored the count. The check compares each
distinct terminal message with the unmodified binary. The committed K
constants are independent of Rust at build time. The parser passed
188 fixed replays and usage passed 31. All four targets agreed.

[observed] The generated lists split into 247,897 jobs, 40,583 helps,
704,278 usage errors, 7,200 structured build failures and 42 conflicting
check modes. Argument offsets within non-build jobs need more comparison
before a consumer can rely on them. K reserves ten words for job output
and three words of temporary positional indices. The local scanner retains
the first three indices and returns usage on overflow. Every Rust handler
with unbounded arguments either passes through or consumes them as flags.

[observed] Four report vectors take the two revisions of the first
build_warnings case with and without errors-only. The output of the
original Rust binary supplies the component diagnostic objects and the
full expected array. This checks framing, filtering and order only.
The build controller separately checks 14 request traces and one
storage/refusal test. A request carries 40 bytes and each replayed
receipt 40 bytes. The completion fixtures supply producer results.
K has no live driver, snapshot, gallery or editor result on this branch.
The adapter replaces only command-owned slices. It leaves other handlers
intact, including their repeated parsing of accepted arguments. Their
time is an integrated cost. No language change proposed. Static message
data is verbose but removes runtime reformatting of constant strings.

[observed] The initial stock integration control exited 101 on six
targets, including "fatal runtime error: stack overflow, aborting"
within it. Running each stack_depth test by exact name isolated the abort
to deep_whens_fit_a_small_stack. The suite now runs every such probe
separately, then every other case in the original binaries.

## Unix driver path and command joins

[observed] The Unix path experiment calls the original driver function
in a single-threaded Rust test program with controlled OS variables.
The first replay gave "92/100 passed". Empty XDG_CACHE_HOME is present
and produces a relative exact/ts-tools directory. Only the explicit
tool override filters out an empty value. Adding a file at the relative
destination and tracking presence independently of byte length gave
100/100 matches, including short and exact destination sizes. The K
candidate is a raw Unix path. The path probe still belongs to the host.
The initial adapter used Rust for discovery until update 7.
There is no benchmark for this isolated helper. No syntax change proposed.

[observed] A separate native join passes the actual selected tail to
cli_vocab_run, linked with the vocabulary group's ordered sources.
Help, ordinary names, JSON, an unknown name and multiple names match
the shipping program's stdout, stderr and exit. The seven ABI controls
link the same command libraries. One changed wrapper at a time returns
a default value before invoking K. Each change failed its observable
assertion, and the unchanged control passed. This shows the probes
observe the calls. It cannot establish full producer coverage.

[observed] The first build trace sample had 34 refusals and six
survivors. Checking ticket modes at each step and missing declarations
killed all six. The dispatch sample had 37 refusals and three survivors.
The new exact eight-word preflight, check input and preview overlay
checks killed them. A separate TS sample exposed an unchecked bound
in the tests for a missing declaration. Give that branch exactly the
four required IDs. The size helper tests overflow without a 4 GiB loan.

[observed] The suite parser initially found 1,912 of 1,913 lines in
the remaining it binary. Rust appends " - should panic" to a test name.
Accept that annotation while still requiring the printed totals to
match every named case. The stock target failures include
"33856893 instructions exceed 33762858" and a Table refusal for
"regions.container". Their names and raw exit statuses belong in the
evidence. The K overlay cannot establish integrated equivalence or speed
while the baseline is red and producer bodies remain in Rust.

## Integrated timing plan

[planned] After the suite comparison, time a new process executing
build --json (no input). It exercises the command selection and
structured failure and needs no external producer. Check exact status
and both output streams first. Compare matched optimized Rust and
the experimental overlay, then Cargo's optimized command as the
shipping-source control. Alternate ordering over 15 pairs and repeat
Rust to estimate noise. Record child peak RSS and elapsed time per call.
Process startup, root discovery, linking and ABI marshalling belong to
this measurement. A slower section or unresolved end-to-end timing
leaves the original in place.

[observed] The [15 paired launches](oracle/integrated.txt) all returned
exit 2 with identical output on both streams. Matched Rust, overlay,
Cargo Rust and repeat Rust medians were 14.61, 17.57, 15.96 and
16.14 ms. Per-pair overlay/Rust median was 1.011, range 0.684–2.878.
Order statistics four and twelve span 0.781–1.495. Relative to Cargo
the median was 1.089, range 0.386–3.423. The repeat Rust/Rust median
was 1.014, range 0.398–1.570. Startup noise obscures the difference.
Median child peak RSS in bytes from Darwin wait4 was 3,948,544,
3,506,176, 3,817,472 and 3,948,544 respectively. RSS includes process
and framework pages and cannot isolate K allocation. Both matched
binaries use rustc -O and abort on panic with the same release libraries.
The Cargo control uses the shipping sources with release LTO disabled,
as in the harness. K's section comparison includes argument validation
on materialized byte loans. Investigate repeated scans and packing
before trying to optimize whole-command timing. Keep every validation
at the external boundary. No speed or memory adoption claim.

[observed] Isolating all 15 stack tests produced 2,275 successes, 116
failures, two ignored tests and one abort in each contract suite.
All 19 exact-agent-mcp tests passed both times. No result changed.
The dependent uses the Rust library. Its passes do not establish K
runtime coverage of the CLI. The 12 assigned test results include one
early return when the native TypeScript tool pack is absent.
The four test files remain outside the replay count.

[observed] The final run of all seven modules passed 510 cases on each
target. Direct Lean verification approved 252 sites with 146 residuals.
The samples rejected 276 of 280 changes with zero timeouts. Three TS
version formatter changes and one path store have the same observable
result. See [the equivalence ledger](mutation-survivors.tsv). All other
seeded mutations were refused. The samples are bounded and do not prove
that every possible mutation would be rejected.

## Update 7 ownership pass

[observed] The unedited check on 3214567e regenerated 510 native and
510 Wasm passes with the same 252 approvals and 146 residual checks.
It retained the pinned samples. Both suites reproduced the recorded
failures and 19 dependent passes. A fresh scratch copy took over
twenty minutes under filesystem contention. The suite itself exercises
the K overlay only in the command binary.

[observed] main.rs now receives an accepted route from a 20-byte
CliCommandRoute record in K. A precondition on the internal selector
allows one short-loan check at the ABI. The first compile caught an
unqualified input after migrating the record (LSR0102). All 189
fixed routing cases passed on four targets. The temporary 30,000-row
run checked effective operands, including option values that look
like flags. Eight process comparisons checked the real adapter.
K also selects the stream and status of help and usage. Rust still
owns producer results and their formatting. No language change proposed.
Keep the prior performance comparison historical until remeasurement.

[observed] A dispatch mutation accepted --editor on check by applying
the symbols parser to every command. The new cross-verb case observes
Rust's refusal. Adding it last preserves the unchanged usage sample.

[observed] build.rs now uses the K controller in live compilation,
including the local declaration probe, named widget requests, optional
target admission, TS invocation and publication. The Rust Options
parser and struct are absent from the adapted binary. Its borrowed
view names a byte loan and ten words. Each callback appends one
40-byte receipt. The controller reconstructs its state, including
the parsed inputs, on each call. Repeated scans cost time but avoid
retaining references or a cleanup obligation across calls. All 20
workflow tests and eight light CLI comparisons passed. The typed
operand view replaced one redundant checked access, changing direct
approval counts from 42/58 to 41/57, with 16 residuals in both.
The producer's rich advice and failure paths still need their K owner.
No syntax change proposed.

## TypeScript wire data on update 7

[observed] The accepted payload moves through K in the live process.
Use the immutable plan shared stdlib and records to identify host sources.
The driver lends contiguous names with end offsets plus the original
source indices on module and fetch rows. K checks the range, searches
by name and preserves multiplicity for unblocked names. The search costs
O(sources × excluded rows), the same nested scan as the Rust lookups.
Base 007 supplies JSON quoting, unquoting, radix and pull helpers.
Rust no longer creates a serde_json::Value for the request or a
Vec<String> for a successful reply. It performs canonicalization, file
probing, spawn, pipe I/O and waiting. A returned Err object or malformed
wire value still uses the original Serde diagnostic path. The response
adapter fails if that path finds a valid success rejected by K.

[observed] The initial request and reply runs passed 6 and 58 cases
respectively, followed by 25,000 comparisons each. The reply grammar
includes escaped tags, split surrogates, embedded NULs, malformed
strings, truncations and trailing bytes. The request uses a doubling
byte loan capped at u32::MAX. The reply's byte loan equals the input
length, with three u32 end offsets. A source table needs four bytes per
end and four per excluded index plus the spelling bytes. Crossing the
single-slice ABI limit remains unproven. No timing parity claimed and
no new language change proposed.

[observed] The first consumer control changed the last digit of a byte
to its existing value and therefore failed to distinguish the two
processes. Changing the final digit from b to c exposed the result.
The probes compile the installed command in scratch and alter exactly
one entry per process after K returns. A second mode passes the argv
to the original Cargo binary after that K call. This must lose the
altered result and reproduce the original status, streams and bytecode.
Separate early-return builds replace each wrapper with a default return.

[observed] The request sweep left one equivalent comparison. A quoted
string always has at least two bytes. The first reply sweep found two
missing malformed delimiters. Truncation alone did not expose the
wrong opening or closing character. Rust now supplies both bad cases.
The reduced reply run passed all 60 fixed tests and 25,000 generated
cases after that change.

## Differential findings on update 7

[observed] The first full generated dispatch comparison stopped at
`["build", "--stdin-as", "", ""]`. K returned input offset 12 and
overlay offset 11. The observer expected 11 twice. Two empty Rust
Strings shared a dangling pointer. The observer used pointer identity
to find a borrowed argument. Reserving a byte for each empty argument
preserves its value and makes each identity unique. An explicit check
now precedes generated dispatch. The 30,000-case rerun passed. No
change to the K implementation or fixed replay was needed.

[observed] The driver and edits probes in repro/ now use the merged
producers. Disk and overlay compilation are pending at stages 10
and 11, respectively. The edits revision changes between bobcat and
hstack. The diagnostic input remains supplied. The probes establish
neither a compiler result nor an end-to-end check report. The seven
entries completed on optimized native, sanitizer and Pilot.

[observed] The [second parser sample](oracle/options/update7.txt)
on 3214567e has 15 alternating pairs of 130,000 calls, with medians
of 818,167 ns Rust and 11,770,583 ns K. Median K/Rust was 11.17×,
range 4.06–21.14×. Rust repeat/first was 1.03×, range 0.30–3.72×.
The 32-byte output loan and 104-byte Rust result exclude input storage.
The flat argv is prepared outside the measured region. ABI entry and
validation still cost time in every K iteration. No evidence supports
replacing the shipping parser.

## Integrated timing after the ownership changes

[observed] The [raw paired samples](oracle/after-steer.txt) cover
15 rounds of four launches per workload. The arms were matched rustc
-O, the CLI overlay at the same settings, Cargo release from the
command check and a repeat of matched Rust. Alternate which of the
first two runs first. Check status, stdout, stderr and all artifacts
after every launch. Use the same input path and remove generated
outputs before the next invocation. Startup, I/O and child waits are
timed. Fixture setup and reading the outputs back are outside the
timer. RSS comes from wait4 on the CLI process, in macOS bytes. It
does not sum concurrent memory across the process tree.

| Workload | Matched Rust ms | Overlay ms | Cargo ms | Repeat ms | Overlay / matched | Overlay / Cargo | Repeat / matched |
|---|---:|---:|---:|---:|---|---|---|
| Usage | 130.68 | 809.43 | 162.27 | 173.80 | 0.775 (0.037–130.021) | 1.923 (0.056–31.282) | 0.572 (0.010–172.218) |
| Warning build | 115.39 | 102.79 | 173.79 | 141.97 | 0.788 (0.070–40.825) | 0.935 (0.034–37.238) | 0.802 (0.109–65.700) |
| TS fixture | 407.95 | 366.49 | 372.56 | 339.28 | 0.827 (0.220–2.640) | 1.055 (0.231–4.024) | 0.951 (0.400–2.252) |

| Median peak RSS | Matched Rust | Overlay | Cargo | Repeat |
|---|---:|---:|---:|---:|
| Usage | 3,948,544 | 3,588,096 | 3,817,472 | 3,948,544 |
| Warning build | 11,599,872 | 11,812,864 | 11,616,256 | 11,616,256 |
| TS fixture | 12,861,440 | 12,910,592 | 12,877,824 | 12,910,592 |

[observed] Each time is a median. The ratios are medians of pairs,
with their full range. Launch delays distort both, to the point of
reversing their directions on usage. The warning input comes from
build_warnings. The TS input uses the web app fixture and a Python
child supplying a fixed valid reply. It covers the request, response
and publication costs without measuring the real native tool pack.
The Cargo arm uses the lane's release build with LTO disabled. Shipping
workspace LTO settings, native TS work and Windows remain unmeasured.

[inferred] Retain Rust. A repeat launch under this load can exceed
the difference between implementations by orders of magnitude.
Measure again with a stable host after producer integration. Then
profile the command as a whole, checking the repeated argument scans,
byte copies when adapting the plan and the cost of rebuilding state
from the completion history. The evidence does not isolate a bottleneck
yet. No change to the language is proposed.

[observed] After merging 9103dc16d5 the first vocabulary stage stopped
with AssertionError at the comparison in stage.py line 13. The merged
syntax/members/idioms.lsrk adds cs_argument_overflows. The vocabulary
copy did not have that entry. The command join now stages the latest
base snapshot and the current syntax and lower modules in scratch,
checks the copies and calls the vocabulary owner's prepare function.
The unchanged five stock comparisons passed. No producer file changed.

[observed] The full comparison on the revised join passed 577 cases
per target and six seeded million-case comparisons. The reply run
accepted 340,179 successful arrays. The corrected dispatch observer
agreed in all 1,000,000 cases. All 40 sampled reply mutations were
rejected in the fast stage. In total 355 of 360 were rejected and the
remaining five have documented equivalences. The live CLI rejected
all 11 omissions and all 11 stock substitutions. The four adapted
sources timed in the development copy matched the final installed
sources byte for byte. The unchanged named suite failures, incomplete
producer integrations and early native-tool return preclude adoption.
