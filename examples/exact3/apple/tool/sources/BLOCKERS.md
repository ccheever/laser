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

## Unfinished tests

These 11 rows account for 3,411 assigned lines, counting the full file
when even one case is missing. Each link is a runnable K test of the
portable boundary. Run `./check.sh probes` to check all of them on O3,
ASan with UBSan, Pilot and Wasm. The tests use explicit inputs for
observations a host would have to supply. They do not emulate those
services. No missing K language feature accounts for these rows.

| Path under apple/tool/tests | Lines | First missing capability | Reproducer |
| --- | ---: | --- | --- |
| image_load.rs | 932 | Execute the control and three modified Swift hosts via xcrun simctl spawn. K reproduces each edit. | [Seed outcomes](repro/image_load.lsrk) |
| vectors/arguments.rs | 471 | Construct a reference scene from the stock Icon hook. The required anchor is absent. | [Anchor count](repro/arguments.lsrk) |
| vectors.rs | 418 | Run the native fixture on an owned iOS simulator. The product cases also read device link maps. | [Byte ceiling](repro/vectors.lsrk) |
| images/product.rs | 296 | Capture decoded pixels of the real UIKit product. | [Red scanline](repro/product.lsrk) |
| images.rs | 272 | Observe URLSession completing a delayed loopback request in UIKit. | [Request counts](repro/images.lsrk) |
| images/reuse.rs | 245 | Measure delivered bytes across eviction and expiry with live server counters. | [Return requests](repro/reuse.lsrk) |
| image_resident.rs | 244 | Obtain real scene measurements from exact open ios on its own simulator. | [Twelve photos](repro/image_resident.lsrk) |
| images/network.rs | 234 | Run a loopback TCP peer to exercise response and close ordering. | [HTTP completion](repro/network.lsrk) |
| images/bytes.rs | 190 | Compile the unmodified control before linking. It declares height twice. | [Repeated attribute](repro/bytes.lsrk) |
| images/report_identity.rs | 103 | Recreate a disposed UIKit session with its original observer. | [Observer lifetime](repro/report_identity.lsrk) |
| images/links.rs | 6 | Obtain the composite at_swift_hooks_emit provider for the sessionless loader. | [Append contract](repro/links.lsrk) |

The lane excludes loopback traffic and device effects outside its workspace.
Two loopback cases appear twice. A library test targets PID 1. These five
executions remain filtered on both sides. SwiftHooks assembly belongs to
the swift group. See NOTES.md for the request. The 10,832 linked bytes
match stock, but the loader helper has no independent case.

Natural size, accessibility and admission ran in native K provider builds.
End-to-end equivalents on the sanitizer and Pilot arms remain untested,
so these rows stop at rung 1. Schema has a separate all-arm replay.
Whole-crate credit remains blocked by the stock failures and exclusions.

## Resolved integration issue

The earlier 14-group build reported LSR0102 for NumDecimal with or
without this group. After merging the updated graph, all 509 files in
15 groups built with 16,822 of 26,393 sites approved. See joined.json.

## Friction during replay

The admission control initially changed nothing. The publisher's stock
fault table overrode the requested change and returned the expected
invalid-record result. Changing the effective completed reply from 1 to
0 made the original assertion fail. The positive replay remains unchanged.
The image store owner build reports its generated name without a Lean
site total. Record that build separately from the ordinary library.

An early schema replay missed removal stride changes. A partially
populated list of eleven removals now ends with the only matching key.
The reset control checks offsets as well as lengths. An empty comparison
works through eq_at at offset zero, so the redundant return is gone.
The resulting 40 mutations were all refused. The nested single-row
array and its edit loan expressed this state directly on Update 7.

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

The first probe imported the lead's replay module and reported
`ImportError: cannot import name 'lit' from 'replay'`. The local module
now takes precedence. A test buffer named out produced
``[LSR0002] expected binding name; found `out` ``. Using buf avoids
the reserved word. Neither issue required a compiler change.

On the updated integration graph the wrapper again passed all seven
budget categories before the caps tests, issue check and reference
checker reported ETIMEDOUT. It printed `Gate exceeded its 60-second budget.`
The same three commands run individually reported `22/22 passed`,
`Issue format passed.` and
`ref-check: ok — 337 LLP docs, 2475 refs in 74520 files, 0 errors, 0 unchecked`.
