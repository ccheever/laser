# Porting the build-time Ibex entry points

## Coverage and ownership

The pin contains one source file with one inline test. The headline test
line count in the brief excludes that test. The Rust test remains the
oracle and the adapter includes its original bytes following `#[cfg(test)]`.

All six public items have K counterparts. The source is partial. The
external compiler d0d501f in Cargo.lock has 41,582 lines under its own src
including tests, before Oxc and ibex-bc. No corresponding K implementation
was available. Its grammar, semantic analysis, cross-module resolution,
lowering and bytecode verification account for most of the work of a
successful call. A Rust call to it behind a K option builder would leave
the important work outside K.

The K implementation owns the following work.

* The admission pass uses the published js/admit lexer and policy.
  `prelude.lsrk` is a local port of the missing js/prelude
  `check_forbidden_globals`. It selects app origin, grants clock, timers and
  crypto, scans findings in order and maps the first matching symbol or
  malformed syntax report to a fault. K checks source before range before
  local names. Byte delimiters also establish the UTF-8 cut points.
* The source owner lends the identical immutable string across calls.
  `JicBundle` is two checked offsets. The Rust adapter keeps the lifetime
  and the private constructor. Raw ABI users must preserve that invariant.
  Locals and graph names are ordered length-prefixed byte strings. The
  adapter presents those sequences, supplies storage, translates tagged
  results and drops all scratch after the call. It retries short buffers.
* K chooses JS versus TS, namespace and graph flags, the two function
  limits, first-match resolution, module metadata, name copying, debug
  escaping, diagnostic prefixes and bytecode format. The graph adapter
  retrieves the selected row. Only a single reachable entry is lowered.
  A missing entry includes both the outer compiler name and the inner
  resolver name. A missing import later in a graph needs the full resolver.
* No Rust body implements emission in the final adapter. K parses a
  restricted grammar, selects instruction sequences and constructs a
  compact IBC v2 file. Fixed instruction runs implement the standard Ibex
  graph prelude, dependency and namespace helpers, and binding operations.
  The emitter inserts and relocates atoms, interns strings, finds substring
  and suffix overlaps, prevents cycles, orders chains, packs shape and
  exception directories, writes integer-width instructions and assigns
  function offsets, frame sizes, captures and line deltas. These runs are
  coupled to this Ibex revision. A format change requires a new comparison.

`vendor` holds base snapshot 007 text, js/api and plan records, js/admit
sources, num records and writer, and kernel/style debug and debug_data,
copied without editing. The join order is explicit in oracle/join.py.
A local `ks_append` connects the style debug writer to num_bytes without
pulling in the style renderer. No generated Rust data enters the K build.

## Limits

Status 6 requests lowering. If lowering also returns 6 the adapter reports
`outside the K compiler fragment`. That diagnostic differs from the
reference. No general JS or TS parser, JSX transform, import traversal,
arbitrary scope or closure analysis, optimizer, wide packing or independent
verifier is provided. The two syntax/link error vectors supply the inner
compiler message to test only the outer error formatting. A graph success
vector tests resolution against the corresponding single-module output.
The native adapter probe additionally compares the resulting graph bytes.

The scanner accepts exact token and spacing patterns. It handles empty
sources and exports, one unsigned decimal constant up to 2147483647,
direct or local with an export clause, and selected named single-argument
functions. The functions include length with a small multiplier, an
optional conditional loop, a single captured digit incremented by a digit,
a length sum, string interpolation with an uppercase call and a one-field
object with a template value. The ASCII scanner rejects many valid inputs.
There is a 4 MiB source limit for lowering, 254-byte ASCII filename limit,
210-byte export limit, 2048-byte destination requirement, small literal
and identifier restrictions and single-byte source deltas. Duplicate pool
entries can be declined. Tests demonstrate exact bytes on exercised cases.
They do not establish that all accepted spellings produce identical bytes.
The Rust adapter also depends on u32-sized slices and host allocations.

## Validation method

The harness compiles the pinned Rust sources unmodified against Cargo's
locked dependency artifacts. It extracts the inline escaped-quote case,
Apple and Android module literals, and adds ranges near 2^32 and usize::MAX,
Unicode, malformed tokens, grant probes, aliases, duplicate names, suffixes,
integer widths, ordering and seeded cases. Each successful module vector
includes every reference byte. The three-arm replay checks K output before
publication. Additional tests exercise private invariants, short buffers,
unsupported tokens and damage to each template family. A separate Wasm
entry returns the ordinal of the first failing replay, or zero on success.

The generated native comparison uses a seeded LCG. Each iteration compares
admission, mismatched or missing bundle ranges, a module and a missing
graph entry. The generated graph names vary Unicode and escaping. Most
module cases exercise admission faults. Only a subset run both compilers.
This biases the million-case result toward early failures. The generated
workload cannot substitute for a broad JavaScript test suite.

## Friction

A record cannot retain a borrowed slice. Re-lending the source by offset
works here because BundleInput already has an owner and immutable lifetime.
Writable slices need separate edit markers. A helper for the ASCII scan
and base_find for a line-break check resolved a Lean cutpoint failure in
the template parser. Flat arrays and caller-owned buffers made emitter
state explicit. A recursive resolver would need a work stack. The lane
blocker file includes the minimal compiler diagnostics.

