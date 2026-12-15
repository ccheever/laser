# Independent audit response

The audit of aa1a78cb3 refuted the previous all-complete claim. This
revision records five complete source files, seven partial source files
and two replayed test files. The integration rung describes what ran.
The status describes who owns the behavior. No independent confirmation
is claimed here.

## F1. Nonfinite TOML bounds

The original public adapter panicked on valid nonfinite bounds. K now
quotes nonfinite tokens only in the floating bound slots. Null still
denotes an absent bound. The adapter decodes those slots with a local
serde helper. Both TOML readers have fixed cases for positive and
negative infinity, signed NaNs and signed zero. The public example
compares NaNs by class and other results by bits. Ordinary user strings
never undergo a global replacement in the adapter.

## F2. Contract wrapper depth

Rust accepted 123 through 128 wrappers while the adapter hit the JSON
recursion limit. The adapter now decodes the result K has already
bounded with a deserializer that allows the extra JSON framing. It
checks for trailing bytes. The public example loads 120 through 129
list wrappers through the filesystem and also tries 64 option/list
pairs. It compares successful results and the refusal at 129. The K
grammar still enforces the 128-wrapper limit.

## F3. TOML refusals

K now finds the current table when diagnosing a dotted extension and
tracks nested containers, quotes, controls, comments and line endings
when interpreting the reader offset. The fixed corpus includes the
reported integer extension, 80-level boundary, unterminated multiline
strings, NUL and missing separators. It tests both an inline table
ending at the newline and a following key without a comma. The former
alone produces an unclosed-table diagnostic at the Rust pin. Generated
cases also exposed lone CR, unfinished multiline arrays and CRLF
headers. Those cases have fixed comparisons and named faults.

## F4. Contract refusals

K now advances the reported line as it scans multiline fields and
reports the token following the name in a malformed use declaration.
The fixed inputs include the Row list suffix, Broken declaration and
local/b import. Generated inputs vary field position, indentation,
line endings, type wrappers, import forms, bounds and module members.
The comparison includes the complete public error string.

## F5. Runtime calls

The driver instruments a scratch copy of the generated bindings after
each successful K return. Each invocation of the public example, schema
tests and receipts tests gets its own empty directory. Each must record
its own required K entries. The unmodified Rust example is the control
for the fallback fault. It produces the same answers but must be
rejected by the runtime check. Direct native vector calls and the
separate C trace cannot populate those directories. The driver also
compares public output bytes and checks the original test sources.

## F6. Mutation coverage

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

## F7. Dependencies and clean checkouts

All vendored base sources and markers use snapshot 006. Each check
prints the newest matching snapshot for each file and requires the
latest published version. The public example uses a unique temporary
path and removes it after use. The full check takes the compiler, Rust
tree and caches from the environment. The standalone K check uses only
committed K sources and the compiler. Build output goes to scratch.

## F8. Rust ownership

The coverage table names the remaining serde work for ModuleSchema,
ProtocolSchema, ResolvedClosure, Release and the local parser and
workspace tuples. Rust also dispatches filesystem operations for
local modules, Apple approval reads and release construction. K owns
the selection and ordering of requests and computes the hashes.
All seven affected source rows remain partial.

## Scope of the generated comparison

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

## Verification on compiler 9d7587d8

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
