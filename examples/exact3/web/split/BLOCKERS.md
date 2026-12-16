# Split integration

## Remaining source work by file

These counts use the physical lines in the assigned Exact3 pin. They
measure the parts that directly require the missing interface, including
the checks on its results. They are lower bounds on affected code. They
do not credit the rest of any file as complete.

| Rust file | Required capability | Lines in the pin | Share |
|---|---|---|---:|
| data_arms.rs | Parse edited ECMAScript modules with the first Oxc diagnostic | 141–148, 163, 277, 343 | 11/358 (3.1%) |
| data_library.rs | Read a module into a scope-resolved activation and recheck the edited scopes | 152–279, 296, 475–479, 482 | 135/539 (25.0%) |
| data_split.rs | Publish against the enclosing web plan and its census and import map state | 83–89, 147–150, 162, 166–168, 213, 217–232, 295, 319, 325, 339 | 36/370 (9.7%) |

Run `./check.sh k` followed by `./repro/check.sh` from split with the
lane environment. The four K examples append to the same staged unit.
On 3214567e all four passed on native-o3, native-asan-ubsan and Pilot,
demonstrating the limitations below. The separate word loan check then
exited 1 as recorded under Friction. None counts as an acceptance test.

* `repro/data_arms.lsrk` shows the envelope accepts a broken declaration
  `const x=;`. Validation belongs after reconstruction too. The chunks
  fragment does not implement this parser. K decodes plan operations and
  resolves enclosing tabs against the shared plan view.
* `repro/data_library.lsrk` shows the two shape-valid reference streams
  for `function f(x){return {x}}` inside an activation with an outer x.
  Only the empty outer use list is correct. Tagged syntax rows now let K
  classify inert initializers. The reader must still derive scopes, spans
  and diagnostics from source and check the statement count after edits.
* `repro/data_split.lsrk` shows two documents on one route with opposite
  results depending on the static pages fact. The publishing context
  must supply route matches, render policy, pages strings, scope items, literals, headers,
  source map and activation ranges. A host I/O completion cannot determine
  them from filenames. K derives the page flag via web_pages_static and owns style rewriting, document edits and census
  JSON. Rust still orders phases, reports plan and file errors, updates
  the import map, converts JSON into serde_json::Value and installs the returned
  file map and census. Activation lookup, document edits and region file
  insertion now run against the shared K file map. The conversion counts as host work under R10.

The adapter still packs a whole input into u32 spans. A field or
aggregate larger than u32::MAX needs a streaming reader and a shared
representation for segmented files and syntax spans. Several packing
conversions can panic outside that limit. Output growth now reaches
u32::MAX and the chain adapter returns a negative status as an error.
Neither change removes the input limit. The pre-parse module count
and activation header check have moved to K. Oxc still supplies the
first syntax error and resolves the names. K checks reserved names before
reading the next module and builds the ordered name and reference indexes
from Oxc facts. The 135 lines include the still-required read and recheck
calls. The scope decisions after each call no longer need a Rust set.

See split/NOTES.md for the requested provider interfaces. The three gaps
are integration dependencies. No compiler fix is assumed for them.

## Friction

The generated safe Rust entry points are inside a module containing
unsafe extern declarations. exact-static-web forbids unsafe code.
Link the generated module as a separate rlib and use its safe functions.

### Word arena loan

The binding index now owns an Arena[WebSplitUse] and a separate Arena[u32]
for ranks. Helpers take the arena directly. An initial `arena_new(n)`
for n word entries refused the first valid example because the capacity
was in bytes. Using a growable arena and checking each push fixed it.
The older limitation below still applies to helpers that take word slices.

data_library.rs share uses maps of statement and binding indexes. Wanted
to own this temporary storage locally and pass the initialized words
to slice helpers, as for Arena[u8]. Instead K initializes a checked
prefix of caller-lent storage. Minimal input and laser check output

```text
fn first(edit words: Slice[u32]) -> u32:
	return words[0]
pub fn probe() -> u32:
	var a: Arena[u32]=arena_new(0)
	if not a.push(0): return 1
	return first(edit words: a.as_mut_slice())
check repro/word_loan.lsrk: FAILED (9.22 ms, 1 diags, 0/1 checks deleted)
  [LSR0107] Error line 6:2 (142..184): unknown Arena method `as_mut_slice`
```

### Census test loop

A test used `for limit in 0..<as_u32(n)` after checking the positive
result of web_split_census, with a 256-byte destination. It required
capacity failure at every smaller length. All 253 native and Pilot cases
passed. The wasm replay build with Lean on 3214567e failed.

```text
Lean certify gate failed on `replay` (839 residual site(s)): test_web_split_census_limits (function 67) failed Lean cutpoint check
```

The test at 702cb35ed0 reproduces this with `./check.sh verify`. A
separate capacity test bounded by 256 with an early break at the length
now checks the same prefixes and the exact fit. All 254 tests pass on
both native builds, Pilot and wasm. I wanted the original directly
bounded loop. The certificate rejection is a test-authoring issue.
The production census is unchanged.

### Short suffix in a comparison

