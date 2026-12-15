# Split integration

## ECMAScript analysis

data_library.rs read and data_arms.rs parses require Oxc module syntax,
scope, reference and diagnostic parity. The published chunks reader
documents a fragment (chunks/NOTES.md). The interface request is in
split/NOTES.md. For example a shorthand in
`export default function(regionScript){let x;function f(x){return {x}}}`
must not be rewritten through the outer x. Keep the original reader
as a source of oracle facts and report the integration as partial.
This is a dependency gap, not a compiler diagnostic.

## Friction

The generated safe Rust entry points are inside a module containing
unsafe extern declarations. exact-static-web forbids unsafe code.
Link the generated module as a separate rlib and use its safe functions.

### Word arena loan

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
check $LANE_ROOT/scratch/loan.lsrk: FAILED (0.21 ms, 1 diags, 0/1 checks deleted)
  [LSR0107] Error line 6:2 (142..184): unknown Arena method `as_mut_slice`
```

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

Keep both inputs unchanged. The fixture and test need reconciliation
upstream. No compiler change.

## Provider and ownership gaps

The three production files are partial. In addition to Oxc, data_arms.rs
uses the plan instruction stream and enclosing tab resolution. In
data_split.rs the complete equivalents of the source map, matched routes,
static pages and scope items have to be passed from their owning groups.
Dynamic style rewriting, diagnostic order, file ownership, census data
and the commit still belong to the Rust pipeline. A complete Rust-free
publication needs all of those providers. The local implementation uses
the regions group's actual chunk and map routines. See split/NOTES.md
for the fact contract and split/README.md for the operation inventory.

## Additional friction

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
falls back to the Rust tree under the lane root.

## Integration

The unmodified web suite is red. The partial adapter still requires Oxc,
the upstream web owners and Rust publication. Missing playwright-core
prevents Chromium assertions from running. Browser tests also contain
literal temporary paths. The Node test using /tmp/exact-p2-sh- was run
with that exact prefix redirected to the lane scratch directory. The
preliminary session-web attempt had six passes, 65 failures and an
interrupted CLI target. It reported the missing module and "path must
be shorter than SUN_LEN". The CLI was stopped after its literal /tmp
scratch and nested cargo were identified. No installation was attempted.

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
