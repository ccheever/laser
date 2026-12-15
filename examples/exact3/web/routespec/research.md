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

K selects declared rows, parameters, parent links, places, static domains
and lookup transitions. The Rust callback takes a private checked
exact_location::Routes with borrows into the plan and parameter rows.
The adapter still supplies this payload via the dependency's checked
constructor and retains it across cache hits. It also selects the supplied
lookup or the one-shot table and accounts for test-only visits. This
keeps route_locations partial. A K location handle would require changing
the callback consumers outside this group.

## Correctness and misses

[The check](oracle/check.py) records the pins, commands, counts and
failures in [evidence.json](evidence.json). On each release target the
joined program had 2,764 Lean approvals and 1,349 residual checks.
Capture hooks serialize inputs and answers around the original private
Rust bodies in a scratch copy. Stock and adapter runs omit those hooks.
The assigned tests are compared byte for byte with their originals.
A negative control replaces the results of the adapter's K exports in a
disposable binding. All six codec unit tests must be observed separately
on the real library. With zeroes substituted for all 14
exports, all six failed. Restoring the real bindings gave ten passes
including both app suites. A separate post-integration probe compared
12 admission results including diagnostic ranges and 12 refusal texts
and fixes against Rust. It also checked a one-byte-short buffer for
each refusal. All 24 comparisons matched.

The 246 native observations reduce to 172 distinct packets. With 146
split cases and five private refusal/state tests, all 323 pass in native
release, ASan/UBSan, Pilot and wasm32. The extra million splits exercise
arbitrary bytes as well as paths. Invalid UTF-8 is compared to Rust's
decoder. The other million native comparisons compose short bytecode
sequences on one real router plan, with snapshot on and off, branches,
unknown instructions and truncation. These generated inputs run only
on native. They provide no bound on deeper control flow or larger plans.
The capture adapter and replay adapter share encoding code, so a common
encoding mistake can escape. Static domain vectors include a projection
of the plan's pages because Rust's domain object is opaque.

An initial comma-delimited representation lost empty and comma-bearing
enum values from explicit specs. Separate enum rows preserve both.
Earlier mutation survivors exposed gaps around unscoped queries,
duplicate redirects, invalid guard targets, enforcement capacity and
sensitive links. Added vectors and private tests exercise those cases.
The default sweep samples one edit per implementation with seed 1212.
The range change in flow.lsrk can be refused during parsing, so a second
buildable fragment classification fault must also fail a replay.
A small sample cannot establish exhaustive branch coverage.

## Time and memory

[Raw samples](baseline.txt) use six pairs of 120,000 calls over the same
six inputs with alternating first arm. The median elapsed times were
3.77 ms in optimized Rust and 16.34 ms in K, about 4.34 times slower.
Single-arm processes peaked at 2,228,224 and 2,359,296 bytes respectively.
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

The web library and both assigned integrations have four failures on
both stock and adapted runs. All four need the pinned esbuild executable.
The route-check dependent fails two publication record checks, one split
byte comparison, a keyboard seed and a route-source line ceiling on both
runs. After removing thread IDs the failure sections differ only in the source
count, 5,944 lines on stock Rust and 5,549 with the adapter against a
ceiling of 4,353. No fixture, ceiling, ignored
test or dependency check was relaxed. Rung 3 remains blocked. Integration
tests owned by other web groups were outside this run.
