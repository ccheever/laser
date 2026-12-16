# Independent audit response

## Follow-up to the audit of 31a620780c

The latest audit concerns two TOML readers and the fixed Contract replay.
The original reviewer's generator and scratch file were unavailable in this
checkout. The inputs below reproduce the reported failures, including
the offending token at line 41, column 7. The new randomized comparison
is an independent population. Earlier audit responses below describe
their own revisions.

### F6. Type errors in both TOML readers

Commit c538892415 captured 228 additional answers from pinned Rust
before the K fix. The old K disagreed on 27 module and 54 protocol
answers. This includes the reported NUL in an integer minimum, ESC,
a private-use scalar, BOM and U+001F. The test matrix in
oracle/vectors_toml.inc also puts each string in list, element and
predicate slots. In fae7e6ac02, ms_t_message calls ms_debug with the
decoded string. It now uses the same pinned Unicode data as the other
Debug diagnostics. This leaves the JSON writer unchanged. The committed
NUL case ends in `invalid type: string "\0", expected i64`.

### F7. Error order and direct predicate fields

The reconstructed 50-line conflict has an invalid activation kind and a
later unknown predicate property containing the reported negative i128.
The protocol reader now reports the activation variant at 1:1. An ignored
field inside a directly visited predicate can hold an i128 or u128. It
does not pass through the intermediate serde Content representation
used for the flattened schema. The earlier scan could even reject valid
protocols when that property was the only unusual input.

ms_t_pending now distinguishes those two paths and restores buffering on
return to the next root field. The local scan of a tagged value still
buffers it, and the TOML reader can still reject a number outside its
own domain. The vectors include nested ignored data, a typed operand,
a later bad predicate, a following root table, and both sides of the
u128 limit. The fixed replay compares exact locations and whole messages.
The extra seed 8888 comparison in oracle/review.inc generates 500,000
documents for both readers, varying the order, wide numbers, escaped
strings and newlines. It checks accepted records after materialization.

### F8. Surviving edits

- N4 now fails the option boolean default test. The refusal is
  `line 3: default has wrong type for x`. False and null are also covered.
- N5 changes the recursion diagnostic. Nested defaults at depths 126,
  127, 128, 129 and 1,000 check the transition and the full message.
- With both changes applied separately to copies, oracle/fault.py
  reported one failure in 359 parse tests for N4 and three in 518
  affected tests for N5. The unchanged copy passed. Both edits are
  also named in oracle/mutations, alongside F6 and F7.
- N3 preserves the answer. The decimal magnitude has already passed the
  u64 bound, so ten times each prefix fits as well. The precise site and
  proof are in mutation-survivors.tsv.

A seed-1 sample of eight edits each in toml, toml_decode, interface,
parse and invalid found five more test gaps. New tests in
oracle/boundaries.lsrk check the i64 and u64 cutoffs, exact retry
capacity, leaving a nested table, a plain import before a type and
the lone-leading-surrogate diagnostic. Repeating the three affected
samples left 37 failing tests across the five files, two equivalent
edits and one invalid range token. A syntax error earns no test credit.
The other equivalent edit at toml.lsrk:74 cannot observe zero because
the first successful allocation is the document root.

### Scope and limits

The runtime control demonstrates dependence on K for exercised inputs.
Pilot remains important for detecting bad fixed-array stores. All ten
vendored base files were compared byte for byte with snapshot 007.
The adapter can lend long Pascal slugs in pieces across UTF-8 boundaries.
One overlapping scalar supplies context and K computes its output width.
The structured row and TOML tape formats still require u32 offsets.
There is no general continuation protocol for arbitrarily large framed
documents or results. The adapter can still fail at that limit. No
multi-gigabyte run or claim of unrestricted size parity is made.

### Clean verification at be46aa0792

The full unmodified ./check.sh exited zero from an archive of the crate,
the snapshot and the Apple package writers. All 153 files retained
their original SHA-256 hashes. The compiler was 3214567e and Rust was
1.100.1 at Exact3 fa6a2bcc on Darwin arm64. The standalone K-only check
also passed with no Rust source tree required.

