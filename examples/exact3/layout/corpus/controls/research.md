# Control pages and measurements

Run `./controls/check.sh` from the corpus root. The page ABI uses ordered
open, text and close events. Spans contribute content without consuming
a measurement index. Properties and extra declarations remain in insertion
order. Text between children survives in place. Unlike document HTML,
control text keeps newlines literal and escapes U+200F. The K renderer
shares the styles declarations and emits extras from tags, signed layout
units and raw floating-point bits. The adapter retains the Rust templates.

The comparison includes 3,746 controls from 16 families with 13,326
measured boxes and 65,536 synthetic pages and frame sequences. It compares
the browser client to Rust on a million generated values, including bad
types, extra coordinates, out-of-range units and bad units in short rows.
It also checks a million byte suffixes, interval unions and axis extents.
The child adapter still uses serde_json to read and reserialize Values.
The K comparison is specific to a frame in that canonical representation.
Neither malformed outer protocol nor live transport is claimed.

The independent offline runner executes six original test bodies against
the control overlay. It keeps the original capture digest as the reference.
In the crate check the capture group also supplies hashing. Only the
frame rendering helper changes in the control tests for the independent
run. The suite never requests a fixture refresh.

The first replay tried a three-byte marker on short text tails. The length
guard fixed the trap. A union mutation exposed an untested upper bound
that grows in the second rectangle. That case now runs with both orders.
The unsupported live child and incomplete K solver dependencies are in
the lane blocker log.

The supplemental sample rejected all fourteen changes after two added
checks. The second check supplies a one-byte output for each intrinsic
dimension prefix. An unsuccessful write must stop the helper immediately.
