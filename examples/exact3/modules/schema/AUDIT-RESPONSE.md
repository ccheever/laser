# Independent audit response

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
