## For the lead

No change to the shared declarations. Append queue/join after events and
content. Recording guards and the packed log layout are private to queue.

`gc_sim_input` takes one canonical event and, for Pressed, the concatenation
of counted buffered presses and pending events. Status 1 means before
now, 2 means press limit, 760/761 are development refusals. Status 4
requests argument decode and 6 requests a content edit. Run
`gc_queue_finish` with that result before publishing. Status 3 means
arguments refused, 10 means the debug ignore fault, and all ones means
an invalid loan. `gc_queue_position` returns the Events insertion word
unchanged. Use the high word for the decoded handle. Events owns tick
admission and the consumer must use its successful argument count.
The check uses Events and Content through the lead data join.

History should retain an independent pin on the published log for a
checkpoint and call `gc_queue_may_restore` before applying anything.
An active recording reinstalls that log filtered by `gc_queue_retain`
at the confirmed tick. Keep live serial and next_generation. Open and
load start with zeroed GcQueueOwner. Actions 1 and 2 move the pin between
guard and owner, action 3 drops the attached pin and action 0 leaves
the live root alone. Action 4 means busy and 5 means exhausted. A
detached guard owns its parked pin through drop.

## Combined validation

The lead join at 9a723f226 included the four queue paths among 140
sources. `laser check joined.lsrk` passed with zero diagnostics.
The separate `python3 ../oracle/ledger.py --groups` stopped before
queue with `AssertionError: ('delivery', '378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe')`.
The root evidence still names dc92ac9b and the current pin is 2f0700f0.
Queue validates its own seven paths against GROUPS.tsv, the pinned Rust
file lengths and the local K sources in oracle/evidence.py.

## Queue publication

The publication call takes the operation completion, ordered ticks and
tags, current decoded count and two detached u32 handle arrays. Reserve
one spare element per insertion. Handle n means the new value when the
old length was n. Zero status publishes the first events and arguments
entries, leaving the argument table alone when arguments is zero. Apply
the trace and refresh flags from that same result. A failed completion
publishes nothing. Never retain a handle beyond the provider loan.

History may split the packed log between rows. gc_queue_page consumes
one complete row and returns a payload span or a pending cursor. Thread
remaining through the pages and call gc_queue_end once. For checkpoint
cuts use gc_queue_trim with inclusive true on release and false on
restore. Check confirmation before moving a live pin. Use gc_queue_charge
for cumulative u64 bytes. No change to frozen layouts.

At aa1a78cb3 the previous aggregate receipt mismatch cleared. The
170-source join checked with zero diagnostics, and the standalone
queue projection matched the version from before this merge.

## Loan sizes and guard construction

After a successful gc_queue_begin, obtain the attached guard with
gc_queue_new_guard. For set_args and send call gc_queue_frame_loan
before allocating. Zero refuses the request. The wider gc_queue_frame_size
returns the mathematical byte count even when the writer cannot represent
it. The writer reserves the all-ones word for failure. Handle tables
return a separate status so they can publish a full u32 count.

## Typed provider loans after the independent audit

The byte APIs remain available with their existing signatures. For
typed admission use gc_queue_request and supply only the first ten
topic bytes. Check pending message prefixes with gc_queue_capsule_topic
before beginning a capsule lease. Use gc_queue_stamp for typed message
and argument constructors. The live queue needs no contiguous byte loan.

Use gc_queue_search on the ordered table length. While lo differs from
hi, lend the tick at probe to gc_queue_reply. Insert at lo after the
last reply. Repeat on the decoded table only for argument events. The
first probe is the last row, making an append a single reply. Query
gc_queue_effects for tracing and pause refresh. A typed page pairs a
gc_queue_trace header with the pinned event. Pass an empty byte body
for that header and give gc_queue_pinned_charge the canonical size on
a usage query. All declarations remain local to the group.

At e648adcf3 the aggregate joined 189 sources and checked with zero
diagnostics on 9d7587d8. The archive ran the standalone native64 and
wasm32 builds with RUST_TREE unset. No shared change is requested.
