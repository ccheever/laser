# Flex item experiment

The [item comparison](oracle/item-samples.csv) rotates four arms over
20 pairs after four warmups. Every arm constructs 16,384 items, supplies
content, reads the target and checks the same checksum. The control
duplicates optimized shipping Rust. The matched arm keeps Rust item code
and uses the same K geometry adapter as the port. The K arm includes the
projection and return copy on every operation. Median paired time ratios
were 12.18 against shipping Rust and 2.79 against matched Rust. The middle
ten pairs ranged from 12.03 to 15.92 and 2.74 to 2.82 respectively. Both
Rust-facing Item types occupy 200 bytes. K's packed edit buffer occupies
220 bytes. Input projections and generated binding temporaries add to it.

The [integrated comparison](oracle/item-edges.csv) runs the unchanged
share_edges release example in fresh processes with repeated Rust as the
control. It exercises both dispatch modes. Median paired time was 1.50
times shipping Rust, with the middle ten pairs at 1.05 to 1.88. Median
peak RSS was 4,210,688 versus 4,120,576 bytes. Image sizes were 982,640
and 948,368 bytes. The machine was shared and the duplicate control was
noisy. These results do not support adoption. Keep shipping Rust.

The K implementation carries a bounded cursor instead of recursing into
the tree. The observer asserts the same requested parent, ordinal and
sequence of generation-qualified writes as Rust. Eager input projection,
including heap copies for small getters, is a cost to isolate when the
caller can keep the row in K. The matched comparison still includes Rust
object reconstruction. It cannot predict a fully K-resident frame. Profile
that frame separately and repeat both comparisons before any adoption.

One compiler friction was a Lean cutpoint on the grid loop. Naming the
track count before the loop preserves its value and passes verification.
Another was signed shifts. The ABI now splits the two's-complement margin
sum through u64. Neither change needs a language extension. The lane
prohibits external review. The three design seats remain open.

The initial dependency fixtures set a percentage read together with an
available block read. A changed disjunction survived. The last observer
test isolates each source of a block dependency under both definite
and indefinite block constraints. The group gate regenerates the rows
from the unmodified test inputs and seven added probes. The adapter runs
only the original suites. For a probe with a nonexistent frame answer
the contract requires a precondition trap. The Wasm caller explicitly
checks the error code on short buffers and bad answer tags.