| Check | Observed result |
| --- | --- |
| Fixed replay | 2,330 freshly reproduced rows and 23 boundary tests passed on native O3, ASan/UBSan, Pilot and Wasm |
| Function trace and linked replay | All 448 functions entered and 2,330 calls across all 75 entries |
| Generated inputs | 15 million grammar, 3 million historical review and 1 million additional diagnostic comparisons matched |
| New diagnostic population | Module accepted 130,729 and refused 369,271. Protocol accepted 59,446 and refused 440,554 |
| Character data | All 1,112,064 Unicode scalars matched |
| Rust integration | 68 output lines matched. All 34 schema and 6 receipts tests passed |
| Runtime controls | 75 changed answers observed and 75 substitutions refused. Removing 49, 44 and 4 individual markers was detected in the respective suites |
| Faults | 236 named faults freshly refused. The separate five-file sample yielded 37 test refusals, 2 equivalent edits and 1 syntax rejection |
| Retained samples | 64 test refusals from 50 unchanged core files including the constant table with no candidates. The original pins remain in the ledger |
| Apple | All 37 bindings verified. 6 consumer, 100 build and 2 Apple writer tests passed on four arms. 14 named and 2 sampled provider results retained |
| Lean | On each target, 6,454 approved and 3,184 residual core sites. The provider join had 6,801 approved and 3,281 residual |

See evidence.json and provider-evidence.json. The three partial rows
describe the remaining host work in local.rs, local/apple.rs and
local/release.rs. No product build or rung 4 is claimed.

## Follow-up to the audit of 03cc742837

The findings describe the reviewed revision. The following are lane
results at the pinned Rust revision fa6a2bcc. The previous independent
verdict remains attached to its original revision.

### F1 and F2. Contract and TOML readers

Before changing K I reproduced all 283,941 differences and committed
65 additional Rust examples in d70a946bca. The old K failed 32 Contract
answers and nine answers from each TOML reader in that fixed replay.
K now scans Contract tokens before selecting a grammar error, handles
import lists and aliases at token boundaries, and preserves the line
and order of errors. TOML errors use the shared formatter and the
typed visitor's input order, including conversions in ignored fields.
See research.md for the intermediate failure counts.

The native replay of 9f99471796 returned the same values and exact
refusals as Rust on all three million review inputs. The hashes of the
marked inputs and Rust responses matched the original failing subsets.
Successful TOML outputs went through the K materializer before comparison.

| Entry | Rust accepts | Rust refuses | Former differences | Remaining differences |
| --- | ---: | ---: | ---: | ---: |
| parse_read | 26,284 | 973,716 | 67,342 | 0 |
| module_schema_from_toml | 318,806 | 681,194 | 112,390 | 0 |
| protocol_schema_from_toml | 309,429 | 690,571 | 104,209 | 0 |

### F3. Observable adapter answers

The scratch binding can change the result after the native call.
The gate requires a change visible through the adapter for each
entry. Status-only calls use a changed status. Both TOML readers
must return a changed, valid package ID through the public method.
An aliased Rust fallback still passed the 34 original schema tests
and all 44 markers. It failed the package ID check. A separate
control for each of 75 native bindings substitutes the matching
fresh Rust bytes after calling K and must fail the sensitivity test.
The controls test the chosen executions. They cannot exclude a
conditional bypass on untested inputs.

### F4. Bounds and ties

The five surviving edits now have explicit witnesses. The tests cover
the lower i64 default and its overflowing neighbour, stable ordering of
equal names at distinct row offsets, and the last u32 and first larger
value at ordinal narrowing and materialization. Private checks exercise
the parser and buffered scalar guards even when the public scanner or
visitor would diagnose the input earlier.

### F5. Mutation evidence

Each changed core file gets three seeded kmutate trials. Historical
samples have separate pins in the evidence. A source, replay or boundary
change invalidates the corresponding file's sample. A compiler failure,
incomplete report or timeout earns no refusal. Documented equivalent
edits appear separately. The named trials isolate each changed definition
and its callers and require a failed three-arm test for every witness.

## Follow-up to the audit of 49a000de2

The auditor confirmed android.rs, codegen.rs, digest.rs, export.rs
and support.rs. The new coverage claims for closure.rs, lib.rs,
predicates.rs and local/parse.rs are lane results. The independent
verdict applies to the revision reviewed.

### F1. Five diagnostic mismatches

I added the failing inputs to the Rust harvest first. The old K gave
15 differences including the five reported ones. A DEL in a comment
now selects the invalid-comment diagnostic and a lone final CR selects
the missing-newline diagnostic in both readers. The Contract parser
reports an unexpected NUL after a type. The fixed rows exercise legal
tabs and CRLF, other controls and quoted text as well. The three
diagnostic mutations each failed three tests. See `toml.lsrk`,
`toml_decode.lsrk`, `literals.lsrk` and `oracle/mutations`.

### F2. A single Rust fallback passed the gate

