# Clock port observations

## Numerical and text boundaries

The private Rust frame function multiplies by 1000 before dividing by
60. Reordering those operations loses a bit on some frames. K converts
the upper half of the unsigned frame count by shifting right with a
sticky bit, doing a signed conversion and doubling. The cases around
0x8000000000000401 distinguish it from truncation. For the reverse
conversion cp_clocks_unsigned splits a saturating cast into signed halves.

The 141 format vectors compare exact English display text, reservation
bytes, instant validity and relative deadlines. K uses num's civil dates
and English names and base 007 for text and libm. The generated math
stream checks libm 0.2.16 and measures the platform library separately.
Result NaNs compare by class. Signed zero and all other results compare
by bits. Rust Display keys collapse NaN payloads and distinguish the
two zeros. A deadline comparison with either operand NaN never triggers
a clean node.

With overflow checks enabled Rust checks the day-number addition inside
civil even for wall clocks. Taking the absolute value of i64::MIN has
the same policy. K classifies the first fault and completes the
candidate with wrapping arithmetic. Before applying effects the
adapter executes one corresponding integer operation on a black-box
operand. This uses the crate's overflow setting. The optimized driver
crosses both overflow settings with both debug assertion settings,
checking the original civil and english code, the formatter and the
staged text or panic message. The live probe catches a panic and
observes the old deadline, text presence, context and role.

There are no f32 min or max calls here. A synthetic f64 due reduction
can expose different zero signs on a tie. The private K test chooses
negative zero. Rust's optimized iterator over the map on this x86-64
host returned the second zero for either order. The public stage never
produces a negative-zero due value. It adds a nonnegative delay, or
subtracts a nonnegative remainder after adding 1000. Exact cancellation
yields positive zero. Timer cutoff ties only enter beat comparisons.
The private test on artificial rows does not establish a portable
Rust tie rule.

## State and memory

The session holds a reference to a CpLiveStore. Its arenas keep the
immutable sorted prefix, presentation bytes and name key. Sizes and
contents come back as loans for the next candidate. Each candidate
is a separate owner, so dropping a failed turn leaves its predecessor
intact. One K bank holds both the head and all name continuation pages.
Each page receives at most 65,536 bytes of the joined name, including
the single locale delimiter wherever it falls. A caller can replace the public
context before staging without changing that old key. After the new
key ends, at most 704 more bytes matter for the numeric suffix. That
space covers two signed fixed-point f64 values including subnormals
and three delimiters. K compares chunks without assuming scalar
boundaries. Public names are already valid Rust strings.

The timer owner holds committed and pending rows in one arena. Lowering
precedes the reset. A batch borrows the evaluator selected by K for
site 4, reads each previous slot, stages the new key and words, then
seals. Publication is one K call. Dropping an uncommitted batch
discards it. Between action calls only the armed bit and next deadline
are mirrored to Rust for the surrounding hooks. The Image module
selects sources, searches staged ids and orders read subscriptions.

The K live prefix
contains 13 words and 320 bytes per candidate, plus one count word.
Effects need up to six additional words per slot. The retained set has
at most 65,536 entries. K caps incoming ids at another full generation,
filters already retired ids before insertion and prunes implicit
ancestor removals before publication. A repeated write does not reserve
another permanent slot.

Each digital search tree edge selects one bit of the id. At most 64
edges separate any two distinct keys. A removal promotes a descendant
leaf and relocates at most one physical slot. The reverse prune cursor
never revisits a moved row. At publication, six stable byte passes
order generations and then the 16-bit slot number. A final permutation
moves the payload. Sorted snapshots skip the radix passes. Published
lookups use binary search. Index scratch occupies the last 16 bytes of
the 64-byte display area. The longest date fits in the first 48 bytes.
Reservations have a separate 256 bytes. Even the widest timer model
uses at most 11 times 22 bytes plus ten separators.

The original 15-turn trace now has 27 additional turns. Comparing the
stored duration shape and reservation bytes revealed a difference that
a mutation flag alone would miss. In Rust the previous reservation key
can start with the entire new key plus a slash even after the time zone
shrinks. K compares the delimiter and numeric suffixes using base_display
only when the locale/zone string shrinks. It keeps the old shape on a
prefix match and still recomputes the reservation for the changed key.

## Verification and limits

The group manifest selects the three production fragments. The parent
provides the shared schema, base text, number, fields, libm and num.
The standalone join includes local unmodified vendor copies and removes
the number import once the declarations are in scope. No Rust is
needed to construct K. With compiler 3214567e the entry verification
approved 649 of 1,204 sites. The ten-module static build approved
1,358 of 2,645 sites and retained 1,287 checks. The change in entry
totals follows moving text out of the concatenation into its own
imported module. Its 39 approvals are in the static build. Verification by itself
does not establish the behavioral results.

The original loops can stop making progress when adding one to the
beat counter leaves it unchanged or when the interval is zero. K keeps
a nonprogress guard, returns positive infinity and refuses the repeating
step with ClockOutOfRange. No successful Rust result exists for a loop
that never terminates. The probe driver bounds child execution. The
mutation sample uses seed 41 on each implementation file. It samples
conditions first and does not exhaust all source changes.

The external session still supplies temporary buffers. The typed evaluator steps, Scope read loan, Turn and
Names calls and Rust carrier Clone and Debug remain external. The shared K writer renders the complete timer boot message from
the leaf and outermost-first question and reader frames. The oracle
checks 112 errors at zero, short, exact and spare capacities, plus
malformed records. It compares escaping and invalid UTF-8 on the same
1.5 million inputs as the formatter. The destination grows only on
CE_SPACE and is capped at u32::MAX. No larger output can be returned
by this interface.
The generated owner limits individual byte loans to i32::MAX. The
large-context probes cross multiple pages without allocating gigabytes.
No allocator exhaustion, multi-gigabyte timer key, no-std build or
fully K session was tested. The shared timer bridge asserts successful
owner transport for trusted rows. Recoverable failures from a failed
host allocation are outside the evidence.

## Timing

[Samples](baseline.txt) include an ascending erase after a descending
insert, plus a separate ordered publication. The old library took
3.06 seconds to insert and 3.45 seconds to erase 4,000. The rebuilt
library took 3.32 ms and 2.04 ms in the recorded run. It also handled
65,536 inserts, publication and erases in 46.3, 28.2 and 58.8 ms.
The BTreeMap comparison holds a boolean and omits the clock payload.
This tests scaling and offers no general speed claim.

One warm-up and nine alternating pairs of 500,000 virtual frames
check equal sums of result bits. Median Rust time was 1.07 ms and
median K time was 3.36 ms. Rust can inline the operation. K crosses
the generated ABI for each frame. Peak process RSS was 30,620 KiB for
both paths together including the large directory. This was a busy
shared Linux machine with no per-arm memory isolation.
