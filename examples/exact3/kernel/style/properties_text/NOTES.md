# Properties and text interface

## For the lead

This group uses the schema image selected by roles, the numeric
helpers of effects and the vendored schema fonts and text
algorithms. Use the declarations from oracle/provider.py once.
The metric requests from controls still need the caller's active
column. The tree can use ks_pt_update with its own value handles.

On 2eb275736a the storage coverage table has its header and zero
data rows for twelve assignments. Please restore the twelve storage
rows and refresh SEAMS.tsv against physical file lengths. The parent
groups() check stops with `AssertionError: storage`. The group check
uses GROUPS.tsv in order and validates its own paths.

Projection uses the published projection and font_rows selectors.
Please extend shared/linked/mono.lsrk with a target-aware measurement
entry accepting positiveTie. It should write meta[13] as 1 on arm64
and 0 on x86-64. The thirteen-word entry preserves its Arm semantics.
Please expose typed schema TextRun, TextStyle and Paragraph loans and a
way to traverse the inherited StyleProps callback in K. The current
row interface consumes one borrowed source at a time. Rust still calls
the consumer's FnOnce closure, supplies typed fields and lends text.

The property table uses KsPropList, KsPropEntry and KsPropValue.
The Rust enum still exposes a SmolStr by value. Please supply the
typed immutable text allocator with share, release and a scoped
Rust loan or conversion preserving clone pointer identity. The
current KsText offsets and hold counters cover K-owned data only.

For the property loan, a successful retain must keep the same backing
pointer past removal from the list and drop of the first clone. Expose
a generation-checked text handle, byte length, retain and final-release
operations plus a typed borrow scoped to the owning property. A handle
alone cannot construct the public SmolStr variant. The tree and wire
clients can already use the sorted slot operations below.

For the text loan, the missing iterator should accept the four requested
mask words and return a pinned snapshot plus four selected words for
each parent in callback order. It needs an end result distinct from
an empty mask and release after each take. The typed run loan needs
the UTF-8 pool, one KsSpan per run, its style and edges, optional box
and alignment, plus paragraph and offer. See oracle/fields.inc and
oracle/pack.inc for the exact field order. The current projection and
metric selectors themselves require no changes.

When generating a sibling API alongside types.lsrk, please change
shared/vendor.py to import the frozen records by name from that file
instead of including a second definition. oracle/imports.py contains
the byte-identity check and the scratch-only substitution.

## Ownership

The two mutable arrays of ks_pt_update hold keys and opaque
payload handles. The live prefix has count elements. Sorted
unique keys are an invariant of the owner. The new handle must
be owned or freshly retained. All ones in the handle field
means remove. The low word of the result transfers the displaced
handle, or all ones for none. The high word gives the new count.
An all-ones result refuses an invalid count or short capacity
before either array changes. A replacing write can use a full
array. The owner releases only the live prefix at teardown.

ks_pt_pool_write splits the slot array at the live count. Up to the
allocation watermark the suffix holds retired slots in reverse removal
order. A put returns the slot to fill. A removal returns the slot to
take. A missing removal returns SC_NONE. Clear retires the whole pool.
ks_pt_entry lends the selected KsPropEntry for reads and iteration.
The host owns the storage for public Rust payloads and applies the
returned slot transfer. It never sorts or searches the slots.

The bridge presents borrowed keys to ks_pt_position for reads.
The high word says whether the low word is an existing slot or
the insertion point. The property enum's ALL table cannot be
indexed by raw discriminant. Repack the opaque typed payload
with its original key, then check that K paired it correctly.

ks_control_default_control_size uses the box_controls selector.
Supply the active column from the current host context. The two
returned words are the final x and y dimensions in binary32.
ks_control_choice_copy receives the two string loans. It publishes
a KsChoice using the caller's independent value and label buffers as
slots zero and one. SC_NONE refuses either short loan atomically.
ks_control_limit_text returns a KsSpan in bytes into its input.
ks_pt_label counts the complete required length even
when only a prefix fits. ks_pt_sanitize requests a panic for invalid bounds
when called with a result slot. A missing slot also fails.

ks_pt_edit produces start, old end, new end, old length, new
length and changed, in UTF-16 units except the last flag.
ks_pt_resolve rewrites ordered (start, end) pairs, marking
discarded ranges with zero. Any valid end is positive. Each
surviving pair has its original name slot.

ks_pt_run_offsets checks the byte lengths, UTF-8 and total extent
before committing the run table through ks_monospace_run.
ks_pt_measure takes concatenated UTF-8, thirteen paragraph and
font words, an optional tie-rule word and twelve words per run. See oracle/pack.inc for
field order. Run ends are absolute byte offsets, nondecreasing,
on scalar boundaries and covering the entire input. Empty runs
are valid. Supply a mark byte and one f32 of word storage per
byte. Status 2 indicates a malformed layout or insufficient
space. Status 0 means default metrics. Status 1 publishes width,
height and first baseline. No borrowed scratch survives return.

ks_pt_enum and ks_pt_name use families 0 through 3 in order of
decoration, snap type, snap alignment and touch action. Name
spans refer to the family spelling table. ks_pt_flags returns
axis bits and strictness for snap types, two bytes for alignment,
or pan id and pinch bit for touch. Font pairs are big-endian tag
values followed by unsigned values or float bits. A parse status
above 16 is a schema refusal. ks_pt_font_error supplies
the exact bytes. Rust checks the returned string against the public
static str before lending it.

## Text projection

ks_from_style_rows_request supplies the four StyleMask words. Use
ks_from_style_rows_take with an empty mask to start an independent
snapshot and four words for each successive parent. The 47 words in
oracle/fields.inc are twelve text values, eleven paragraph values,
eight axes and sixteen features. Each pair has the tag in the low word.
ks_from_style_rows_finish consumes the unresolved height tag and uses
the final font size and direction. Finish once before publishing.
