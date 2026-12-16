# Derive experiment

## Look deadlines

On the pinned release macro, the two argument orders, either absent end,
zero, the full-width maximum and an untracked look match the K reduction.
The initial replay rejects changing the comparison to choose the earlier end.
Track computes the optional ends outside the reducer, as in the original.
The reducer retains one u64 and borrows input slices without allocation.
This slice alone tells us nothing about field classification or list identity.
On this host the default ld64.lld rejected arm64e.x1 SDK stubs. Selecting
the active Apple linker lets both native test arms run.

## Field tables

The first usable table is Identity from sim/types.rs. K computes its
23-byte shape and round-trips its 16-byte body on all three builds.
That self-check alone cannot establish the byte order. The next comparison
uses independent Rust derives and invalid inputs. Parent indices let the
same six scalars describe an array, option, nested record or enum. Shape
construction scans siblings quadratically. Reads and writes borrow a
528-word local stack and publish caller storage only on success.

The vendored graph and value modules are unchanged generated files from
game/data/shared. The 1,578-line generated shapes module is exempt from
the repository source cap. types and digest come from game/data, UTF-8
validation from base snapshot 007. assemble.py takes only the two UTF-8
functions and joins the digest with its private types. The graph and value
modules share types by native sibling imports. No Rust input builds K.

## Generated value comparison

The original derive builds Identity, Packet, Scalars and Prior. The
independent K declarations must reproduce the entire wire shape before
reading any input. Each vector checks decode and skip errors, refusal
details, position and canonical re-encoding. The release native comparison
adds a million inputs, including all low variant bytes, corrupt lengths,
non-UTF-8, float payloads and trailing data. This is a sample, not proof
for custom field implementations. The replay checks four schema changes
against the actual Rust cursor. The generic game/data evolving reader
refuses a retired field even after schema comparison accepts it. The local
gdr_walk in evolve.lsrk adapts that K loop and skips those fields by their
saved shape. No vendored source changed. The accompanying ordered plan
check refuses changes to unplanned enum variants. More complex interacting
changes and per-type constructors need separate evidence.

## Declarations

The fixture harness copies the reference list source into scratch and
adds trace prints around the existing compiler invocations. All original
assertions run. A separate Cargo invocation uses untouched test files.
Interned paths distinguish two modules that export Glow. An empty first
tracks section still counts, unlike an empty ordinary section. The K
classifier accepts plain tuple indices and refuses both missing members
and a deadline method on the wrong field type. Rust remains responsible
for resolving real type names and enforcing traits in emitted Rust code.
K consumers provide that information in the declaration.

The actual macro exports five asset declarations including a multibyte
path, an empty path and a rectangle with more than one separator. The
comparison checks the handle, key, source line, kind and fact range.
Source file and identifier spelling remain with the caller.

## Evidence and limits

The widened generator draws six more declarations with one to six
fields, explicit tag gaps and implicit siblings from a fixed seed. It
supplies independent K tables and derives each type with Rust. The small
corpus has 10 shapes, 798 value cases, 5 fingerprint pairs and 4 saved
schema changes. Every prefix, two one-byte corruptions per position and
a trailing byte are included for each example. The larger release-only
stream compares 1,000,778 cases in process. Refusals compare code, byte
offset, reason, type, tag and reader position. Rust syntax diagnostics
remain outside that byte contract. Coverage is sampled, especially for
overlapping schema changes, recursive types and arbitrary trait bodies.

An identity migration of Packet::Point revealed a missed writer rule.
The input f32 bits 0x7fc00001 must write back as 0x7fc00000. The old
copy of the scalar span retained the payload. The migration path now
passes float words to game/data's gd_put, preserving signed zero and
canonicalizing NaNs on write. Every accepted small input also checks an
identity migration. Tests check the event text offset and require zero
for other events. The nested offset loop failed Lean cutpoint checking
inside the corpus while loop. A separate helper keeps both checks.
A test also hit LSR1003 by trying to edit the backing array of a shared
empty prefix. Separate offset storage fixes the alias.

The declaration harness observes the actual compiler on four combinations
of debug assertions and exact_game_development. Seven native look_bytes
compilations cover absence, missing digest, invalid digit, overflow,
success with a leading plus and zero, wrong identity and wrong digest.
The missing release-Wasm rows branch is a direct K refusal test. It
does not claim a Rust Wasm compilation. The attribute harness preserves
the original diagnostics in refusals.txt. K compares categories and
flags. rustc still owns token locations, expression evaluation and type
errors. A Rust field may supply its own shape and implementation, so a
valid structural encoding is only a necessary condition for such a type.

## Integration

The native shell substitutes field action selection and enum lookup
during actual Rust execution. The host constructs typed fields through
game/data and uses its slot skip functions. The K structural codec is
independently differentially tested. The adapter cannot reflect over
Rust's Data trait. The K-only approach is the field table in EXPORTS.md.
The original max-to-min fault in deadline.rs changes which K reduction
the adapter calls. The omission probes leave the original tests untouched
and suppress the deadline result or field dispatch in the test bridge.
They must fail the corresponding deadline and handle cases.

The first overlay attempt had a Rust bool dereference error. The first
dependent run then reported E0463 for exact_game_core in audio/src/command.rs.
Adding the bridge directory to rustc's dependency search path fixed
transitive linking. The untracked expansion golden remains byte exact.
The one ignored derive doctest and two ignored asset doctests are the
upstream selections. No test is filtered on either positive run.

## Baseline

The two-track Look workload alternates the order of 500,000 calls over
1,024 inputs. On this shared arm64 host 11 pairs had matching checksums.
Rust median 9,395,541 ns (868,542 to 32,910,958), K median 7,946,333 ns
(1,556,625 to 32,574,791). The ranges overlap substantially and scheduling
noise dominates. No speed ranking follows. The input takes 49,152 bytes,
both result types 16 bytes, and the K argument arrays 18 bytes. These
are type sizes, excluding ABI spills, allocator overhead and code. Neither
path allocates in the reduction. No process RSS or end-to-end game time
is inferred. Raw samples are in oracle/bench.csv.
