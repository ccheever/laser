# Stateful actor evidence

The stream table uses mixed u64 keys, linear probing and doubling at half load.
One lookup can involve multiple probes. W10 checks the reported lookup count
at 10 and 1,000 streams, and gives no bound on collisions or the separate linear
cursor scan. Key bytes and paused payloads use one word per byte. K recycles
frames and keeps cancelled identities. Old tables, sign-out cursor storage and
retired handle nodes remain allocated until door drop. A long-lived door can
use more memory than Rust. Capacity requests precede callback publication.
Credit arithmetic models the pinned 64-bit build, including saturation.

The hand-written table, free list, cursor list, FIFO, length-prefixed map lookup
and continuation protocol are local helpers. The vendored wire files
(records, schema, budget, utf8) equal the published engine/wire port byte for
byte, and vendor/base/text.lsrk equals base snapshot 005 and 006. The check
fails when either drifts. The earlier copies, taken at f357d017, had fallen
behind the wire port. The unused model and wire codec copies were removed.
No external Rust crate supplies logic.
The scalar-only function ABI and mutable storage shared across functions still
need slices. The joined dependency snapshot remains fixed for reproducibility.

## What ran

The differential harness shadows the door at the input site of the four stream
cases, leaving Rust in charge of the decisions. It records the output and progress
of each operation, including callback order and refusal. It expands strict
issuance to 312 state/event pairs with boundary and seeded IDs. Extra tests
exercise predicates, diagnostic bytes and stream rejection paths. The snapshot
has 41 groups. With five wire groups, all 46 passed optimized, sanitizer, Pilot
and Node wasm32. Lean approved 440 sites with 344 residual over the join that
now includes the published wire records and schema and base text. All 27 mutations
were refused. An earlier duplicate mutation survived because an older sequence
is still less than the last one. Repeating the most recent sequence distinguishes
the boundary. W10 needed an explicit 4 MiB wasm stack for its fixed region.

The boundary vectors include the requested and remaining credits, epoch
and generation values, unknown-grant identity, all 18 transition messages,
missing map entries, unequal lengths, disabled predicates and cancelled
grant history. The library has no fixed local arrays. The isolated copy
without Rust sources passed all 46 groups on all three arms and Node wasm.
The joined audit found 157 unique definitions and no unresolved helper.

The scratch adapter passed all five unmodified crate tests. It keeps the
caller-facing data declarations and converts error tags to public variants.
The original forbid-unsafe attribute is removed in the scratch crate so generated
bindings can link. No shipping files change. The full dependent runs are red.
The JS carrier passed 52 and failed 2: the runner directory is missing, and
the retired-runtime wakeup test reported a 202 µs wait with one wake. Stock
Rust fails the same two. The wakeup test has passed and failed on both sides.
Session verify passed 114, failed 6 and ignored 16.
All four tests of its direct actor consumer s4_protocol_validate_scene passed.
Reversing the byte comparison in the K predicate and relinking the same test
made d4 fail at its admission assertion on line 266. Restoring the original K
library returned all four to passing. The test file matches the Rust pin by hash.
An earlier run also failed the handle test at cli.rs line 134. It passed both
alone and in the final run. Stock Rust failed both JS tests, including
the timing test. Its session run had 114 passes, 6 failures and 16 ignored.
All six failures match by test name and panic location.
See evidence.json for the failed names and panic lines. These include notes
fixture drift, a retired boolean operator and an unlisted ACCOUNT_SOURCES static.
Both rows stop at rung 2.

## Compiler updates 4 and 5 and independent checks

The comparison ran with rustc 1.100.1. The compiler at 91ed8193 rejected no name
or type in the joined source. The previous proof approved one more site.
The 344 remaining checks cover 181 bounds, 159 arithmetic operations, two
call preconditions, one division and one slice take.
The heaviest concentrations are in admission, resume and frame storage.
These checks execute at runtime. The review found no floating-point
arithmetic, dynamic eq_at calls, signed slices or large library locals.

All 160 sampled mutations of the four local implementation files failed
under the checked Pilot. New cases distinguish exact storage fits, reuse
of a smaller free frame, an exhausted cursor allowance, sign-out at the
maximum epoch, UTF-8 errors and equal-length keys with differing bytes.

The six generated entry bypasses each broke the comparison. Seed 731
generated a million typed reply checks with missing, disabled, equal,
unequal and escaped fields. The full Rust error, including the reason,
was compared with the adapter's result. A million raw field inputs
checked UTF-8 acceptance against Rust, including all possible first bytes.
Successful budget conversions also checked both numerical fields and the
byte count. This does not expose a public decoder for arbitrary malformed
private map tables. The adapter supplies Rust's debug spelling of borrowed
optional strings and holds a mutex around region access. It uses no
serde decoder or encoder. The only vendored base file is text.lsrk, used by
the wire UTF-8 check.

## Audit response and compiler update 7

An outside audit (AUDIT-RESPONSE.md) found no wrong answer. Three
mutations of vendored code passed the vectors: a UTF-8 lead bound, a
continuation loop bound and a wrapping multiply. Only the generated
comparison caught the first, and nothing caught the other two. The
fixes use direct Rust oracles. The first is std::str::from_utf8 on all
256 lead bytes, each with 19 tails at two offsets. The second is
DecodeBudget::check_alloc on each side of the 2^58 guard. The
multiply is the same program under that guard. On 3214567e the check
passed 70 groups on three arms and wasm32. Lean approved 441 sites, with
343 residual. The count was 440 and 344 on 91ed8193. Door scenarios
added to the Rust harvest reduced the 150-mutant door sample from 23
survivors to 1. That survivor is a held-frame refusal that no door
operation reaches. [observed, evidence.json; reachability inferred from
reading]

## Baseline

On this shared arm64 Mac, six alternating pairs of 200,000 begin, commit,
authorize and send checks took the following nanoseconds. The K side includes
four calls per operation. Peak RSS for the combined process was 1,998,848 bytes.
This measures neither a full door nor allocation under sustained queue traffic.

```
Rust,K
282333,1270875
305208,6356333
5114000,4509625
307083,1521833
293500,6400500
314291,1444625
```

With one side per process, peak RSS was 1,998,848 bytes for Rust and
1,998,848 bytes for K. Both include process startup and the same linked code.

Scheduling noise was substantial. Median times in nanoseconds were 306,146 for Rust and 3,015,729 for K.
