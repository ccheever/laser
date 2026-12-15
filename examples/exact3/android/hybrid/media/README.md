# Android media

See the [public interface](../README.md) for all names. The three
tail writers consume a snapshot loan, node masks, changed IDs, removed
keys and the prior live IDs. K selects the records to retire or send,
orders them by node and publishes a new live set with the tail bytes.
The caller discards an undersized draft and retries with larger loans.

The readers borrow frame bytes and return a flat projection of AhTail
and its rows. Video strings are spans in the original frame. Vector
overrides follow their owning rows. Transforms carry the six original
binary32 bits, including the implicit positive zero for an absent
angle. Video requires exact exhaustion. Vector and transform readers
allow the next tail to follow.

The symbol entry borrows the name and writes the resolved Material
or inline icon into caller storage. The href entry sequences the
session fence, dialog guard, engine lookup and fallback press.

## Publication and refusal

The indexed snapshot loan has twelve header words. They carry the
whole-frame bit, host scheme and scope bypass, target kind, side-table
and node-table numbers and six lengths. The six regions are sorted
snapshot rows, old live IDs, changed IDs, removed table and ID pairs,
node and mask pairs and child IDs. Each snapshot row has eighteen
words. After the node and kind come parent presence and ID, scheme,
child offset and count, side-row presence and ten payload words.
Video lends its source bytes separately. Changed and removed IDs
retain the original revision order.

K requests four scratch words per row plus one per child edge and a
stack sentinel. The first region returns membership in bit zero,
publication in bit one and retirement in bit two. The rest holds
visit stamps, a traversal stack and the stable merge buffer for SVG
sites. K retains the last visit at each relative site in its
ordered output. A zero-byte result can still replace membership. The two
highest u32 values mean malformed loan and short storage respectively.
The caller discards the draft in either case. Decoder zero means
malformed wire. No image or URL is fetched by these functions.

The session lends three independent banks to the [K node set](../EXPORTS.md).
K merges the previous live set with event keys, supplies the sorted
snapshot requests and publishes membership only after a successful
encode. Flight reset calls the same K clear operation. Rust converts
typed scene data and loads the requested rows. For vector paint it
also lends the provider's complete structural node list and the keys
of its VectorPaint table. The order of these two input streams is
irrelevant. K walks child links and resolves parents and scopes.
The href adapter makes the engine and dialog calls requested
by K. The symbols adapter lends growable storage and returns a String.

## Checks

Run `./media/check.sh` from the crate root. Capture observes the
original Rust entries and their results and retains distinct calls in
a deterministic order. Each encoder vector carries the incoming live
IDs and the expected outgoing set and bytes. A separate generated
comparison exercises the four readers on a million inputs each.
`./media/check.sh bench` prints Rust and K nanoseconds and input bytes
for 100,000 vector decodes in each of nine pairs. The Rust decoder
materializes owned collections. The K decoder reuses a word loan.

`./media/check.sh audit` repeats the mechanical samples. Changes to
the four tail files run every tail and href comparison on Wasm.
Symbol edits use the full module. The main differential and directed
changes always use the full graph. The symbol provider uses the
kernel schema and the SVG parser, including exact-num and the colour
helpers. The join selects the original schema suffix helper and SVG
storage sentinel from their full source files. The two text files
from num and svg-parse are named num_text.lsrk and svg_text.lsrk here
to keep the base text import unambiguous. All provider copies are
unchanged.

## Size

The implementation has 441 lines of K. Rust adapters use 325 lines plus the shared 34-line binding.
The Rust comparison and boundary modules use 400 lines. The group
driver adds 162 lines of Python and ten shell lines. The 293-line K replay is
counted separately from the implementation. All counts exclude
generated bindings, provider copies and the shared crate driver.
