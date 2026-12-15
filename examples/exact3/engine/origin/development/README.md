# Development entries for the origin engine

Experimental port of `exact-engine-origin-development`. The development
crate owns two synchronous operations. It has no state between calls.

| Public Rust item | K counterpart | Ownership |
| --- | --- | --- |
| `Development: Sized` and its impl for `Collecting` | Closed open and trace request protocols in `development.lsrk` | K selects the operation. The caller owns the app and the collecting engine. |
| `Development::compiled` | `eod_compiled`, `eod_open_next`, `eo_for_admitted_plan`, `eo_select` | K requests admission, selects the callback mask, checks compatibility and requests a normal selected open. Origin decodes the plan and constructs the checked selection. |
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
snapshots total 3,824 lines. The join uses 735 lines from five files,
including just the default function from API viewport. The [origin link
code](vendor/engine/origin/links.lsrk) selects the mask and checks callback
compatibility. The adapter binds the private typed constructors. The
[session check](vendor/engine/origin/opening.lsrk) covers the direct origin
fixture in replay. Both rows in [coverage.csv](coverage.csv) reach rung 2.
The unmodified dependent fails on the pin with both implementations.
See [evidence](evidence.json) and [panic output](oracle/session-failures.txt).

The harness, tests, generated bindings, characterizations and benchmarks
earn no source coverage. The driver checks Cargo's archive path, records
its digest and compares the linked results with stock Rust. It compares
every successful oracle call in order. It also changes individual K
answers to check that the adapter uses them. See the
[audit response](AUDIT-RESPONSE.md) for the linked controls and mutation
scope. The direct session mismatch test calls origin itself. Both session
identities are exercised separately through K in replay.

| Scaffolding | Lines |
| --- | ---: |
| Rust oracle and seeded comparison | 297 + 60 |
| Rust adapter, slice loans and build script | 275 + 16 + 9 |
| K protocol and origin tests | 139 + 75 |
| Python check, integration and fault drivers | 306 + 204 + 174 |
| Shell and Node launchers | 4 + 13 |
| Rust and Python benchmark | 46 + 41 |

The default run also needs the Rust wasm32-unknown-unknown standard library
for the session CLI and the platform tools used by the Exact3 session suite.
Session tests create short Unix socket paths in the system temporary
directory. Use a short `EOD_SESSION_TMP` if the default path leaves
insufficient space for a Unix socket name. For the web tests set `CHROME` to a local browser executable when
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
