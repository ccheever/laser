The oracle compiles the actual Record accessors and opcode declaration
with validate, the backing policy and the pinned segment expressions.
The million generated record inputs have the declared opcode arity.
Unknown and malformed inputs also have fixed cases. Grapheme boundaries,
list decoding, the retirement queue and synchronous shaping remain
outside this group. The shaper still receives Rust-owned run slices.

The first new replay checks run, settlement and recording decisions on
seven verdicts. The first challenge stopped with `AssertionError: verdict==3`
because two functions now handle stale generations. Scoping the seed to
the post branch restored the check. 339 cases pass, including eight
refused seeds and six skipped entry points. In the first seven pairs for
one million bitmap admissions, median K time was 1.884 ms versus 1.479 ms
in optimized Rust, with median peak RSS 2,080,768 bytes for each. See
[raw samples](bench.json). K pays for the binding. Measurements on this
shared machine do not support a speed claim.

The sealed-list pass uses whole functions from exact-canvas and exact-num.
The first standalone run reproduced 106 Rust list cases plus the header
order and a private capacity probe on all four targets. The comparisons
include mixed invalid records in one list, ordering across lists, offsets,
six operand bit patterns, zero padding and complete diagnostics. The host
lends the wire buffer. K allocates a private command arena and publishes
only on success. The scratch adapter adds a constructor for the private
Record.raw field. It lends K-checked bytes without decoding the list again.

The minimum-content replay uses the exact-text engine grapheme and
line-break scanners, exact-text-tables Unicode data and snapshot 007 UTF-8
validation. The 74 cases compare callback order, each style and byte span,
the count including doubled callbacks, and width bits. There are six
original word workloads and 68 cases for multiple runs, empty strings,
nonbreaking or forced breaks, emoji, soft hyphens and invalid answers.
The Rust host resolves style indices and executes the platform callback.
The input contract follows the only production caller in apple/src/text.rs,
where the run offsets name the corresponding request strings in the slab.
The first run on record slices failed with LSR0107 on take. Passing a
checked job limit separately restored all 182 tests on four targets.

The worker trial joins the shared frame and retirement declarations and
bodies only for the persistent owner. Portable consumers use the original
modules. As in directory and layout_graph, a live owner retains arenas
across calls. The worker holds the recorder ID through Full, releases
on success and clears on disconnection. A native driver checked 1,024
seeded schedules including exact acknowledgement checks, repeated
settlement, counters and destruction. Shared frame publication separately
ran with truncated capacity, rollback, an engine error and a stale loan.
An initial Wasm build refused public functions taking arenas. They are
now private operations within one invocation. The worker uses native
owner bindings only.

The roster reader uses the JSON string decoder and strict escapes from
base snapshot 007, plus a local array-of-strings visitor. It rejects
malformed JSON before publication. It currently lacks serde_json error
wording and source positions. Registration and application-specific
projection remain separate. The engine provider must still supply the
decoded plan and surface strings.
