# Development entries for the origin engine

Experimental port of `exact-engine-origin-development`. The development
crate owns two synchronous operations. It has no state between calls.

| Public Rust item | K counterpart | Ownership |
| --- | --- | --- |
| `Development: Sized` and its impl for `Collecting` | Closed open and trace request protocols in `development.lsrk` | K selects the operation. The caller owns the app and the collecting engine. |
| `Development::compiled` | `eod_compiled`, `eod_open_next`, `eo_for_admitted_plan` | K requests open admission of the envelope, resolution of admitted links, selection and a normal selected open in order. Origin owns the admitted plan and links, including paging. |
| `Development::compiled_selected` | `eod_compiled_selected` | K consumes the caller's existing selection without another admission and selects an ordinary development open. |
| `compiled_with_application` | `eod_compiled_with_application`, `eod_open_next` | K requests a directory copy, the default viewport and a mapped inner engine. K selects ordinary, account or authored construction from the opened plan's classification. Origin takes the selection, session and origin, checks the resulting engine and publishes it. |
| `Development::style_trace` | `eod_style_trace` | K starts the same trace protocol as the free function. The caller lends the engine exclusively for one call. |
| `application_style_trace` | `eod_application_style_trace`, `eod_trace_next`, `eod_compare_next`, `eod_compare` | K requests the development read, names the source, requests recompilation and compares encoded running plans. It owns the changed-source refusal and authorizes selection and the final style read only on equality. Origin publishes owed work after that read. |

The adapter carries typed dependency values between requests. Core engine
owns the plan and directory loan. Contract supplies the compiled map and
selection bytes. Style supplies ordered trace rows. K stops on dependency
failure and returns the original error. The adapter releases temporaries on
return and discards unpublished results on a trap. No retry cursor, work
budget or asynchronous storage belongs to this crate.

K compares encoded plans by exact bytes. It requests the next slice only
if the previous one matched and both remaining byte counts agree. The Rust
binding passes 64-bit counts and lends at most 65,536 bytes per slice.
The baseline workload compares
pairs of equal and changed encodings with optimized Rust and K, alternating
order and retaining raw samples and process peak memory.

## Reproduce

Set `RUST_TREE` to the Exact3 checkout and use the pinned environment with
`EXACT3_PIN`, `RUSTUP_TOOLCHAIN`, `K_PIN`, `LASER`, `LASER_LEAN_CHECK`,
`LASER_CACHE_DIR` and `CARGO_TARGET_DIR`. Run `./check.sh` with offline
Cargo dependencies, Python 3, Clang, Node and kmutate available. It rebuilds
a private workspace under the target directory, leaving the reference
untouched. It compares freshly harvested TSV with the checked-in oracle
before accepting the replay. It runs the full default session suite on stock
Rust, replaces the development library, rebuilds the CLI and runs the
crate and session tests through K. It writes `evidence.json` and exits
nonzero if either suite fails. Failed integration attempts remain separate
from passed rungs. See [research](research.md) for the pinned suite failures.

* `./check.sh build` builds K alone on both targets.
* `./check.sh replay` runs committed vectors on all three Laser test arms.
* `./check.sh sweep` compares seeded byte pairs with Rust on the native ABI.
* `./check.sh discover` checks single faults with kmutate.
* `./check.sh record` leaves a candidate oracle under the target directory.
* `./check.sh bench` prints paired timing samples and peak resident sizes.

## Scope and counts

[Development](development.lsrk) has 125 K lines. The unchanged vendor
snapshots total 3,730 lines, of which 955 join the executable. The
[origin link code](vendor/engine/origin/links.lsrk) chooses the callback
mask from the seven admitted plan facts. The Rust adapter binds the
corresponding typed constructors. The [origin session check](vendor/engine/origin/opening.lsrk)
covers the direct origin fixture in replay. See [research](research.md)
for the remaining dependency calls.

Both rows in [coverage.csv](coverage.csv) reach rung 2. The unmodified
session suite fails on the pin with both implementations. See the
[integration evidence](evidence.json) and [panic output](oracle/session-failures.txt).

The following scaffolding earns no port coverage.

| Scaffolding | Lines |
| --- | ---: |
| Rust capture and seeded comparison | 292 + 60 |
| Adapter, slice loans and link script | 267 + 16 + 9 |
| K protocol tests | 120 |
| Python check and integration drivers | 264 + 133 |
| Python adapter fault injection | 44 |
| Shell and Node launchers | 4 + 13 |
| Rust and Python benchmark | 46 + 41 |
| Captured TSV and targeted edits | 59 + 25 |

The driver derives the Rust request constants from the K declarations and
uses compiler-generated FFI wrappers. The driver checks the library path
reported by Cargo and records the archive hash before testing.
It records which wrappers completed
after native calls. As a negative control, [bypass.py](oracle/bypass.py)
supplies the correct next request in Rust for each public entry in turn.
The oracle must still match and the corresponding native call must disappear.
The overlay replaces the entire library source and builds the session CLI
in the same private tree. The unmodified Rust tests
still exercise real filesystem, compiler, engine, collection and style calls.
The direct session mismatch case remains an origin test in that suite.
Two replay inputs cover its guard independently. The only hand-written
Rust outside the harness and adapter is in the pinned dependencies.

The default run also needs the Rust wasm32-unknown-unknown standard library
for the session CLI and the platform tools used by the Exact3 session suite.
Session tests create short Unix socket paths in the system temporary
directory. For the web tests set `CHROME` to a local browser executable when
Playwright is absent. On Linux the following optional Cargo runner confines
the session tests to loopback and gives them a private short socket path.

```sh
private="$CARGO_TARGET_DIR/session-private"
mkdir -p "$private/home"
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER="bwrap --bind / / --dev-bind /dev /dev --proc /proc --unshare-net --bind $private /tmp --setenv TMPDIR /tmp --setenv HOME /tmp/home --"
./check.sh
```

The runner needs the checkout, browser and target directories to remain
visible outside the private mount. The build runs outside that mount.
Find stock.log, crate.log, dependent.log and oracle.log under
`CARGO_TARGET_DIR/origin_development` after the check.