## Earlier failures

An exploratory adapter still using external Rust lowering ran the following
whole suites. These results are excluded from the K evidence.

* exact-js-ibex had 164 passed, one ignored and one failure at
  js/ibex/tests/slab_wire.rs:53 in
  `native_reader_opens_default_rust_and_web_writers`.
  `start Bun for the Web TypedSlab writer: Os { code: 2, kind: NotFound, message: "No such file or directory" }`
* exact-apple-session with ibex-carrier had 78 passed and two failures
  in apple/tests/source_contract.rs. The pin reported
  `Swift has 23066 lines, ceiling 23000` and
  `apple/native-views/ModuleCarrier.swift contains process state: static var`.
  The Swift sources were unchanged. The Android session also consumes the
  compiler directly and has an end-to-end worker test.

During development a Wasm replay reported `failed replay number 135`
while the new template vectors preceded their emitter. The next native
replay failed test_module_128 and test_module_129 on all arms. A byte
comparison found an atom operand one too low after inserting toUpperCase.
A late-sorting function name also exposed an unrelocated symbol operand.
The emitter now adjusts both positions. The added upper and lower atom
cases stay in the replay.

The first oracle link by library name gave E0463. Retaining every Cargo
dependency search directory fixed the multiple-version problem. An early
integration prebuild without the generated ABI also failed with E0425.
The staging driver now supplies the ABI and constant before Cargo runs.

The initial integer emitter failed module vectors 86, 87, 90 and 91 on all
three arms. The compactor promotes the three hot Promise atoms ahead of
sorted property atoms. Inserting the export into the right slot and
relocating each affected instruction fixed these differences. A later
duplicate-Promise test failed because the two copies were both substrings
of a diagnostic. Duplicate detection now precedes substring packing.

## Mutation results

The archived TSVs record seven 40-fault sweeps across five implementation
files. Two earlier IBC sweeps precede the final capture and shape changes.
The sample counts include repeated sites across revisions. In total 262 of
280 trials were refused initially. Four changes are equivalent under the
public entry invariants, with the reasons in mutation-survivors.tsv. The
current check reconstructs each of the other 14 surviving edits in isolation
and requires a mismatch or trap on the strengthened suite. It separately
exercises 21 deterministic seeds. The short missing-entry buffer seed traps
when its bounds guard is deleted. The 4 MiB boundary uses host storage in
oracle/size.c to avoid a multi-megabyte test literal. Unseeded behavior and
external-compiler features remain outside this evidence.

The integration controls derive all four Rust entry names and eight binding
calls from the adapter. Each Rust substitution produces a correct result but
fails the call trace. Each stubbed binding must break the native result
probe. The probe compares the bundle, module, selected graph, missing entry
and constant against the unmodified crate. The constant is read at build
time. Cargo still builds the dependency graph specified by the original
manifest. The final adapter never references the Rust compiler library.

## Integration and measurement

The K-only adapter passed the unchanged crate test and all 34 enabled
Android Session tests with the ibex-carrier feature. Its JVM test was
ignored by the original suite. The worker runs doubleLen twice to check
both bytecode execution and counter reset. As a supplemental check,
`cargo test --offline --locked --no-fail-fast -p exact-apple-session --features ibex-carrier --test ibex_carrier -- --test-threads=1`
passed all five tests with the same K-only adapter. This selected target
does not cover the separate Swift source checks that failed above.

The final measurement executable ran the same benchmark driver as
`./check.sh bench`. The seven raw triples are in bench.json. Per 20,000
admissions, median elapsed time was 31.94 ms in Rust, 58.93 ms in K
and 38.33 ms in the Rust repeat. Median process peak RSS in bytes was
2,211,840, 2,097,152 and 2,195,456 respectively. K took longer on this
run. Both optimized paths include the check of the local binding. K gets
a prepared length-prefixed local, Rust a prepared tuple, and the K arm
initializes its scratch arrays on each iteration. The process includes
both linked implementations. Scheduling noise on the shared machine was
substantial. An earlier batch had medians of 13.20, 16.07 and 14.85 ms.
These data are a baseline for admission only.

## Repository checks

The combined npm run check reported `Gate exceeded its 60-second budget.`
and `4 check(s) failed in 60.20s.` The caps tests, issues and LLP
references reported ETIMEDOUT. All four standalone commands succeeded.
The cap scan inspected seven categories, caps.test.mjs passed 22/22,
issue format passed and ref-check checked 2,306 references in 337 LLP
documents with zero errors and zero unchecked. The Wasm build report
lacks the native portable_k object. An early collector stopped on
`KeyError: 'portable_k'` after Node succeeded. The check now reads the
available Wasm approval count and records residuals for the native build.

## Final evidence

The full check passed with 138 vectors and 239 tests on each native arm,
Pilot and Wasm. Native Lean approved 1,124 sites with 756 residual runtime
checks. The Wasm replay build had 1,737 approvals. Generated comparisons
matched on one million cases per public method including 116,955 admitted
bundles and 2,000 exact byte comparisons. The run reused the staged Rust
copy in scratch via JIC_STAGE. A clean run creates the stage under the
target directory. This is one partial file at rung 3.