The runtime witness now requires every observed entry from each
independent suite. The checked-in sets are in `oracle/required.json`.
The full run checks that together they exercise every exported schema
binding. Only successful calls in a fresh marker directory count.
The negative controls remove each marker separately, run the original
Rust surface, and restore the original export implementation in the
scratch adapter. In that last control all 34 schema assertions still
pass, but the witness rejects the missing `export_declaration_json`.
The required marker set also includes the new K publication decoder
in the schema and public example runs.

### F3. Kotlin keywords and package-name boundary

The fixed input list now exercises every Kotlin keyword, including
`typeof`, and a nearby ordinary identifier. Dropping `typeof` (M4)
fails one comparison. The M2 package-short-name change from offset
7 to 8 fails two fixed comparisons including `@exact//x`. These
checks are independent of the generated package names.

### F4. Option close at the wrapper limit

A single `option<…>` encloses 126, 127, 128 or 129 list suffixes.
Rust accepts the first two and refuses the last two. The exact M7
guard change fails a three-arm comparison. Pilot caught the invalid
store in the audit. Neither native arm detected that mutant's
out-of-bounds write there. The guard remains in place and Pilot
remains mandatory. Binary publication separately exercises a legal
128-wrapper type and its own last valid and first invalid stack sizes.

### F5. Darwin linker and sanitizer startup

`oracle/environment.sh` selects Apple's clang through `xcrun` when
available. `oracle/sdk.py` runs a real three-arm probe before the
campaign and discovers alternate SDKs on a link failure. Each probe
has a 60-second timeout and its own process group. A startup hang
terminates the probe and reports failure. No system toolchain
configuration is changed. This lane tested macOS arm64 only.

### Ownership after the audit

K now produces typed fields for schema, protocol, closure, release,
Contract and workspace results. The overlay no longer adds serde_json
features or deserialization hooks. The adapter reads binary fields,
never JSON keys or number text. The vectors compare bytes from
original Rust values with the K results, including omitted collections,
default literals, numeric limits and nested types. Generated inputs
exercise the publication transport as a twelfth entry. The three
remaining partial rows identify filesystem and dispatch work in Rust.
Base snapshot 006 required no changes.

### Verified run

The clean archive at 8040d137c passed on compiler 91ed8193 and Rust
1.100.1. Native optimized, ASan/UBSan, Pilot and Wasm each passed
1,993 comparisons and 14 boundary tests. All 223 named faults and
52 kmutate samples failed real tests. The driver matched 12 million
generated answers and all 1,112,064 Unicode scalars. Native replay
entered 441 schema functions across 75 bindings. The three adapter
runs matched 56 outputs and passed 34 schema and six receipts tests.
The gate rejected all 95 single-marker deletions and both actual
Rust fallback controls. The standalone builds agreed on 6,135 Lean
approvals and 3,014 residuals per target. See `evidence.json`.

## Historical response to the earlier audit of aa1a78cb3

The following describes the earlier implementation and its measurements.
The ownership and runtime witness changes above supersede that version.

The audit of aa1a78cb3 refuted the previous all-complete claim. This
revision records five complete source files, seven partial source files
and two replayed test files. The integration rung describes what ran.
The status describes who owns the behavior. No independent confirmation
is claimed here.

### F1. Nonfinite TOML bounds

The original public adapter panicked on valid nonfinite bounds. K now
quotes nonfinite tokens only in the floating bound slots. Null still
denotes an absent bound. The adapter decodes those slots with a local
serde helper. Both TOML readers have fixed cases for positive and
negative infinity, signed NaNs and signed zero. The public example
compares NaNs by class and other results by bits. Ordinary user strings
never undergo a global replacement in the adapter.

### F2. Contract wrapper depth

Rust accepted 123 through 128 wrappers while the adapter hit the JSON
recursion limit. The adapter now decodes the result K has already
bounded with a deserializer that allows the extra JSON framing. It
checks for trailing bytes. The public example loads 120 through 129
list wrappers through the filesystem and also tries 64 option/list
pairs. It compares successful results and the refusal at 129. The K
grammar still enforces the 128-wrapper limit.

### F3. TOML refusals

K now finds the current table when diagnosing a dotted extension and
tracks nested containers, quotes, controls, comments and line endings
when interpreting the reader offset. The fixed corpus includes the
reported integer extension, 80-level boundary, unterminated multiline
strings, NUL and missing separators. It tests both an inline table
ending at the newline and a following key without a comma. The former
alone produces an unclosed-table diagnostic at the Rust pin. Generated
cases also exposed lone CR, unfinished multiline arrays and CRLF
headers. Those cases have fixed comparisons and named faults.

### F4. Contract refusals

