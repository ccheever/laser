# Publish lane

## Friction

The first harness used include!("method.rs") in oracle/ack.rs and
rustc reported it could not find oracle/method.rs. The generated file
is in scratch. Use concat!(env!("TMPDIR"),"/method.rs") there. This was
an oracle setup error. No language change requested.

K reserves out. In oracle/limits.lsrk the probe
`var out: FixedArray[u64,8]=fixed_new()` failed with
`[LSR0002] expected binding name; found `out``. Used layout.
The batch mutation generator assumed a blank line separated every
declaration. The parser reported duplicate function ce_publish_bit and
ce_publish_compare. It now copies only the indented body. Neither error
requires a compiler change.

## Unmodified Rust contract target

cargo test --offline --locked -p exact-core-engine --no-fail-fast
fails during compilation, before running tests. The body.expr fixture
belongs to core-link, outside the publish assignment.

    error[E0063]: missing field `clipboard` in initializer of `Links`
     --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
      |
    1 | exact_core_plan::Links {
      | ^^^^^^^^^^^^^^^^^^^^^^ missing `clipboard`

Keep the original fixture. Run the other binaries separately and keep
the original failure in the aggregate result.

## Projection and row callback boundary

The lead plan requires the projection group's retained tables, staged
rows, slot numbers and installation callbacks. That directory was
absent at the last local merge. Rust provides those objects in the
scratch test bridge. No claim to a K projection or native producer.

In publish.rs, set_row_pairs retains an optional RowPairConfig until
a subsequent take. The collector in lib.rs is a runtime function
pointer. The current compiler accepts only direct named parameters.
Minimal stored collector in stored.lsrk follows.

    record CePublishConfig:
        collect: fn(u32) -> u32

    $LASER check stored.lsrk
    stored.lsrk: K line 2: expected one typed field per line

Keep the collector under its originating owner and return a checked
call grant. K filters held IDs and decides whether to ask for pairs.
The ABI still needs a host callback registry for arbitrary user
implementations. The lead's default collector is available separately.

## Scene and behind storage

The K scene port at this merge only applies the core packet subset.
Its sides, producer, revision and snapshot rows are partial. The
snapshot packet covers Node, Text and Refresh. The publisher needs
the navigation Entry payload, string span, indexed lookup and removal
at a held generation as well. A concrete counterexample is the last
pair of deltas in publisher::tests::deltas_behind_fold_into_the_change_they_make.
Node 4 changes from generation 1 to 2, entry 7 leaves and entry 9
enters. Omitting either removal changes the result. The test also checks
that the original held snapshot remains available until read.

The bridge uses Rust Snapshot and typed side rows to preserve this
case. K owns the fold index, removal and payload selection, offset
checks, UTF-8 validation and decode copies. Until projection and
scene supply the remaining concrete rows and persistent owner, the
bridge also retains the up-to-64 typed parts and performs their
application. This prevents a complete claim for publisher.rs.
publish.rs additionally waits for projection, native producer
installation and the collector handoff. None of these require
changes to the frozen engine records.

## Other harness failures resolved during the port

The first Cargo artifact filter required a hyphen after libexact_scene
and raised `StopIteration`. Cargo's JSON includes the unhashed name.
With that fixed rustc reported `the crate exact_scene requires panic
strategy abort which is incompatible with this crate's strategy of
unwind`. The paired driver now builds both arms with -Cpanic=abort.
The first stock negative control gave `error: unexpected argument
'publisher::' found`. Both filters now follow Cargo's -- delimiter.
