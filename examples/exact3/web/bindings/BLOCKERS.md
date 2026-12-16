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

## Remaining source dependencies

These are missing producer interfaces at local integration b6a8643bd.
The consumer files in [repro](repro) use proposed signatures and the
operations from each provider's README. web_expr_at_arm denotes Rust Scope::at_arm. web_derives_publish denotes the first-use cache update in derive::call. Run `python3 -B repro/check.py`
from bindings. It searches the provider source tree, excluding oracle
fixtures, before asking the compiler to verify each minimal consumer.
LSR0102 records the missing declaration. It makes no claim that K cannot
express the operation. No shim implementing the missing behavior was
added to production K.

Shares count inclusive pinned source ranges for the affected units,
including their declarations and partially ported branches. They are
upper bounds for the code still coupled to the missing operation. Separate
K line counts appear in the README.

| Source and consumer | Ranges | Affected lines | Capability and current boundary |
|---|---|---:|---|
| bindings.rs · [call](repro/bindings.lsrk) | 60–83, 120–153, 226–278, 316–962 | 758/1,494 (50.7%) | K sorts and deduplicates the input set. The derives writer now prints resolved invocations. The first call still needs scoped lowering, definition publication and helper effects. Rust discovers dependencies and retains traversal, the isolated derive evaluator and visibility logic. |
| binding-members.rs · [frame](repro/members.lsrk) | 13–31, 60–89, 167–329 | 212/329 (64.4%) | Build the enclosing scope at an arbitrary arm. web_expr_frames resolves the region once the table exists. Rust still builds scopes and the membership tree including lazy windows. |
| binding-stops.rs · [symbols](repro/stops.lsrk) | 46–125, 199–361 | 243/361 (67.3%) | Resolve function edges from overlaid sources in CompileSession. The original Rust parser and Location, Reference and Symbols serde types still feed the writer cache. K stops requesting writers at the first refusal. |
| binding-styles.rs · [finite](repro/styles.lsrk) | 50–306 | 257/306 (84.0%) | Enumerate finite expression values with scope and census effects. The helper emitter produces JavaScript support code only. K chooses early outcomes and tests pixels and JSON string literals. Rust retains the leaf callback, theme and paint deltas and Parts. |
| binding_elide.rs · [values](repro/elide.lsrk) | 16–48, 82–99, 289–302, 348–404 | 122/537 (22.7%) | Supply the ordered lexical values and individual byte boundaries required by shapes. web_expr_scope mode 2 prints an argument list, which loses those boundaries. Operations 53–55 consume preselected values. Rust still carries RowPlan, invokes shape and census callbacks and caches passive eligibility. K owns eligibility, row gates, exact key comparison, the scalar proof and final row bytes. |

The compiler diagnostics for the five consumers follow, in table order.

```text
  [LSR0102] Error line 4:2 (217..274): unknown K function `web_derives_publish`
  [LSR0102] Error line 3:2 (138..187): unknown K function `web_expr_at_arm`
  [LSR0102] Error line 3:2 (141..209): unknown K function `cli_compile_session_symbols_json`
  [LSR0102] Error line 3:2 (150..220): unknown K function `web_expr_finite`
  [LSR0102] Error line 3:2 (142..190): unknown K function `web_expr_values`
```

## Historical fixture

The ignored comparison at web/tests/root_height.rs lines 240–289
requires EXACT_ROOT_HEIGHT_MAIN. This lane has neither the recorded
main hashes nor the old publication set. Deriving those hashes from
the candidate would remove the independent check. The four active
cases passed in the ordinary suite. Coverage stays untouched for the
file until every case can replay.

## Integration

The [web join](combined.json) reports 34 declaration conflicts in sibling
groups. The narrower expressions join still fails Lean cutpoints. See
[NOTES.md](NOTES.md) for the dependency tests. Any failure in the
primary suite blocks rung 3 even when restored Rust fails identically.

The [linked run](integration.json) had 46 web failures and six
dependent failures. Each recurred at the same location in the
[stock control](stock.json). The separate [publication pair](matrix-repeats.json)
repeated BadColor on TextColor once in 100 stock trials. All 100
linked trials passed this time. The failure is intermittent across
runs and remains unexplained.
