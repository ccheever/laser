# Generic expression machine

## Scope and ownership

[observed] At the Exact3 pin the standalone package is vm-extract.
The only imported item in its Rust implementation is exact_plan::Opcode.
The generated plan code assigns the wire byte in declaration order. The
[vendor copy](vendor/plan/records.lsrk) is plan/shared/records.lsrk
unchanged. Its PlanInstruction holds the decoded result. The plan port
has no complete named K Opcode enum. [Local constants](opcode.lsrk)
name every byte. The Rust harness regenerates the wire list, and a K
test compares every constant. No parsing or floating-point algorithm
is defined in this crate. The value provider supplies arithmetic,
UTF-16 comparison and concatenation just as the original Val trait does.
The small Host and Val implementations in oracle are test inputs.

[observed] The K owner keeps five arenas. Two hold operands and locals,
one holds frames, one holds output shared by nested callbacks and one
holds comparison paths. Every frame delimits the previous operand and
output suffixes. This avoids allocating a new caller stack per item.
K returns the two ranges for each saved frame directly. The adapter
no longer walks the frame stack backwards and reverses it. A comparison
pair records whether to request a slice item or a child of a value. This
removes synthetic list roots and handle arithmetic from the adapter.
K checks each push. A failed allocation aborts the session, distinct
from a VM trap. Session destruction releases the arenas. The concrete
values and extents belong to the caller. The Rust adapter holds those
handles until call completion, clones values at the boundary, and
serializes the public machine image. It implements no dispatch or
structural comparison. A native call with many transient values can
therefore retain more memory than Rust's direct evaluation. Clone and
destructor timing for types with side effects is outside this evidence.

[observed] The hardest failure cases were the first and subsequent
callback charges. An initial failure after taking the caller stack
discards it without publishing the new frame. A later failure leaves
the incremented frame, collected prefix and truncated locals. K issues
the charge before asking for an item. A failing roster call keeps the
arguments, while a failed record construction has already consumed its
fields. Equal checks no siblings after a differing pair. Unequal lengths
produce false even when the first items have incompatible kinds.

## Evidence

[observed] [check.sh](check.sh) produced [evidence.json](evidence.json).
Both source files reached rung 2. The native owner passed Lean replay
at 200/255 sites with 55 residual checks. The portable Wasm replay
approved 230/293 with 63 residual checks. These counts cover different
entry units. The original Rust extraction theorems do not transfer to K.

[observed] There were 24 leaf pairs in the first slice. Reversing the
boolean decision failed its replay. The broader client exercises 211
equal, 39 equal_items, 781 exec, 50 step and 53 run cases. It includes
128 seeded instructions, all 61 opcodes, all 21 trap variants, nested
callbacks, retry after Pending, 196 binary64 edge cases, malformed
frames, a depth-150 comparison and a 140-element map. A missing fetch
leaves three nested callers with distinct saved stacks and output.
The 1,134 Rust answers include ordered Host calls, effects, remaining
credit and the public machine after success or trap. The stock answers
are independent of the K run. The 1,995 session traces are adapter
observations including empty constructors. We recorded them only
after matching the Rust answers. They test the exact boundary protocol and carry less independent
evidence than the Rust comparisons. Optimized native, checked sanitizer
and Pilot passed 38 tests each. Node replayed every session on Wasm.
The native owner is target-specific. Wasm uses the same exchange logic
with local arenas.

[observed] All 31 directed K mutations and seven adapter early returns
were rejected. In an exploratory opcode sweep, 27 of 121 literal edits
survived because contiguous ranges share a decision. Testing every wire
identity closed that gap. An exploratory machine sweep was discarded
when an intermediate Python syntax error invalidated its command.
The final check freezes inputs before sampling with kmutate seed 1,
up to 40 faults per file. Of 100 mutations 89 were refused and 11
changed private initializers overwritten before use. The tool reports
the same source line for those fields. The [survivor list](mutation-survivors.tsv)
names each one. This is a sample, not an exhaustive mutation score.

## Integration and limitations

[observed] Cargo refused the standalone lock with “cannot update the
lock file ... because --locked was passed to prevent this”. Its plan
edge omits simdutf8. The scratch manifest points to the unchanged plan
tree. The scratch lock takes that package from the root lock and keeps
all existing versions. Every build and test uses --offline --locked.
Both stock and adapter Cargo suites ran zero tests. No other Cargo
manifest names this package. The original extraction shell fixture
passed three checks against stub tools. The Charon/Aeneas proof suite
concerns translated Rust and was not run against K. No rung 3 claim.

[inferred] The exchange protocol assumes coherent immutable values,
valid decoded opcodes and paired replies from the adapter. It trusts
its own image indices. Public positions, handles and lengths must fit
u32, including the combined arena suffixes. On 64-bit hosts the adapter
checks representability before transporting an index. Larger images
or stateful implementations of Clone or kind need separate evidence.
The probes exercise arena refusal with tiny budgets. They do not model
system-wide exhaustion. No adoption conclusion follows.

## Timing and memory

[observed] The README fixed the workload and pairing rule before the
run. [bench.csv](bench.csv) contains eleven pairs from check.sh bench.
Each process ran 4,000 evaluations of 66 instructions, with 32 additions,
from construction to Return. Rust and the K adapter verify the same
result and final stack and position. One warmup per arm was discarded.
Both builds used release optimization. These are elapsed nanoseconds
inside each process and whole-process high-water RSS from wait4.

| Measurement | Rust | K with adapter |
|---|---:|---:|
| Median time for 4,000 evaluations | 3.937 ms | 20.761 ms |
| Median peak RSS | 2,195,456 B | 2,326,528 B |

[observed] The median of paired K/Rust ratios was 5.26, with quartiles
4.60 and 5.65. An extra Rust run divided by the paired Rust time had
median 1.09 and quartiles 0.95 and 1.14. A prior development run
measured 6.05 for K/Rust. Shared-host noise is large. This baseline
includes session allocation, image transport, trait calls and cleanup.
The RSS reading includes the process and does not isolate arena bytes.

[inferred] Repeated protocol crossings and copying are plausible costs.
Measure the same workload with a concrete K value provider to separate
them. Retain the shipping implementation.

## Friction

[observed] A nested record field in a native owner failed with
“unsupported persistent local”. The owner stores flat fields and uses
PlanInstruction transiently. Recursive equality became a stack of
pending child pairs. A writable state argument next to one of its
fields caused LSR1003. Binding the scalar before the edit worked.
The borrowed slice and open trait restrictions make the adapter much
larger than the dispatch surface alone suggests. The examples directory
and layout_graph informed arena handling. No implementation was copied
from those examples.
