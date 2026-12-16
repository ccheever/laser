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

The evidence records the compiler that ran (`laser --version`, checked
against `K_PIN`) and `rustc --version` from the run. This repair ran
under 3214567e (update 7). No group path appears in the silent findings
or stale base lists. Every vendored base file equals snapshot 007 byte
for byte, and the check fails otherwise. The lead join rejects duplicate
declarations, and the compiler checks the complete join for missing
calls. Production uses no f32 arithmetic, no `Slice[i64]` arguments and
no exported arenas. Its two local fixed arrays occupy 4 and 10 bytes.
Arenas are local to one invocation. Two dynamic `eq_at` needles compare
checked spans of equal length.

NativeProps takes an unsigned count of pairs. Doubling a count above
2^31-1 would trap before discarding the stack. Rust pops past the bottom
harmlessly. K checks half the depth before doubling.

## Correctness and misses

[The check](oracle/check.py) records the pins, commands, counts and
failures in [evidence.json](evidence.json). Capture hooks around the
original private Rust bodies serialize inputs and answers in a scratch
copy of the tree. The stock and adapter runs omit those hooks. The
assigned tests are compared byte for byte with their originals.

The audit of 2026-12-15 refuted the earlier claim. [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md)
takes each finding in turn. What changed in the evidence:

* **Vectors.** The corpus grew from 176 Rust packets, 146 splits and 14
  private tests (336 replays) to every captured Rust observation, kept
  as data-driven tests (see the README). It now includes fixed prefixes
  of each million-input generator, 3,395 typed URL access chains,
  admit and reject decisions, guard scripts over every reached list up
  to length four, and plan shapes the fixtures did not reach. Each byte
  answer is also checked at seven smaller capacities, which must refuse.
* **Generated comparisons.** One million each for splitting, plan
  conversion, URL bytecode, shared hrefs and `emit_codec` with `emit_js`,
  plus 136,136 typed access chains at both snapshot values.
* **Mutation gate.** Every fault kmutate can seed in every
  implementation file, not four per file. See the table in
  [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md#mutation-gate) and the reasons in
  [mutation-survivors.tsv](mutation-survivors.tsv).
* **Skip controls.** In the per-path skip test every adapter entry must
  call each K export it names and must depend on the export's answer.

Two defects were found and fixed during the repair besides the audit's:
the guard hold slot (Rust's `binary_search` over an unsorted reached
list), and a mutation harness that counted its own failures as
refusals. Both are described in AUDIT-RESPONSE.md.

Limits of the evidence. The generators are bounded grammars: they do
not reach arbitrary nesting depths or every plan shape. The capture
adapter and the replay share the packet encoding, so an encoding
mistake common to both can escape; the per-path skip test and the stock
comparisons of rung 3 check the adapter separately. Static domain
vectors include a projection of the plan's pages because Rust's domain
object is opaque. Survivors recorded as equivalent are argued, not
proved: each line in mutation-survivors.tsv gives the argument.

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
