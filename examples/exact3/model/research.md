# Model study

The first slice checks Verdict::delivered against all 22 variants, including
the difference between AppRefused and ReplyRefused. One three-arm test
rejected swapping CommitRefused for AppRefused. Lean approved 5/5 sites
including test code. This is scalar work without allocation. There is no
useful standalone timing claim.

The workspace offline run stopped at "can't checkout from
'https://github.com/expo/ibex3': you are in the offline mode (--offline)".
Isolated model first reported "locked to 1.0.230" with only earlier serde
versions cached. One cargo fetch in the isolated copy obtained serde, core
and derive. oracle/model.lock is the pruned pin. The reference then passed
58 tests. On this machine ld64.lld reported "unknown architecture
arm64e.x1-macos" for the default SDK. Selecting the installed 26.5 SDK
worked. Static archive generation reported "ar: illegal option -- D".
The harness compiles the emitted C directly with contraction disabled.

The baseline will time a whole mutation schedule from construction through
trace publication and destruction, optimized on this host. Alternate order,
compare bytes and retain raw elapsed times and peak process RSS. This is
a baseline, with no replacement or speed claim.

The version 2 slice matched 6,684 native cases, including each truncation
and each single-byte x replacement in the goldens. The first run differed
on an empty ticket list ("0 0 unknown" vs "0  0 unknown"). Preserving the
empty join fixed it. Lean approved 592/1039 sites, leaving 447 checks.
Nested table matching initially failed the Lean cutpoint for model_tag.
A single scan with a running equality flag passed. K owns linked rows
and byte spans within one loan to keep Wasm freestanding. This spends
eight bytes for each intermediate byte and uses linear list lookup.

The reference explorer ran against a K subject through generated bindings.
It matched 7,589 states and 45,652 transitions at bound three, and repeated
ten 80-input xorshift walks from 0x1234. Every step checks its entire
response against a parallel Rust subject and compares the full trace.
A test decoder initially removed the final LF of an empty request header
("called Option::unwrap() on a None value"). Parsing the header separately
fixed that harness issue. The first explorer run initialized the pre-step
observation from Rust. Mode 11 now supplies it directly from K.

The private linked storage avoids borrowed pointers across calls. A replay
materializes a fresh region from the input prefix. This makes retry cheap
to specify but expensive to run interactively. Model identity compares
canonical keys, including the last durable image and counters. The bytes
use the K observation envelope instead of Rust Debug formatting. The
explorer checks deduplication counts on the actual workload. A count match
does not establish all possible equivalence classes. The test-only explorer
is Exact3 explore/src/search.rs, compiled unmodified into the harness.

After the coordinator's rule change, a test-only copy logs input histories
without supplying any answers. The separate vectors binary runs them
through the unmodified crate. It collected 1,950 prefixes including the
test fault witnesses. The model tests and exact-explore tests passed
58 and 2 respectively after replacing the engine. All 48 test faults
were detected in the generated test-only K variant. At this stage the
Rust protocol and codecs still participated in the integration.

A further 308 vectors from serde_json and the original InstanceKey methods
passed all three arms with 64 codec vectors. The local schema reader
supports the named record and enum shapes used here. Generic Rust
Serializer implementations and arbitrary unknown extension fields are
outside this concrete interface. The 0042 merge brought no numbered
base snapshot for the word-region representation. The local integer,
UTF-8, path, string and hex helpers operate on regions in that store.

The integrated workspace now replaces the original engine, fixtures,
InstanceKey algorithms and both Rust codec implementations. An ABI
marshaller only packs typed fields into rows or unpacks K output.
The 58 tests passed again with all 48 mutant witnesses. Both tests in
the unchanged dependent exact-explore passed against the clean build.
The test-only K build exposes a mutation selector. The regular build
has no selector. The first attempt to add the JSON transport dependency
failed with "cannot update the lock file ... because --locked was passed".
The adapter now carries its own offline lock with the pinned versions.
