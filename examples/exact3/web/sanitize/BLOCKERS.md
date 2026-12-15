# Web sanitizer

## Integration

The original regression r2_066_style_trace_skips_cleared_declarations_on_self_and_ancestors
fails in Bun with and without the adapter. See web/tests/llp1184_regressions.rs
line 25. The two sides of the mounted-caller template in host-dev.js
are adjacent when evaluated directly. Bun reports `Expected ";" but found "{"`
at [eval] line 110. This test never enters sanitize. The publisher source
lint in sanitize_tests.rs also makes no sanitizer call. The group may
change neither test nor the JavaScript fixture. These two test files
therefore cannot claim full replay.

## Package tests

Rung 3 requires a clean web suite. The initial linked web package
failed 50 tests. Its stock controls failed the same 50 at the same
Rust panic locations. Failures include publication budgets, fixture
and manifest expectations, JS evaluation and browser/server startup.
The offline runner enforces the lane network restriction. A local
Internet listener is unavailable even on loopback. Several dependent
tests require a browser helper that listens on a local port.

A separate local IPC issue came from the long scratch path. The
session broker appends a digest, PID and timestamp to the socket
filename. I repeated session checks with the shorter Cargo target
path. The initial and repeat logs are retained separately in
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
