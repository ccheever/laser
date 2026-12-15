# Web sanitizer

## Cases that never call the sanitizer

No missing K construct holds back any of the 329 implementation
lines. Two Rust tests have no call for an adapter to forward.
The coverage rule applies to the whole test file.

| File | Case span at the pin, including the test attribute | Effect |
|---|---|---|
| web/src/sanitize_tests.rs | 787–953, 167 of 1,142 lines (14.6%) | Four of five cases exercise K. All 1,142 lines stay at rung 0. |
| web/tests/llp1184_regressions.rs | 1035–1086, 52 of 1,477 lines (3.5%) | Fifteen of sixteen cases exercise K. All 1,477 lines stay at rung 0. |

The publisher lint checks Rust and JavaScript source files and
explicitly skips sanitize.rs. Its test-only scanner inspects text
such as the spelling of an escaper call. There is no runtime sanitizer
request to replay. The lint passes with both implementations.

The style trace sends the template in host-dev.js to Bun without
selecting the mounted-caller branch. Both alternatives occur next to
each other. Bun reports `Expected ";" but found "{"` at eval line 110.
The Rust panic is at web/tests/llp1184_regressions.rs:25:5 in both
runs. Fixing the fixture would require changing upstream input outside
the sanitizer. The tests must remain verbatim.

### Reproduce the two gaps

From the group directory, run `python3 -B repro/trace.py` after the
package check. For the stock capture use `python3 -B repro/trace.py
stock.tsv` after `./check.sh capture`. The driver extracts test names
from the three pinned sources and unique callers from the trace.
The small K reader in `repro/trace.lsrk` checks whole names. Its two
missing callers cause a diagnostic exit of 1. This measures reachability
only and contributes no differential test credit.

## Text of 4 GiB or more through the contract URL K

Audit finding F1 is fixed for every K function this group owns: the
escapers, the fragment hook and the SVG value read parts, and the
length-bounded admits take a head and a `u64` length (README). The
check compares them with Rust on one text of 2^32 + 64 bytes.

One path remains, and its K belongs to contract types
(`contract/types/lead/url.lsrk`, vendored unchanged here). Each `ct_*`
export lends a URL, the packed custom schemes and its output in one
`u32` slice, so the adapter panics where Rust answers when:

- `admit_url_scheme` gets a URL of 2^32 bytes or more (the reexport);
- the custom schemes passed to `allowed_schemes`, `allowed_schemes_pattern`,
  `runtime_safe_href_js`, `href_runtime_js`, `route_href_runtime_js` or
  `fragment_href_runtime_js` total 2^32 bytes or more, or the pattern
  they produce does.

`oracle/wide.rs` records the first case as a result on every run
(`contract_url_panics` in evidence.json), so the check shows the limit
rather than hiding it. The fix belongs in contract types: a parted
`ct_admit_url_scheme` and a scheme list lent one scheme at a time. This
group cannot edit that file or its vendored copy (`check.py` asserts the
copy is byte-identical).

## Package tests

Rung 3 requires a clean web suite. The current linked run failed 50 web
tests, 73 session web tests and six session verify tests. Stock Rust
failed all 129 at matching panic locations. Failures include publication budgets, fixture
and manifest expectations, JS evaluation and browser/server startup.
The offline runner enforces the lane network restriction. A local
Internet listener is unavailable even on loopback. Several dependent
tests require a browser helper that listens on a local port.

A separate local IPC issue came from the long scratch path. The
session broker appends a digest, PID and timestamp to the socket
filename. I repeated session checks with the shorter Cargo target
path. The scoped and full run logs are retained separately in
`examples/exact3/web/sanitize/oracle/failures`. Rust engine inventory
also reports the unlisted static ACCOUNT_SOURCES in core-link.
These packages, fixtures and tests are outside the four assigned rows.

## Friction

A writable sub-slice from a local array needs `dst.as_mut_slice().take_mut(n)`.
I tried `dst.as_mut_slice().take(n)` as in read-only string code.
The latter loses writability and also produces an alias conflict at
the later read. The explicit form works with the pinned compiler.

```
fn sink(edit dst: Slice[u8]) -> u32:
	return dst.len
pub fn probe() -> u32:
	var dst: FixedArray[u8, 4]=fixed_new()
	return sink(edit dst: dst.as_mut_slice().take(2))
```

The diagnostic reads

```text
[LSR0105] argument `dst` of `sink`: expected `MutSlice[u8]`, found `Slice[u8]`
```

This affects testing the capacity boundary for Rust's growable output.
No compiler change is necessary.

Two calls to the same helper in one `while` body fail the Lean build
gate with only `function N failed Lean cutpoint check`; one call
passes. In `oracle/replay.lsrk` the row loop checked each row in parts
of two sizes:

```
while pos<rows.len:
	...
	if not web_sanitize_row_parts(op:, a:, b:, want:, status:, expected:, size: 32, edit dst: dst.as_mut_slice().take_mut(expected.len)): return row
	if not web_sanitize_row_parts(op:, a:, b:, want:, status:, expected:, size: 38, edit dst: dst.as_mut_slice().take_mut(expected.len)): return row
```

`laser verify --lean` names no fact it could not prove. Dropping either
line builds. I moved the two sizes into a counted loop inside the
helper, which builds. I wished to write the two calls as above.

A slice local cannot be chosen between two parameters: `var input=a`
followed by `if op==11: input=b` is refused (LSR1013, a derived view
must be a `let`). The helper takes both as parameters and the caller
passes them in the order it needs. I wished to write
`let input=if op==11: b else: a`.
