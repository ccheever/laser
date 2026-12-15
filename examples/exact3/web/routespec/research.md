# Route specification study

## What moved

K owns the ordered route and parameter projection, redirect parsing,
guard grouping and hold decisions, query and identity selection, JSON
and browser source, path offsets, URL read analysis and shared href set.
It builds the codec from immutable plan rows at run time. Static script
text from the codec literals, route-url-input.js and route-url-encode.js
lives in runtime.lsrk and enforce.lsrk. The K-only build has no Rust
source dependency.

The web join includes sanitize for script safety and facts for plan
infrastructure. WebSpan imports across modules. The mutable writer and
decoded rows remain private to the join. Vendored base 006 supplies JSON,
text, numbers and their dependencies. The plan operand layout and the
location store and URL helpers are unchanged copies with distinct
filenames. Their upstream files are plan/code/layout.lsrk and
location/{store,url}.lsrk. The check compares their bytes.

Local equivalents of Rust conveniences include the checked row writer
and decimal u32 formatter in rows.lsrk, ordered name deduplication in
names.lsrk, sorted guard grouping in guards.lsrk and explicit stack links,
joins and visited work in flow.lsrk and url_inputs.lsrk. Several searches
scan a table for each row. Neither the worklist allocation nor these
scans have been tuned.

K selects declared rows, parameters, parent links, places, static domains,
validation mode, reuse, bypass and callback order. The earlier adapter
made decisions based on the presence of a Rust object. The new protocol
makes those decisions in K and stores the first completed refusal in
lent byte storage. The external exact_location constructor and the
generic consumer still take Rust values. Each plan owner lends K a
single slot for the checked table. Only K can request a hit, replacement
or bypass. This works without storing an opaque Rust loan in a K record.
The [protocol](README.md#location-protocol) also checks completion order,
retries a short refusal buffer without a second validation, and accounts
for callback visits even when the callback fails.

## Compiler audit

The selected compiler is recorded from K_PIN in evidence. It includes
the changes in updates 2, 4 and 5. No group path appeared in the silent
findings or stale base lists. The lead join rejects duplicate declarations
and the compiler checks the complete join for missing calls. Production
uses no f32 arithmetic, Slice[i64] arguments or exported arenas. Its
two local fixed arrays occupy 4 and 10 bytes. Arenas are invocation-local.
Two dynamic eq_at needles compare equal-sized checked spans. The regression
case uses same-length distinct names, an exact repeat and a longer needle.
No fallback loop is needed with this compiler.

NativeProps takes an unsigned count of pairs. Doubling a count above
2^31-1 would trap before discarding the stack. Rust pops past the bottom
harmlessly. K now checks half the depth before doubling. The private
test compares zero, one, two and the maximal operand, then observes the
next URL read. The maximal case runs only on K because Rust would loop
more than eight billion times.

## Correctness and misses

[The check](oracle/check.py) records the pins, commands, counts and
failures in [evidence.json](evidence.json). On each release target the
joined program had 2,819 Lean approvals and 1,362 residual checks.
Capture hooks serialize inputs and answers around the original private
Rust bodies in a scratch copy. Stock and adapter runs omit those hooks.
The assigned tests are compared byte for byte with their originals.
A negative control returned zero from all 16 K exports in a disposable
binding. It broke the six codec unit tests, the location trace and the
URL diagnostic test. The integrated suites ran with the bindings restored
and the reference modules removed. All ten assigned cases passed. The harness checks the assigned test
names against both the stock run and the capture.

The location trace compares 32 events with unmodified Rust. It combines
valid tables and duplicate routes, observed and ordinary providers, and
supplied and temporary lookups. Each sequence includes a repeated read,
a bypass, and a final read. It compares callback results and call counts
alongside all three visit counters. A separate probe compares 12 admission
results including diagnostic ranges and 12 refusal texts and fixes.
It also checks a one-byte-short buffer for each refusal.

The 251 native observations reduce to 176 distinct packets. The
refreshed corpus retains all 172 prior packets. A plain fallback route
adds a script, two name lists and a feature result. Another 146 split
cases and 14 private refusal/state tests bring the replay total to 336.

The native generators each use seed 1212 and one million inputs.

* The splitter sees random bytes as well as composed paths. Invalid UTF-8
  is compared to Rust's decoder. Valid inputs compare all offsets and
  lengths, including empty components.
* The plan generator composes routes, empty and repeated captures,
  parameter types, identities, enum and redirect lists, status truncation,
  control characters and Unicode. It compares the original from_plan
  result, both name lists and location parameters including offsets.
* The URL generator includes every single instruction byte, truncated
  operands, branches, locals, list callbacks and snapshot modes.
* The link generator composes valid instruction streams and compares the
  sensitivity decision and the returned site with Rust's shared_href.

These are native comparisons on bounded grammars. They do not prove
behavior at arbitrary nesting depths or on every plan shape.
The capture adapter and replay adapter share encoding code, so a common
encoding mistake can escape. Static domain vectors include a projection
of the plan's pages because Rust's domain object is opaque.

An initial comma-delimited representation lost empty and comma-bearing
enum values from explicit specs. Separate enum rows preserve both.
Earlier mutation survivors exposed gaps around unscoped queries,
duplicate redirects, invalid guard targets, enforcement capacity and
sensitive links. Added vectors and private tests exercise those cases.
The wider sweep samples four edits per implementation with seed 1212.
The command rebuilds each changed join from the copied production files
and runs the copied oracle vectors and private tests under Node. All
44 edits were refused. A changed range token in flow.lsrk can be rejected
during parsing. A separate fragment classification fault compiled and
failed a release replay. This sample cannot establish exhaustive coverage.

| Earlier accepted edit | Added observation |
|---|---|
| codec_emit returned true on short spelling scratch | Check the return value and refusal at seven and eight words, then retry with ample space |
| flow dropped a predecessor link | Compare both stack cells after joining two paths |
| flow dropped a branch to the first instruction | Revisit the range start with a changed local |
| guards kept a rule with a missing target | Check selection before and after the target is present |
| runtime omitted the untyped fallback condition | Capture the full Rust script for a plain fallback route |
| url_inputs chose the first node unconditionally | Check a region with no dependent then two matches after an unrelated node |

## Time and memory

[Raw samples](baseline.txt) use six pairs of 120,000 calls over the same
six inputs with alternating first arm. The median elapsed times were
4.20 ms in optimized Rust and 15.05 ms in K, about 3.58 times slower.
Both single-arm processes peaked at 2,228,224 bytes in this run.
RSS includes the executable and allocator. It does not isolate live
per-call storage. An earlier measurement inherited the Python parent's
watermark, so these numbers use the external time utility per process.

Both sides allocate output and sum every offset and length. Rust borrows
valid str and collects a vector of slices. The K binding validates UTF-8
and allocates two zeroed u32 words per possible part. This includes ABI
and allocation costs. Scheduling noise, six samples and the absence of
a separate noise control limit the comparison. No integrated performance
or shipping parity claim follows from it.

## Integration limits

The web library and both assigned integrations have a combined 455
passes, four failures and 117 ignored on both stock and adapted runs.
All four failures need the pinned esbuild executable.
The route-check dependent reports 86 passes, five failures and 21
ignored in both runs. Two publication record checks, one split byte
comparison, a keyboard seed and a route-source line ceiling fail.
After removing thread IDs the failure sections differ only in the
source count, 5,944 lines on stock Rust and 5,549 with the adapter
against a ceiling of 4,353. No fixture, ceiling, ignored test or
dependency check was relaxed. Rung 3 remains blocked. Integration
tests owned by other web groups were outside this run.
