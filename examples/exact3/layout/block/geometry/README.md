# Block geometry

The lead owns geometry, logical coordinates, margin trimming and the
[band index](../bands). [Coverage](../coverage.csv) is kept in the crate
root. The 21 pure operations in [the overlay](oracle/overlay.py) have
three-arm and integrated evidence. All arguments are borrowed or passed
by value, with no persistent storage. K returns all coordinates and flags.
Rust still owns frame orchestration. K now finalizes vertical placement
and rebuilds overflow from borrowed fragment rows. The adapter reads and writes fields and converts discriminants.

Run ./check.sh here to reharvest the block suite and the extra seeded
boundary driver. Run ../check.sh to exercise the native integration too.
The recorder writes input and answer words one row at a time. An external
collector checks that every pure input has a single answer. Vectors are
sorted, with sixteen little-endian u32 inputs and twelve outputs per row.
Only the point constructor uses a denser replay, retaining both coordinates
of input and output. See [evidence](evidence.json) for counts and seeds.

Metrics construction also runs in K. The sizing fixture has 10,289 unique
calls. Each row carries the length of the style, space and calc table input,
the input bytes and 21 u32 result words, starting with the diagnostic.
The sizing oracle covers fixed and intrinsic dimensions, both automatic
minimums, all comparison forms, arithmetic, transfer and invalid units.

Thirteen additional operations read frame metrics, including natural
width, growth, bounds, inner dimensions, contributions and signed sides.
Their input row begins with a tag and two scalar arguments, followed by
twenty metric words. Style-dependent operations also carry a sizing row.
The 21 response words start with the diagnostic. The recorder sorts and
deduplicates complete calls outside Rust. K compares every output word.

The API resolver now evaluates all lengths, signed edges and stretch.
The original byte loan is still accepted. Each referenced CalcId is
projected onto at most 64 consecutive seven-word rows, the API limit on
one expression. A calculation can start anywhere in the session table.

## Margin trimming

The K resolver allocates and retires stack frames and edge slots from two
exclusive u32 buffers. Begin with zero-filled storage, pass the container
row, and keep both buffers private until completion. K picks the next
parent key and child ordinal. The bridge fetches that exact child and
echoes the request with its fields. Rejection of a stale reply or a short
loan preserves the pending request. A capacity return names the required
word count in both buffers. Extend and zero the tails before resubmitting.
Only a successful return publishes the edge length. Failure publishes
nothing. Dropping the two loans cancels a traversal. The physical buffers
and final Rust Vec belong to the caller. See [trim.lsrk](trim.lsrk) for
the protocol and [the bridge](oracle/adapter/trim.rs) for a consumer.

The fixture preserves the request order and complete edge list of each
resolution, including duplicate visits. It covers the two feature tests,
a directed matrix and seeded trees. Each row has a request triple, node
metadata and borrowed style bytes. The Wasm driver checks each credential
and the entire live state before and after a capacity refusal. The native
private test interleaves opposite traversals and retries a short loan.

## Vertical flow

The K placement pass maps direct static positions and child offsets, then
forwards descendants in list order with their true physical parent offsets.
The host loans immutable node and style fields. It retains unchanged static
alignment fields and applies the resulting point and containing-block
updates. K sizes the output before publication. A separate pass computes
scroll reachability and overflow using the API graph and scroll services.
The layouts are documented in [vertical.lsrk](vertical.lsrk).

The unchanged block and parity tests made no vertical calls here. A separate
seeded driver runs 500 placement and 504 overflow cases on stock Rust and
through the native adapter. Compare the extra trace by its own digest.
Two Wasm runs check truncation, short capacity and exact capacity as well.

The 2,146 lines of harness code and 340 adapter lines in oracle are excluded
from the port. The remaining frame methods in geometry.rs are in progress.
