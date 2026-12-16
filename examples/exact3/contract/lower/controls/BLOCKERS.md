# Control lowering

## Friction

Direct linking with rustc and a search through only rlib directories
gave error[E0463] can't find crate for contract_lower. Cargo 1.100.1
builds the example with all transitive artifacts in the scratch workspace.
I stopped the obsolete cargo build (-15). No compiler change needed.

K slices cannot be returned. I use q.tail(p+9).take(q.read_u32_le(p+5))
for borrowed text. A lifetime-bound view result would avoid repeating
the length and offset expression throughout the policy code.

## Non-byte arena loan

On 335a4d45 the projection for tags::rows failed to build

    native
    controls.lsrk: K line 4777: [LSR0107] unknown Arena method `as_slice`

    fn example() -> u32:
      var args: Arena[u32]=arena_new(0)
      return args.as_slice().len

I wanted to lend the sequence of u32 triples to cl_tags_rows. Instead
reduce the only choice-dependent question (nonreset outline) while
walking and use a local three-word projection for the other cases.

## Friction continued

A new K local called out gave LSR0002 expected binding name, found out.
I wrote var output instead. A clearer reserved-word diagnostic would help.
Focused mutation replay failed LSR0202 on the unused ClDiagnostic and
ClOperand imports after pruning unrelated declarations. Generate the
import list after pruning. I would prefer an option to import only
record names actually needed by the selected fragment.

Two different attribute occurrences can name the same span. A span alone
cannot identify which producer projection supplied the failure. The
recorder now tracks the beginning of the checked list. K can retain an
offset in a generation. A typed borrowed subtree with stable occurrence
identity would avoid rebuilding a byte packet on every adapter call.

## Shared assembly at the earlier revision

At 549c1a092f the unmodified root oracle/groups.py assemble() raised
ValueError on groups/vendor/color/common.lsrk differing from
warnings_content/vendor/color/common.lsrk. The controls copy matches
the parent. Aligning the color inputs in a diagnostic scratch join
also exposed duplicate MOTION_VELOCITY_WINDOW in graphics and groups.
The sibling manifests and shared assembler are outside the lane.
A separate join without warnings_content or graphics passed laser check
on 410 files. No shared file was changed. See controls/NOTES.md.

## Integration update

The lead now resolves color and motion through shared provider paths.
Controls uses those exact color and motion files and the published
libm dependencies. The earlier assembly conflict is resolved. The
audit found no incorrect control result or missing policy body.

The 553-file parent assembly on 03cc742837 with the controls changes
passed laser check on Update 7 with zero diagnostics. The standalone
test driver also verifies both the parent vendor and base snapshot
bytes before compilation.

## Friction with large private inputs on 3214567e

The syntax protocol uses absolute u32 byte offsets in a single typed
occurrence tree. A Rust field or the sum of several fields can exceed
the maximum offset. A minimal representation of the old failure is

    let end = u32::try_from(1usize << 32).unwrap();

The K side has the same width even if the Rust end is widened.

    pub fn packet_end(q: Slice[u8]) -> u32:
      return q.len

The private adapter now streams long fields for operations 2, 3, 26
and 27, in addition to the public picker windows. It sends UTF-8 parts
with u64 state to K and stores only a bounded spelling for the decision.
The generated test uses repeated loans for a stream of 4 GiB plus three
bytes. One projected occurrence tree must still fit a u32. A single
larger atom for another operation, an aggregate tree exceeding that limit
after projection, or a reply exceeding it still needs a wider protocol.
No stock test or audit input reached this case. I would like a segmented
read-only view indexed by u64 with the same subview bounds as a slice.
Diagnostics quoting arbitrary input also need segmented output or a
tape of borrowed source ranges.

## Parent assembly at 31a620780c

The optional unmodified 636-file flat assembly fails with eight
LSR0102 diagnostics for missing Plan and kernel style entries in
collections. Applying the collections parent helper alone leaves two
duplicate imports, each reported with LSR0202 and LSR0203. The scratch
check passed after verifying the params equivalents and removing the
two redundant imports. See NOTES.md for the two changes the lead can
make in the parent runner. No controls function or shared type failed.
