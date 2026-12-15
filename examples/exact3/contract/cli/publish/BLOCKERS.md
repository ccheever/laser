# Publish lane

## Friction

The group inventory counts newlines plus one. The brief counts physical lines.
The aggregate check compares against the former, so coverage keeps the lead's units.

## Integration

The untouched Rust workspace failed compile_cost (33,952,077 vs
33,762,858 instructions on notes), it (stack overflow), llp1248_wave1
(shop module syntax), pages (wire digest), ported and vnext. See
scratch/reference.log. The six owned tests passed. No waiver applied.
Driver, command and analysis directories in the lead checkout contain
coverage.csv only. The warning and plan integration cases cannot claim
a K compiler replay through those missing entry points.

## Friction continued

Leading spaces in base digest and tabs in the other modules cannot be
joined literally. The diagnostic was "K line 1612: mixed indentation.
Use one tab or two spaces per level throughout the file". The join
normalizes leading indentation on staged copies. A module import with
ordinary private helper calls would avoid the staging pass.

## Compiler and ownership boundaries

The installed K compiler has no host-call declaration (shared workarounds
17). Calls such as Directory::child, File::try_lock and filesystem metadata
are explicit requests or synchronous host observations here. A single
local request is modeled by `cli_publish_plan_output` in publication.lsrk.
No compiler defect is claimed for this documented interface. A joined
driver needs to supply the callback implementations for plan analysis,
native hatches and auth. The publish-only test keeps the stock agent
callbacks, with a second focused run for the K face and digest join. The publication adapter also retains reference fragments
in install.py and the map materializers use serde_json.

## Directory scan and test harness friction

The path loans in the directory scan test initially used the following code.

```text
var path=b"logic/z.rs"
if skip: path=b"logic/name"
```

The compiler reported the following error.

```text
[LSR1013] derived slice/view `path` must be a non-rebindable `let` binding (not `var`)
```

With a literal receiver
`b"logic/z.rs".take(n)` it reported `[LSR0107] unsupported call target in K`.
A named immutable loan followed by `let path=z.take(n)` works. A
conditional choice between two static byte strings would simplify this
case. The test variable `out` also had to become `next_request` after
``[LSR0002] expected binding name; found `out` ``. These are authoring
costs, with no dependency on a compiler fix.

Two surface mutation runs needed a CPU limit because a flipped guard
can remove the termination of a loop. The replay now bounds CPU per
child. The unmodified compiler and original three-arm baseline run first.
The first attempt to resume the Rust integration suite missed the extra
` - should panic` text in a test name. The parser now retains that test
and its actual failure.

## Per-file disposition

| Rust path below contract/cli | Remaining boundary |
| --- | --- |
| src/publication.rs | Recovery reads a typed Vec of Artifact through serde, canonicalizes prior output paths, walks descriptor-backed slots and acquires a BTreeSet of locks. The shared filesystem and directory interface must expose the required operations and identities to remove this host work. |
| src/surface.rs | Plan resource lookup, literal extraction, canvas validation, filesystem reads and map materialization still run in Rust. No joined driver supplies the resource and analysis loans. |
| src/reach.rs | The host invokes check_build and hatch_rows, iterates the Plan and syntax tables, emits diagnostics and applies updates. The manifest, native and driver adapters do not provide the full K path. |
| tests/it/launch_identity.rs | Needs compile_warned, lowering and the actual warning analysis. |
| tests/it/plan_surface.rs | Needs the driver, command, encoder, both decoder modes and Rust and TypeScript generators. |

The current stock run aborted in stack_depth::deep_whens_fit_a_small_stack.
The remaining cases were run against the identical test binary by full
test name. Stock passed 2,275 tests, failed 116 and ignored two, plus
the abort. Logs are in scratch/target/cli-publish, including stock_suite.log
and stock_suite_remaining.log.

The final adapter run had exactly the same failing names, ignored count
and stack overflow. Publication and recovery passed all 16 focused
tests. The separate joined run using K tool signatures and digests passed
all 19 focused tests. This removes the face implementation as a missing
dependency. The other caller and host boundaries above remain.