K now advances the reported line as it scans multiline fields and
reports the token following the name in a malformed use declaration.
The fixed inputs include the Row list suffix, Broken declaration and
local/b import. Generated inputs vary field position, indentation,
line endings, type wrappers, import forms, bounds and module members.
The comparison includes the complete public error string.

### F5. Runtime calls

The driver instruments a scratch copy of the generated bindings after
each successful K return. Each invocation of the public example, schema
tests and receipts tests gets its own empty directory. Each must record
its own required K entries. The unmodified Rust example is the control
for the fallback fault. It produces the same answers but must be
rejected by the runtime check. Direct native vector calls and the
separate C trace cannot populate those directories. The driver also
compares public output bytes and checks the original test sources.

### F6. Mutation coverage

| Fault | New observation |
| --- | --- |
| M1 | A graph at 63 frames requests the next unit. At 64 it refuses. |
| M3 | A valid, unexpired certificate with cached revocation fails preflight. |
| M4 | A change to view commands alone now exercises the containment entry directly, alongside a change to the target digest. |
| M7 | List and lossless stream sizes straddle the u32 boundary and include a value that would wrap to one. |
| M9 | Equal signed integer endpoints are valid. |

The named mutations run against their own entry points. M6 compares
the closing greater-than byte with a less-than byte. The equivalent
case is recorded in mutation-survivors.tsv. The check also runs kmutate
on each implementation file with seed 1 and one candidate per file.
The generated Unicode table has no candidates. This is a finite sample.

### F7. Dependencies and clean checkouts

All vendored base sources and markers use snapshot 006. Each check
prints the newest matching snapshot for each file and requires the
latest published version. The public example uses a unique temporary
path and removes it after use. The full check takes the compiler, Rust
tree and caches from the environment. The standalone K check uses only
committed K sources and the compiler. Build output goes to scratch.

### F8. Rust ownership

The coverage table names the remaining serde work for ModuleSchema,
ProtocolSchema, ResolvedClosure, Release and the local parser and
workspace tuples. Rust also dispatches filesystem operations for
local modules, Apple approval reads and release construction. K owns
the selection and ordering of requests and computes the hashes.
All seven affected source rows remain partial.

### Scope of the generated comparison

The seeded driver compares native K with Rust on a million inputs per
entry for both TOML readers, Contract, Android XML, Swift pins, protocol
routes, Apple access, Android permissions, slugs, package short names
and scheme syntax. The JSON generator includes every byte value in a
string slot. Rust string APIs receive valid UTF-8. The JSON references
use the pinned function bodies with in-memory reads. Fixed tests
separately cover file IO, reversed XML ranges and invalid package ID
panics. The run records counts by outcome and prints the first
different input on failure. The audit supplied examples and aggregate
counts without its generator. These results apply to the checked-in
grammar. Other malformed-input diagnostics may still differ.

### Verification on compiler 9d7587d8

In a clean macOS arm64 archive, all 1,910 fixed comparisons and 12
boundary tests passed on optimized native, ASan/UBSan, Pilot and Wasm.
All 211 named mutations and 51 per-file samples were rejected. One
earlier sample in toml.lsrk exposed a sign looking behind its token.
The new boundary test checks signs with the preceding decimal point
or exponent both inside and outside the span. The clean rerun refused
that same mutation. All 11 million generated answers matched. The 34
schema and six receipts tests passed through K. The Rust-only control
was rejected. The K-only build passed with Rust sources unset. See
evidence.json for the measured counts and research.md for prior
failures, the dependency revisions and the remaining proof obligations.

### Verified core run at b15441c639

The clean archive used compiler 3214567e and Exact3 fa6a2bcc. The
2,102 freshly harvested vectors were byte-identical to the fixed
corpus. They and all 21 boundary tests passed on O3, ASan/UBSan,
Pilot and Wasm. The run detected all 232 named changes. Of the 38
new independent edits across 12 files, 33 failed tests, three were
equivalent and two produced invalid range syntax. The two syntax
rejections account for the extra trials. The 42 historical refusals
are separate, 38 from 91ed8193 and four from 3214567e.

The 15 million grammar cases, three million review comparisons and
1,112,064 Unicode scalars passed. All 448 schema functions ran. The
75 linked entries handled 2,102 calls. All 65 surface outputs, 34
schema tests and six receipts tests matched. All 75 entries showed
observable result changes and rejected their Rust substitutions.
The gate also rejected the aliased TOML fallback, the partial export
fallback, the Rust-only control and each individual marker removal
(49 surface, 44 schema and four receipts). The three previously
downgraded source rows return to complete at rung 3. Filesystem work
in local.rs, local/apple.rs and local/release.rs remains partial.
