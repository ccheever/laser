# Engine API study

[observed] The arrival slice passed three arms, Wasm and 10,009 differential
cases. Both seeded edits failed on all three arms. A pair of complemented
u64 fields needs no heap and preserves negative zero. This establishes
value semantics only. The first offline build reported “can't checkout
from 'https://github.com/expo/ibex3': you are in the offline mode”.
One locked Cargo fetch resolved it. Clang reported “posix_spawn failed:
No such file or directory” for wasm-ld-21 until the scratch link. The
first oracle links reported E0514 and “requires panic strategy abort”.
Use the Exact3 toolchain and its release panic convention.

## Measurement plan

Before measuring, compare optimized native Rust and K admission of a
mixed stream of binary64 readings. Return complemented finite ingress
or zero and check every result before timing. Alternate order after warmup.
Report raw elapsed ns, median paired change, spread, repeat Rust as noise
control, live input storage and heap allocations. Include the K ABI.
No inference about whole-engine performance.

[observed] Viewport validation and row-major lookup matched 20,000 cases
including every diagnostic. Three residual sites are the nonlinear grid
and index arithmetic. K requires assigning a complete nested record when
updating a field two levels deep. Four rectangles and five edge records
are named slots. Validation and staging allocate no heap. The receiver
passes a staged value to layout. Only the implementing engine publishes.

[observed] reply_authority.lsrk uses the no_std mixer with a supplied
process salt. The caller serializes access to one issuer. The Rust
differential compares normalized identities, all 64 combinations of faults,
three kinds, both admissions, four ticket outcomes and two window lengths.
3,072 access counts and verdicts matched. The host test sampled process
salts for two children and checked them against a local set of 10,000.
This does not establish cross-thread issuance or global uniqueness. The
window and issuer allocate no heap. Local model.lsrk copies the used
exact-model verdicts, metadata and class rules.

## Revised evidence

[observed] The scratch harvest uses the original tests, adding argument
logging only to a copy of the implementation. The independent stock binary
links exact-engine-api, exact-image-api and exact-collection-door. The
selected build enables typography, native and drawing. It passed 108 tests
and skipped the two upstream ignored native callbacks. Default passed 70.
The scratch trace has actual times and construction identities, so regenerate
it each run. Rust-only syntax probes have no runtime API call to replay.
Neither a Rust-only probe nor partial observation of a test is full replay.
