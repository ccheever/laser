# Apple tool sources

## Friction

The Rust harness initially linked only rlib parent directories and rustc
reported E0463 for exact_scene and exact_scene_images. Include all Cargo
compiler-artifact directories including proc-macro libraries.

## Compiler forms

The byte scanner initially used `base_find(line,name,p)`. The compiler
reported `[LSR0108] call to base_find requires named arguments` because
the two slices have the same type. The accepted call is
`base_find(s: line, needle: name, start: p)`. The explicit names help
review the search direction. No change requested.

## Nonterminating mutation

Changing the header walk from `while p<source.len` to
`while p<=source.len` sent the native mutant around an empty final line
without advancing. I stopped this run by its own PIDs and discarded its
results. The current code uses `for i in 0..<source.len` and separates
line start, line end and CRLF handling. I wanted a borrowed lines iterator,
but a bounded loop is sufficient. This is not a compiler failure.

### Pilot and native disagree on short eq_at

On compiler 3214567e, this reproducer failed under `laser test eq_at.lsrk --json`.

```k
@export_abi
pub fn test_suffix() -> bool:
	return not b"abc".eq_at(0,b"*exact_images_")
```

Pilot printed `Err("Trap(Bounds { detail: \"slice.eq_at(0, len=14) out of bounds (slice len=3)\" })")`.
Both native arms returned `test_suffix 1 0`. In images.rs the second
replace has to recognize an already qualified pointer anywhere on a
line. I wanted an absent prefix to give false. I now check remaining
length before eq_at on both the prefix and suffix. The first attempt
failed 7 of 314 replays on Pilot. The guarded version passed all 314.

## Stock Rust failures

The untouched lib suite failed in ratchets_tests.rs at line 119 with
`Swift has 23066 lines, ceiling 23000; reduce its source`. The vectors
suite failed at tests/vectors/arguments.rs:64 with
`fixture hook "  view\n    svg": expected one anchor, got 0`.
The pinned fixture has a colon after view. These findings precede
the K overlay. The image byte-control constructor from images/bytes.rs
also produced `syntax-duplicate-attr` at 31:15, attribute height appears
twice. The oracle records this before plan projection. No source,
test, ceiling, fixture or expected value was changed in the oracle.

## Joined build

The lead graph for all 14 available groups failed before code generation.
The compiler reported LSR0102 for duplicate type NumDecimal on line 36740
and the first declaration on line 15298. Both NumWidth and functions
including num_multiply are also duplicated. The definitions are in
canvas/vendor/num and the lead's vendor/engine/core_plan/native.
Neither provider belongs to sources. The narrower selection, catalogue_inputs
and sources graph built 259 files and verified 8,437 of 13,406 sites.
The lead has the exact conflict in sources/NOTES.md and joined.json.

## Test boundaries

One library test targets PID 1. Two loopback tests occur twice.
I filtered those under the process and network fences. Ignored tests
include UIKit sessions, application builds, simulator devices, network
loads, and pixel capture. Running those scenarios would require effects
outside this lane or services that the brief excludes. The other image
tests use selection, session, schema, layout and publication code outside
the three assigned source files. Their individual notes are in coverage.csv.
Do not grant integrated credit for those suites.

The same full-graph build with sources removed still reports the
NumDecimal collision. The K-only replay succeeded from a fresh work
directory with a nonexistent Rust tree.

## Check history

The first repository run passed the seven budget categories. The
remaining checks printed `ETIMEDOUT` and `Gate exceeded its 60-second budget.`
The second run also passed 22 of 22 caps tests and issue formatting,
then printed `LLP references and metadata: spawnSync python3 ETIMEDOUT`.

The temporary linked runner first loaded a stale scratch module and
printed `AttributeError: module 'integrate' has no attribute 'audit'`.
I ran the committed oracle module directly. It checked all 14 entries.
The first storage limit call put its parameters in the wrong order.
The diagnostic was LSR0109. The parameter data preceded limit in the signature.
I put the name and position in agreement. No language change requested.

The third run also reached `22/22 passed` and `Issue format passed.`
before `LLP references and metadata: spawnSync python3 ETIMEDOUT`.
Individually the budget categories passed and the remaining commands
reported `22/22 passed`, `Issue format passed.` and
`ref-check: ok — 337 LLP docs, 2371 refs in 66396 files, 0 errors, 0 unchecked`.
No timeout or test was changed.
