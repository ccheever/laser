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
functions. The selection and itemize manifests still lack
te_settings_admit, te_itemize_steps and te_isolated_steps. The current
Rust implementations borrow styles, shaping payloads and providers. This lane cannot add their
public bodies to another group's directory. No stand-in callback can
satisfy the ownership test. The K job gates the host poll and a separate
K session builds tables on the lead's completed break rows. The Rust
future still chooses producer order, owns suspension across their calls
and retains typed payloads. prepared.rs still exposes genuine Rc loans.
Neither source row is complete.
