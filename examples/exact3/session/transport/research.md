# Transport observations

The first 32 comparisons use the unchanged directories module and its
digest from the pinned lib.rs. They exercise canonical root names and
missing-path socket bytes including invalid UTF-8. Both exact space and
one byte short are tested. The socket directory in the portable replay
varies independently of the OS temporary directory. A short loan has no
published prefix. Snapshot 007 supplies FNV-1a and radix padding.
Full linked Cargo evidence is still needed. No speed conclusion.

The shared SesClient descriptor and request types cross the generated
interface without duplicating declarations. K records byte ranges over
host loans, so directory and client logic join in that order. The
private state checks cover repeated completions, clone cleanup, buffer
shortage and retirement. Session API send and receive are calls into the
existing API boundary. This group does not replace the foreign serde
implementations. The capability projection uses the frozen SesCapability.

An initial directory sweep exposed a missing assertion on retries for
errors other than NotFound and a loosened entry precondition. The tests
now cover these and reject invalid operation numbers as values. A seeded
serial increment initially survived because the check tested freshness
alone. The new trace also checks the exact serial.

## Directory checks

The reference library includes the unchanged directories.rs with the
digest function copied from lib.rs in scratch. The Cargo-linked example
separately compares the public paths with the frozen outputs. A native
stress test compares one million seeded pairs per operation against
Unix Path::starts_with, component suffix application and spelling of the
default directory. It includes control characters, empty paths, repeated
separators, dots and invalid UTF-8. Synthetic component tests start from
an already resolved prefix. The real filesystem check adds symlinks,
missing components, a symlink loop, a non-directory, embedded NUL,
exclusive creation, an existing ignore file and errors.

Directory capacity and client message capacity are bounded by a u32
slice. The reference can express a larger aggregate refusal log on a
64-bit machine. A line with that much retained text would require
paging and a different loan interface. No claim is made for that case.
The filesystem provides absolute and canonical names, including symlink
semantics. K selects the fallback, prefix walk and suffix reconstruction.
The adapter performs the short-circuit transition to a canonical root
after K rejects a lexical match.

## Reference boundaries

The shared descriptors are imported directly. The common text, radix
and checksum providers are byte copies of base snapshot 007. The
directory and layout graph examples illustrate private owners and
checked slots. Neither data structure represents a Unix path. No code
from them was needed. Session API and Engine types sit on the other
side of the public interface, as assigned by PLAN.md. The adapter
calls their existing typed operations. This is a limit on the combined
port. No claim is made for their Rust implementations.

The benchmark includes canonicalization failure on absent paths,
temporary-directory discovery, construction, return and comparison of
each owned path. Short Rust and K runs alternate order in one process
with an extra Rust control. The separate RSS runs include process
startup and allocator overhead. The workload covers only the socket
path. It cannot establish integrated performance or peak per-client
allocation.

The script checks generated binding signatures against every K call in
both adapter files. The first run rejected 22 early returns, including
the poisoned empty line. The one default client sweep survivor changes
an impossible zero midpoint in diagnostic formatting. See
mutation-survivors.tsv and the raw sweep in oracle/client.tsv.

## Observed calls

An extra Cargo integration target imports the unchanged test files and
client.rs. The API observer forwards to the stock session API, retaining
only request and reply fields needed by the transport. A Cargo example
could not see the support module's CARGO_TARGET_TMPDIR. A test target
receives it and passes the original 35 enabled cases. The observation
run stored in oracle/calls.jsonl has 443 calls, including a failed send.
Each line gives the case or anonymous worker, sent sequence, operation
ordinal and receive or failure status. Received rows also give the reply
sequence, checkpoint, answer ordinal and refusal code. Cases on separate
threads have no global ordering. The harness regenerates a fresh sample
for each full check and replays each publication decision independently.
Counts can vary when a descriptor check needs another poll. The dynamic
replay checks sequence and publication. The 51 linked scripted exchanges
also compare refusal history, diagnostic text and Engine return values.
Full payloads and cross-call state are exercised by the unmodified
integration tests.