The first reduced cold-scroll loop compared a 52-byte needle at every
offset. Pilot trapped on the 51-byte suffix while native builds returned
false. Run `"$LASER" test repro/short_needle.lsrk --json` for the two-byte
reduction on 91ed8193, 335a4d45 and 3214567e. The result is one failed test.

```text
pilot: Err("Trap(Bounds { detail: \"slice.take(2) out of bounds (len=1)\" })")
native-o3: test_short_suffix 1 0
native-asan-ubsan: test_short_suffix 1 0
o3_success: true
checked_success: true
```

COMPILER.md Update 2 specifies a trap when the needle cannot fit.
Pilot reports that trap. Both native runs let the negative test pass.
Guarding
the available length before the call worked on all three builds. The
17 production calls have bounds from prior span checks, row widths or
explicit length guards. The discrepancy was in the reduced example.

## Cold scroll stops before build

web/tests/delivery-cold-scroll.rs:28 expects one occurrence of
`if visit.name == "other" and marks != 0` followed by a newline.
apps/web-fixture/delivery-turn/startup/app.contract instead has
`if visit.name == "other" && marks != 0:`. The scratch copy and the pin
compare byte for byte. The unmodified test fails at the first assertion,
before the first build, with this output

```
assertion `left == right` failed
  left: 0
 right: 1
```

The sole case stops at line 28 and leaves lines 29–106 unreachable
(78/106, 73.6%). The whole file remains untouched at rung 0.
`repro/delivery_cold_scroll.lsrk` compares the two exact lines with a
guarded scan. The original Rust test remains authoritative.

Keep both inputs unchanged. The fixture and test need reconciliation
upstream. No compiler change.

### Selector certificate

The first isolated build imported the full plan reader. Its unused
string routines require a joint no-allocation proof with base text.
The standalone check now stages the original numeric reader definitions
used by the plan decoder. The combined build uses the full facts sources.

```text
Lean certify gate failed on `plan_decode` (17 residual site(s)): plan_utf8 failed certify no_alloc, plan_reader_str failed certify no_alloc
```

The first version of web_split_frame used web_view_nodes and
web_view_regions in the bounds. Lean reported a failed cutpoint check
on this function, web_split_stack and web_split_route_test. I wanted
to express all three counts with the shared accessors. The current
walk uses the view's documented widths, checks arm and region indexes
at each step and verifies the returned index before use. The two builds
pass with these checks. No compiler defect is inferred.

### Smaller bounded traversals

The original single declaration walk in data_library.rs share needed
to compare bound reads, prune shared statements and intersect all modules.
A monolithic K loop failed Lean verification. The exact first output was
not retained. Current K uses web_split_reads, web_split_prune and
web_split_intersect with separate bounds. A single bounded traversal with
the same early returns would express the invariant more locally. No
isolated compiler defect is claimed.

An early combined join omitted routing_bytes.lsrk. Including routing in
the lead join resolved that import. The standalone oracle stages the
regions providers alongside their dependencies in scratch. An earlier
bench invocation without RUST_TREE raised KeyError. The check script now
requires the pinned tree via RUST_TREE for every mode that needs Rust.

## Integration

Both full web suites failed with exit 101. Each recorded 1,041 passes,
43 failures and 250 ignored tests. The 43 names, 23 failing targets
and cleaned panic messages matched. The comparison command exited zero.
This preserves the blocked state of the original tests. The partial adapter still requires Oxc,
the upstream web owners and Rust publication. Missing playwright-core
prevents Chromium assertions from running. Browser tests also contain
literal temporary paths. The Node test using /tmp/exact-p2-sh- was run
with that exact prefix redirected to the lane scratch directory. The
preliminary session-web attempt had six passes, 65 failures and an
interrupted CLI target. It reported the missing module and "path must
be shorter than SUN_LEN". The CLI was stopped after its literal /tmp
scratch and nested cargo were identified. No installation was attempted.

In the first combined run after this audit, the previous join
omitted events, hooks and controls. Adding those providers in group
order fixed the missing definitions, including web_events_put and
WebControlsState. No compiler change was needed.

The same 86 routes tests passed, five failed and 21 were ignored on
both the partial build and pristine Rust. Messages were identical.

```
awaited.rs:12:85: missing record for known key regions/DQZvoESu1TZiCLyQdLNhKqjpyve5Eezi-cfgNqmYCGM.js
declared_split.rs:92:5: paired split byte delta differs in ["release"]
keyboard.rs:193:13: seed not-focusable needs "{tag:'button',key:'n2'+k,attrs:{type:\"button\","
tabs.rs:415:5: assertion failed: source <= limits["routes_source"]["lines"].as_integer().unwrap() as usize
```

Two tests hit the missing key. The startup, events and authored_data
failures also reproduced in the original Rust tree staged under scratch.
See the group evidence for the complete target list, failed test names
and excerpts. Do not promote any file to rung 3 or replace Rust.

The sibling test web/tests/turn-journey.rs:47 checks the current
`&& marks != 0:` in the very same source. Its unchanged nine tests
passed including delivery_startup_publications. This supports fixing
the obsolete cold-scroll test upstream. The route_requests size
overrun also reproduced on pristine Rust at 52,523 versus 51,231 bytes.
