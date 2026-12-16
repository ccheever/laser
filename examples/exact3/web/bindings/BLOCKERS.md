# Web bindings

## Friction

The private JS patcher follows Rust bindings.rs hooks. A nested for loop
within a while loop over an arena failed the earlier Lean cutpoint
check. The same reproducer passes on 335a4d45 with four runtime checks.
The inner byte comparison now lives in web_bindings_at. A separate
web_bindings_pad also isolates arena growth before moving a suffix.
I would prefer to write the two loops directly and see the failed loop
named in the diagnostic. Neither change requires a language extension.

Reproduce with laser verify repro/scan.lsrk --lean

```text
fn scan(buf: Arena[u8], anchor: Slice[u8], start: u32) -> u32:
	facets fuel
	var i=start
	while anchor.len<=buf.len-i:
		var same=true
		for j in 0..<anchor.len:
			if buf.at(i+j)!=anchor[j]:
				same=false
				break
		if same: return i
		i+=1
	return buf.len
```
```text
verify repro/scan.lsrk: CHECKED (no entry certify claims or postconditions) (84.57 ms)
  Tier-1 verified 0/1 fns, score=-0.200
  Tier-1 fn scan: 3/5 checks deleted, 0 farkas certs, 2 residuals
  LEAN CHECKED (27.31 ms, 1/5 sites Lean-certified, fail-closed mask applied)
    [LEAN_CERT_MISSING] scan (line 4:2 (90..118)) site #0 [arith_overflow]: cannot prove `-buf.len + i <= 0` from cutpoint facts: buf.len >= 0, anchor.len >= 0, i >= 0, start >= 0
      hint: Add a `requires:`, `invariant`, or branch guard establishing `-buf.len + i <= 0`.
    [LEAN_CERT_MISSING] scan (line 7:4 (165..191)) site #1 [bounds_check]: cannot prove `-buf.len + i + j <= -1` from cutpoint facts: -anchor.len + j <= 0, -anchor.len + j <= -1, buf.len >= 0, anchor.len >= 0, i >= 0, j >= 0
      hint: Establish `-buf.len + i + j <= -1` via a `requires:`, loop `invariant`, or linear guard before this access.
    [LEAN_CERT_MISSING] scan (line 7:4 (165..191)) site #2 [arith_overflow]: cannot prove `i + j <= 4294967295` from cutpoint facts: -anchor.len + j <= 0, -anchor.len + j <= -1, buf.len >= 0, anchor.len >= 0, i >= 0, j >= 0
      hint: Add a `requires:`, `invariant`, or branch guard establishing `i + j <= 4294967295`.
    [LEAN_CERT_MISSING] scan (line 11:3 (239..243)) site #4 [arith_overflow]: cannot prove `i <= 4294967294` from cutpoint facts: -anchor.len + j <= 0, buf.len >= 0, anchor.len >= 0, i >= 0, j >= 0, start >= 0
      hint: Add a `requires:`, `invariant`, or branch guard establishing `i <= 4294967294`.
```

The callback argument in Rust binding-stops.rs print uses
map: &mut impl FnMut(&Value) -> Result<String, String>. I wanted to
pass a typed callable to the K printer and propagate the first refusal.
Update 6 accepts a named operation in the same module. A callback without a concrete K target still fails.

```text
fn print_stop(value: f64, map: fn(f64) -> u32) -> u32:
	return map(value)
```

Running laser verify repro/callback.lsrk --lean produced

```text
[LSR0105] Error line 1:1 (0..54): `print_stop` needs a concrete call with a named K function
```

The alternative is a scalar request index and immutable results for
each completed map call. This keeps the caller's effectful mapping in
the style owner, exposes call order and prevents replaying effects on a
short output buffer. The WebScope and census callback surface still
requires projection and expression owners.

The passive list proof had a second cutpoint failure with several scans
in one body. I split child lookup, neighbor exclusion and leaf testing.
The resulting loops verify on both targets. The row mutation test also
correctly refused a write after taking a shared window. The code now
initializes the two operation words before borrowing the window.

The Update 6 shared record import works for WebSpan. I tried passing
`rows.as_slice()` from an Arena[WebSpan] to a search accepting
Slice[WebSpan]. [The minimal example](repro/arena_rows.lsrk) reduces
this to two numeric fields. On 3214567e, `laser verify
repro/arena_rows.lsrk --lean` reports LSR0107 on line 12, unknown
Arena method `as_slice`. The working search borrows an edit arena and
checks explicit first and limit positions. A shared view would express
read-only access. The writer index hit a separate function cutpoint
rejection when allocation, action scanning and output occupied one body.
Separating those phases verified on both targets.

K rejected the replay call when I supplied the named initializer
and resource arguments in the opposite order. I moved resources
before init to match the declaration. The swapped-argument diagnostic
identified the exact slices. Retain this diagnostic. The standalone
active module also relies on a private sibling function in auth.lsrk.
An explicit package import would make this dependency visible without
assembling its source in the harness.

