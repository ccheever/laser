# Operation results

## Update 7

The public Handler type remains open to dependent functions. Storing a
function in a row is rejected and passing it to an exported operation
gives LSR0105. The private function parameter form requires every target
to be named locally. See the lane blockers for scalar reproductions.

Request selection now borrows sorted numeric rows through the generated
record ABI. The Rust adapter contains no derived decoder or verdict cache.
K selects the borrowed ordinal, formats panic messages and joins paths in
one call. The operation envelope now returns a projection of handler and
fix ordinals with its bytes. Rust maps ordinals to existing Diagnostic
values. K still receives the foreign JSON Value and Diagnostic payloads
as serialized arguments. No independent integration promotion is claimed.

## Earlier audit revision

See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) and evidence.json for
current ownership, counts, toolchains and limits. Earlier results
below are historical. Their Rust compiler version was unrecorded.
The timing samples predate the audit fixes and do not measure them.

## Earlier experiments

The collector copies the four original test bodies into scratch and
records calls to Verdict::of, Outcome::refused and Envelope::new as it
executes their assertions against Rust. Boundary and seeded additions
cover all verdict ranks, the two strictness settings, duplicate and
distinct argv, preexisting suggestions, edit fixes, nested causes, every
projection, signed integer endpoints and escaped keys. The longer
native comparison uses 1,000 seeds with six comparisons each. The
fixtures are synthetic and share shapes. A byte match says nothing about
untrusted diagnostic schemas or the entire CLI.

The local JSON reader shares its design with the style port. No base
JSON implementation was published at merge ede7efbc. The vendored
base text file is unchanged. diag.lsrk ports the part of exact-diag
needed here, including diagnostic traversal and the action, severity,
class and applicability tags. No Rust ranking or command selection
runs in the implementation. A preorder tape and side table avoid
recursion. Seen-command comparisons and borrowed parent lookup can
take quadratic time. Explicit bounds make workspace cost visible.
The native flat-record change at dc92ac9b does not address function
pointers or the nested, variable-length shape. Use a static operation
signature. An inline tape subscript as a loop endpoint gave
"op.function 35 failed Lean cutpoint check". Binding stop first worked.

The integration uses a local Git index for the original archive since
the dependent checks all tracked paths. Cargo builds the two packages
and their package closure offline. Restore the pin's workspace manifest
and lock before the tests inspect the inventory. The tests are unchanged.
A separate test calls the governs handler and exercises refusal through
the adapter. A first version pasted the complete adapter into lib.rs
and the line-count test reported "cli: 13818 source lines exceed ceiling
13771; delete 47 lines". The adapter now includes its external forwarding
file alongside the generated bindings.

## Verdict baseline

Run check.sh bench once on 1,000 conversions of the same three-node
diagnostic tree with alternating strictness. Both sides consume JSON
and return the compact word and exit code pair as JSON. Include workspace
allocation. Compare checksums after a warmup and five alternating pairs,
record nanoseconds and measure process peak resident bytes separately.
This is an isolated smoke measurement on a shared host.

Rust and K in ns, each checksum 989000

    2144375 6912833
    2024250 6831708
    2055958 6723084
    1828625 6497958
    1806875 6204375

Peak process RSS was 2424832 bytes for Rust and 2392064 for K.
K was slower in every pair. The tape, copies and conservative destination
allocation are included. The comparison does not isolate their cost.

## Evidence and missed integration

Lean approved 371 of 622 sites on both targets. All 54 recorded answers
passed in ten tests including two vendored base tests on three arms and
Wasm. The 35 mutations were all detected and 6,000 further results matched.

The final adapter passes all four original exact-op tests, the added
handler test, and 39 of 42 exact-governs tests including all 18 pieces
tests. Three record tests fail on both the adapter and Rust control.
The first run stopped at record. The final driver runs every suite and
keeps both failure logs. Both runs have the same output after removing
thread ids and elapsed times and sorting lines. The gate stays red.

    a_check_that_names_nothing_is_refused
      left: Err("`exact-kernel` is not a package of the workspace")
     right: Ok(())
    every_header_parses
      llp/1240.004-graphql-post-cache-and-kept-conditional-revalidation.rfc.md:13:
      `1240.004/graphql-post-coalesce-and-cache`: the check must be one backticked command, or `—`
    every_tracked_path_is_governed
      trials/: no LLP governs it
    test result: FAILED. 1 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out

See scratch/op/adapter.log, control.log and failure.log for full output.
The other test closures all need the uncached ibex3 revision d0d501f0
through exact-js-ibex-compile. The one Cargo registry fetch was used
for missing registry crates. This leaves cli/op at rung 2.
