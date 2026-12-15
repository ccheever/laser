# Web bindings

## Friction

The private JS patcher follows Rust bindings.rs hooks. A nested for loop
within a while loop over an arena failed Lean verification on 9d7587d8.
The inner byte comparison now lives in web_bindings_at. A separate
web_bindings_pad also isolates arena growth before moving a suffix.
I would prefer to write the two loops directly and see the failed loop
named in the diagnostic. Neither change requires a language extension.

Reproduce with laser verify scan.lsrk --lean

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
verify $TMPDIR/scan.lsrk: RESIDUALS (48.08 ms)
  Tier-1 verified 0/1 fns, score=-0.200
  scan.scan (function 0), declared on K line 1: Lean cutpoint check failed. Function not proved. See loops on K lines 4, 6.
  Tier-1 fn scan: 3/5 checks deleted, 0 farkas certs, 2 residuals
  LEAN CERTIFY_FAILED (17.73 ms, 0/5 sites Lean-certified, fail-closed mask applied)
    [LEAN_CUTPOINT_FAIL] scan (line 1:1 (0..62)) [fn_cutpoint]: Lean Checker rejected function `scan` cutpoints or acyclicity check (entire function mask revoked fail-closed)
      hint: Check loop `invariant` clauses (must hold at entry, back-edge, and continue) and ensure call graph is acyclic.
    [LEAN_CERT_MISSING] scan (line 4:2 (90..118)) site #0 [arith_overflow]: cannot prove `-buf.len + i <= 0` from cutpoint facts: buf.len >= 0, anchor.len >= 0, i >= 0, start >= 0
      hint: Add a `requires:`, `invariant`, or branch guard establishing `-buf.len + i <= 0`.
    [LEAN_CERT_MISSING] scan (line 7:4 (165..191)) site #1 [bounds_check]: cannot prove `-buf.len + i + j <= -1` from cutpoint facts: -anchor.len + j <= 0, -anchor.len + j <= -1, buf.len >= 0, anchor.len >= 0, i >= 0, j >= 0
      hint: Establish `-buf.len + i + j <= -1` via a `requires:`, loop `invariant`, or linear guard before this access.
    [LEAN_CERT_MISSING] scan (line 7:4 (165..191)) site #2 [arith_overflow]: cannot prove `i + j <= 4294967295` from cutpoint facts: -anchor.len + j <= 0, -anchor.len + j <= -1, buf.len >= 0, anchor.len >= 0, i >= 0, j >= 0
      hint: Add a `requires:`, `invariant`, or branch guard establishing `i + j <= 4294967295`.
    [LEAN_CUTPOINT_FAIL] scan (line 7:4 (165..191)) site #3 [bounds_check]: site #3 (bounds_check) revoked because a loop/branch cutpoint in `scan` failed
      hint: Strengthen the enclosing loop `invariant` so entry and back-edge Farkas certificates succeed.
    [LEAN_CERT_MISSING] scan (line 11:3 (239..243)) site #4 [arith_overflow]: cannot prove `i <= 4294967294` from cutpoint facts: -anchor.len + j <= 0, buf.len >= 0, anchor.len >= 0, i >= 0, j >= 0, start >= 0
      hint: Add a `requires:`, `invariant`, or branch guard establishing `i <= 4294967294`.
```

The callback argument in Rust binding-stops.rs print uses
map: &mut impl FnMut(&Value) -> Result<String, String>. I wanted to
pass a typed callable to the K printer and propagate the first refusal.
The pinned parser refuses even this scalar version.

```text
fn print_stop(value: f64, map: fn(f64) -> u32) -> u32:
	return map(value)
```

Running laser verify callback.lsrk --lean produced

```text
$TMPDIR/callback.lsrk: K line 1: [LSR0005] expected type; found `fn`
```

The alternative is a scalar request index and immutable results for
each completed map call. This keeps the caller's effectful mapping in
the style owner, exposes call order and prevents replaying effects on a
short output buffer. The WebScope and census callback surface still
requires projection and expression owners.

## Blocked files

These refer to the pinned Rust crate and the local checkout of
origin/port/exact3 at 49a000de2. The requests in the bindings group
NOTES.md give signatures and the exact row changes for the lead.

* binding-constants.rs needs the shared plan and Value view for
  exact_core_eval lower/run. The engine's K evaluator takes its own
  execution state, scope and reply tables. A web plan handle cannot
  construct that state yet. No K cache or recursive interpreter is
  claimed for this module.
* binding-members.rs needs the same evaluator for visit_answer, plus
  active code, windows and region traversals and expression printing
  for tree. The WebMemberTable row payload is unspecified.
* binding-stops.rs needs the source-map and CompileSession symbols
  path through the contract compiler, plus syntax trees for accepted
  writer alternatives. The Rust source lookup and style callback still
  own those operations. No K proof of a raw source file is claimed.
* binding-styles.rs needs the projection node filter, paint parts,
  finite expression lowering and census effects to implement Site and
  Parts. The style classifications alone do not assemble a declaration.
* binding_elide.rs needs shapes inputs, membership, retained mode,
  expression scope, region delivery, and the missing WebRowPlan fields
  to own RowPlan, row_with and passive list recognition.
* bindings.rs needs the derive calls, resource slots, expression and
  active reads, retained-region routes and window facts for version
  selection, input collection, row and hidden view code. The expected
  derives and windows groups have no directories in this checkout.
* root_height.rs requires historical main publication hashes via
  EXACT_ROOT_HEIGHT_MAIN. The environment lacks that file. Generating
  hashes from the candidate would invalidate the regression test.

## Assembly

Run ./check.sh combined in the bindings group. At 49a000de2 the lead
join reports the following errors, also recorded in combined.json.
conflicting json.lsrk vendors: [PosixPath('vendor/base/006/json.lsrk'), PosixPath('images/vendor/base/006/json.lsrk'), PosixPath('draw/vendor/base/006/json.lsrk'), PosixPath('records/vendor/base/json.lsrk'), PosixPath('records/vendor/op/json.lsrk')]
sanitize/vendor/contract/url.lsrk: missing CtUrlRefusal from shared.lsrk

Both are outside this group's write boundary. The lead groups embed and
facts build and run together with bindings. Shared types are unchanged.


## Integrated tests

The complete linked web run reported 1,038 passed, 46 failed and
250 ignored. The real exact-web-routes-check dependent reported
85 passed, six failed and 21 ignored. The extended adapter's focused
run reported 477 passed, two failed and 118 ignored for web. Its
dependent initially also failed to write the two history and URL
ledgers because the disposable workspace lacked target. This harness
error is fixed. Both cases passed unchanged against the same binary.

The command lines and all failed case output are in the group's
integration.json, focused.json and oracle/*.txt files. In particular,
the two dimension failures check publication paths and SHA-256 digests.
The full suite also includes denied socket operations in the offline
sandbox, JavaScript parse errors, byte and line budgets,
and fixture comparisons. None was skipped or weakened to claim a pass.

The stock control reran all 46 failed web tests and all six failed
dependent tests in the restored workspace. All 52 failed again at
the same panic locations. Both focused dimension assertions also
reported identical actual and expected SHA-256 maps on stock Rust.
This comparison only covers the observed failures. stock.json records
the commands and oracle/stock-*.txt records the outputs.