## Remaining source dependencies

Each row identifies a single missing operation at 2eb275736a. These
consumer signatures specify what the provider must expose. The
compiler can express the calls once an implementation exists.
`python3 -B repro/check.py` first searches production provider files
then checks the five expected missing names. Ranges are inclusive
physical lines in the pinned Rust source. They count affected units,
including shared setup and partially converted branches. They are
upper bounds on the remaining Rust code in those units.

| Source and minimal consumer | Affected ranges | Lines | Missing operation |
|---|---|---:|---|
| [bindings.rs](repro/bindings.lsrk) | 60–83, 120–153, 226–278, 316–540, 542–543, 567–817, 823–826, 832–962 | 724/1,494 | Publish the scoped first-use derive definition and its helper effects. The K invocation printer consumes a resolved definition. Dependency discovery and retained-view publication still rely on this traversal. |
| [binding_elide.rs](repro/elide.lsrk) | 82–99, 289–302, 348–371, 373–389, 395–400 | 79/537 | Enumerate visible scope values with individual byte spans. Mode 2 of web_expr_scope already joins them. Rust still obtains the lexical environment and supplies the census callbacks. K now builds the normalized row and stores its key and domination result. |
| [binding-stops.rs](repro/stops.lsrk) | 86–90, 164–165, 199–204, 226–297, 300–308, 311–327, 333–343, 359–361 | 125/361 | Resolve function edges in a CompileSession with overlaid files. The session callback now queues operation 32. Its completion still calls Rust. Rust supplies source parsing and the overlaid session. K decodes Location, Reference and Symbols and performs call-site lookup. |
| [binding-members.rs](repro/members.lsrk) | 13–31, 60–89, 167–205, 216–258, 261–278, 294–298, 327–329 | 157/329 | Build the enclosing scope at an arbitrary arm. web_expr_frames only resolves an already constructed frame table. Rust traverses the routed tree and supplies lazy windows. K closes slot and resource dependencies, groups code runs and renders When, Match and Each. |
| [binding-styles.rs](repro/styles.lsrk) | 59–95, 104–134, 141–146, 148–166, 168–173, 175–190, 197–229, 231–251, 253–279, 285–292, 301 | 205/306 | Enumerate scoped finite values in order, resume with the printed leaf or error and publish census effects. Rust still calls mode, motion, stops, scoped value and census helpers. K applies every Parts change using shared/style_parts.lsrk. |

The diagnostics from those five probes, in table order, follow.

```text
  [LSR0102] Error line 4:2 (217..274): unknown K function `web_derives_publish`
  [LSR0102] Error line 3:2 (142..190): unknown K function `web_expr_values`
  [LSR0102] Error line 4:2 (214..284): unknown K function `cli_compile_session_symbol_edges`
  [LSR0102] Error line 3:2 (138..187): unknown K function `web_expr_at_arm`
  [LSR0102] Error line 3:2 (150..220): unknown K function `web_expr_finite`
```

## Historical fixture

The missing independent hash manifest affects 50 of 289 lines in
[web/tests/root_height.rs](repro/root_height.lsrk), lines 240–289.
EXACT_ROOT_HEIGHT_MAIN is unset. The checked-in mechanism and awaited
fixtures contain no historical publication digests. The K reproducer
separates an absent digest from equality. Generating the control from
the candidate would invalidate the comparison. All four active tests
passed in the baseline. The historical comparison remains ignored.

## Assembly across groups

At 9103dc16d5 the [full join](combined.json) stopped on ten conflicting
declarations. The unchanged core-eval route codec and location modules
differ from routing/vendor/route/routing_route.lsrk at rtQuoted,
rtParse, rtComponent, rtSegment, rtSearch, rtFragment, rtCanonical,
rtIncoming and rtProtocol. Omitting routing still leaves the same nine
names from regions/vendor/route/region_route.lsrk. The tenth conflict
is web_split_stack in history/route_split_cold.lsrk and split/selector.lsrk.
Reproduce with `./check.sh combined`. The 14-group dependency build
including active, expressions, shapes and windows plus shared passed
with 20,916 approved and 9,831 retained per target.

## Cross-target verification

The Linux audit showed that dispatching every constant using arm64
NaN rules changed the bits at two reported inputs. The two K paths
now run against explicit [target vectors](oracle/target-pairs.json).
The optimized host probe matched all 39 arm64 cases. The adapter
type-checked for x86_64-unknown-linux-gnu and the probe cross-compiled
to an x86-64 ELF object. This macOS arm64 machine cannot run that
object. It has no local x86-64 Linux runtime, and the lane excludes
installs and remote commands. Native Linux verification of the harvest,
bypasses and mutation stages remains open. Run `./check.sh` in a
Linux x86-64 checkout with the pinned compiler and Rust tree.
