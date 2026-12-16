# Paragraph preparation

## Typed host loans and callbacks
The two reproducers in laser/examples/exact3/text/engine/oracle/limits
were run with $LASER check on 3214567e. For loan.lsrk

    record TeBorrowed:
        body: Slice[u8]

    fn te_length(row: TeBorrowed) -> u32:
        return row.body.len

    [LSR0105] Error line 5:2 (76..95): unsupported K expression has no executable value
    [LSR1001] Error line 1:1 (0..18): record `TeBorrowed` field `body` stores a second-class view type (violates Law 1/2)

For request.lsrk

    pub fn te_boundaries(text: Slice[u8], segment: fn(Slice[u8]) -> u32) -> u32:
        return segment(text)

    [LSR0105] Error line 1:1 (0..76): function parameters require a private function. Export a wrapper with a concrete target

prepare.rs suspends a pinned generic shaper and borrows its collector.
prepared.rs publishes Rc<PreparedCore> and borrows tables in PreparedRef.
The footprint test observes Rc identity and counts. The group cannot
replace these with IDs alone in consumers owned by other lanes. Need
session-wide typed payload storage, request IDs and a release adapter in
all consumers. Keep those hosts explicit. The lead's adapter includes only
shared/flow and the portable manifest. The standalone seam build can use
the additional shared arena modules.

## Friction

The owner export rejects a negative floating initializer with
"owner export requires literal initializers". TePrepareIndex uses
the u64 negative-zero bits for the pending hyphen sum. A literal
f64=-0.0 field would avoid conversion. Native host link names hash
the implementation. Linking a fixed driver against a mutant directly
reported "Undefined symbols for architecture arm64". The first sweep
was discarded. The replacement checks identical generated signatures
and normalizes only the implementation hash in generated C. A neutral
edit must still pass. A stable symbol for a fixed ABI would avoid this.

The drain count from head.next+1 left one counterexample in verify.
Binding the field and checking it before increment removed it. A private
bounded page count would ideally retain that bound after the loop.
The first arena-backed Wasm run failed in the shared driver with
"AssertionError [ERR_ASSERTION]: laser_test_te_jobs_0, undefined !== 1".
WebAssembly memory growth detaches the JS byte view. The local driver
takes a fresh view after every call, retaining both status and result checks.

The K test checker caught reversed named arguments with
"[LSR0109] named argument `removed:` does not match parameter `prefix` of `te_prepare_rare`".
Use the declared order even with labels. The 22-argument header would
be clearer with a typed view of the original fields. The cleaner fix is
to complete the common style and paragraph stores and borrow them.

## Missing producers at the joined boundary
Run the following in examples/exact3/text/engine after sourcing the lane
environment.

    grep -En 'fn te_(settings_admit|itemize_steps|isolated_steps|resolve|for_flow)\(' selection/*.lsrk itemize/*.lsrk bidi/*.lsrk

The bidi group publishes te_resolve and te_for_flow through its
direction and CSS owners. The group-only comparison leaves that
producer at its stock Rust API. The joined build includes its K
functions. Itemize now supplies te_itemize_steps and te_isolated_steps.
Selection still lacks te_settings_admit. The current
Rust implementations borrow styles, shaping payloads and providers. This lane cannot add their
public bodies to another group's directory. No stand-in callback can
satisfy the ownership test. The K job gates the host poll and a separate
K session builds tables on the lead's completed break rows. The Rust
future still chooses producer order, owns suspension across their calls
and retains typed payloads. prepared.rs still exposes genuine Rc loans.
Neither source row is complete.

## Update 7 audit of prepare.rs

The blocking capability is preserving a caller-supplied, stateful Shaper
and its collector loan across suspension, then transferring or dropping
that same value. The static named operation in update 6 cannot capture or
store an open host implementation. The session requires the layout owner's
typed request/reply and release mapping. Settings admission remains an integration dependency.

Running `"$LASER" check repro/shaper.lsrk` on 3214567e gives

    [LSR0105] Error line 1:1 (0..76): function parameters require a private function. Export a wrapper with a concrete target

The directly affected ranges at the Rust pin are 12–14, 22–54, 60–62,
66–84, 98–145, 156–166, 276–361, 409–421, 435–448, 503–505, 515–526,
584–599 and 703. These are 262 physical lines containing the job, shaper
entry points, calls and their surrounding control flow. This is a
dependency footprint. It does not count all other lines as ported.
Numeric rows no longer depend on this capability. The public Rust
tables still need the view migration described above.

## Update 7 audit of prepared.rs

The blocking capability is a shared, externally observable owner whose
typed views can outlive a K call. Rust exposes Rc identity, dereferences
and borrowed typed slices to several consumers. The lead's lease and
arena modules support K-side identity inside a session. Returning a
lease in place of a real borrow would break those consumers. Migrating
all holders to a single ID domain would avoid the need to store loans.

Running `"$LASER" check repro/view.lsrk` on 3214567e gives

    [LSR0105] Error line 5:2 (76..95): unsupported K expression has no executable value
    [LSR1001] Error line 1:1 (0..18): record `TeBorrowed` field `body` stores a second-class view type (violates Law 1/2)

The directly affected ranges are 72–77, 82–94, 99–138, 149–153,
249–301, 341–346, 402–445 and 459–471. These 180 physical lines cover
the payload declarations, borrowed table access and shared view API.
They exclude settings admission, a separate selection dependency.
K now owns the ordered searches even when Rust supplies the payload.

## Shared-owner follow-up

The preparation and view adapters now use shared native owners in
Cargo. Each K owner has its own generated binding. It cannot borrow
another owner's arenas through that binding. The shape ticket does not
itself own the generic callback or guarantee release of its typed reply.
The public Rust paragraph still permits independent mutations through
Rc::get_mut. The consumer-visible identity, mutation and release hooks
needed to share a persistent index are listed in NOTES.md.

TePrepareSchedule now authorizes the actual item pages and commits
each previous delivery by ID and length on the next iterator call.
The captured value still requires Rust drop glue and a FragmentArena
queue. Neither of those host operations is represented by TeReleasePage.

The lead inventory now accepts all physical line counts. The full
manifest check on 5f203eeda6 still stops in groups.check_sources.

    ValueError: production sources missing from joined program: ['itemize/buffer.lsrk']

The diagnostic join in joined.json adds exactly that existing file in
scratch. Both targets compile. The manifest is outside this group.
