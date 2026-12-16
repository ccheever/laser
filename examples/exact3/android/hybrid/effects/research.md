# Session effects

The reference clipboard tests and extra mount changes produced 87
operations. The native and Wasm release builds use the clipboard
writer and size limit unchanged. K clears the FIFO and retires the
single outstanding writer on a mount change. It preserves the ticket
counter. Nine of the first 32 mechanical edits survived on capacities,
queue compaction, writer refusal and counter exhaustion. The extra
K-only loan tests refused those nine, including the exact fit where
the head must stay put.

The HTTP check initially had 11 survivors in 32 trials. Descriptor
lengths at and above u32::MAX now exercise all eight overflow messages
without creating multi-gigabyte inputs. The one equivalent edit is
in mutation-survivors.tsv. The K-only admission error -2 for inconsistent
loans is separate from the public Rust error strings. Public frame errors
take precedence over missing output storage. The replay's combined
codec dispatcher failed the Lean cutpoint check even with a named loop
bound. A separate decoding check passed.

The seeded Rust differential compared a million calls each to request
and header encoders, response decoding and preload eligibility. Of the
million decodes, 510,797 succeeded and 489,203 produced the same error.
The sample includes all byte values, empty values, UTF-8, cuts, unknown
counts, duplicate headers, GET case changes and requests with bodies.

[Timing](oracle/bench.tsv) alternates 100,000 three-pair decodes in each
direction after one warm-up. The two columns after the round give Rust
and K ns. Both materialize an owned Rust vector. The K adapter additionally
lends 4,096 stack bytes for offsets and 128 for the error. This deliberately
measures the cost of the boundary. It was slower in every pair.

## Deadline ownership

The arm's engine stamp is an opaque Copy type with a private field.
The adapter keeps that engine-issued handle for the duration of the
session. The twenty K words include the only presence flag, engine
session and generation, token, tolerance and both times. On a post
the adapter materializes ArmedDeadline from these words. Clearing
presence makes an old handle unusable. The clock callback reads
nanoseconds relative to one Instant. K performs the Duration conversion,
suspension accounting, fallback, clamp and early restoration.

The isolated clock capture uses the original clock with fixed instants
and cumulative offsets for 96 readings. The first replay reported
12/13 because a private test sent the bits of 1.0 into the new
nanosecond input. Correcting that input to 1,000,000 and testing short
storage and retry gave 15/15 across all three builds. The engine sample
in captured wake traces is already in milliseconds and uses the manual
override. These observations cannot establish real Android scheduling.

## Launch dependencies

The loader port now supplies launch, routing, derivation and the plan
decoder. vendor/loader preserves its three manifests and source paths.
The adapter uses its typed carrier constructor in a scratch copy of
exact-plan. The loader's full request API strips the origin. Android's
bare URL API calls resolve with the original input. The scratch carrier
therefore passes the original URL in bare mode. All three K providers
have independent symbol prefixes to coexist with the joined hybrid
release. Their separate Wasm builds establish compilation only.

## Pending requests and cancellation

Transport stores one pair of byte and span loans per pending request.
K writes both after validating all text and capacity. The adapter no
longer clones PendingHttp into a map. K determines which independent
loan slots to drop, including a completion before the first dispatch
that retires the exchange but leaves its request available. The first
abort of an already dispatched request appends its id to K's FIFO.
Two additional private tests exercise all four states and short loans.
The first 32 HTTP codec edits left one equivalent decimal case switch.

## Local operations

K now selects the mutation and module rows by name, maps a live
sequence to its capability slot, issues the permutation for retaining
opaque loans and owns an ordered directory for scripts. The driver
uses that directory when a Promise issues multiple requests and when
a completion resumes it. It lends engine capabilities and Ibex objects
as opaque slots. The Plan value provider decodes samples in K and
returns postorder events. The Rust glue constructs the public Value
variants from those events. The provider sources are the loader's
plan closure plus the value store's shape and bridge files. The VM's
Promise execution and the enclosing pump remain host calls.

The isolated test set includes slot removal, duplicate admission,
pruning, repeated names and refusal text. No original hybrid fixture
exercises multiple simultaneous Promise continuations. The slot
probe is a private control and cannot establish end-to-end equivalence
of that VM path. Name projection copies table text on each call.
