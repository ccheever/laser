# Release group after Update 7

The four source rows account for 1,429 original lines. Each number
below is the size of the held row, including behavior already in K.
The examples are in laser/examples/exact3/cli/release/repro. From an
empty scratch directory copy the example and run the following with
the lane environment. Use both files for the imported validator.

```sh
"$LASER" build "$name.lsrk" --release --lean --static-lib "$name.a" --json
```

## cli/src/ops/release.rs, 1,156 lines

The remaining platform bridge needs a host callback with a borrowed
invocation context. The iOS stamp owner takes an event writer and a
signer at run time. K selects signing and handles events, but the
Apple SDK and packaging providers still invoke the Rust closures.
The reduced callback.lsrk attempts to accept a callable at the ABI.

```text
[LSR0105] function parameters require a private function. Export a wrapper with a concrete target
```

A private named operation works for closed local actions. A provider
that suspends and resumes on each event could also avoid this callback.
There is no such host integration here. Runtime providers also include
Contract compilation and policy, web publication, Android SDK detection,
macOS packaging, Delivery and module-schema decoding and OS effects.
The K admission mapper now uses the actual macOS plan, map and sites.
Contract exposes the shared CliCompileSession record but lacks the
migration callback returning edited bytes or ordered diagnostics.
See NOTES.md for the requested operation.

## cli/src/ops/update.rs, 130 lines

A VerifiedCatalog can require a result packet larger than one u32
loan. catalog.lsrk shows the first unrepresentable u32 extent.

```text
[LSR0105] integer literal 4294967296 does not fit `u32`
```

The provider's signed catalog and update operations are foreign calls.
K now writes both results, including nested parts, through
XcliProviderSuccess. The current ABI hands the result to exact-op
as one packet. It needs a paged output and result reader for full
Rust-sized transfers. Larger fields have not been tested.

## cli/src/ops/verify.rs, 91 lines

The shared numeric replay record stores offsets. The remaining
capability is a segmented, lifetime-bound list transfer for Next.
outcome.lsrk shows the attempted direct borrowed row.

```text
outcome.lsrk: K line 2: public record fields require a fixed-width integer, float, bool or shared record
```

K now drives all field selection, command validation and rollback
without serializing the session outcome. Rust lends fields from
exact_session::cli::verify and wait and constructs the caller's
Next objects from individual K-selected spans. The total output can
now exceed a single slice across groups. A single claim still needs
a contiguous buffer and the provider exposes u32 collection sizes.
Pages must retain the whole claim until validation, including a
possible failure on the last input.

## cli/src/build_why.rs, 52 lines

The executable digest path assumes a borrowed input fitting one
u32 slice. A source tree without an installed revision needs a
streaming digest and receipt interface for native-sized inputs.
size.lsrk attempts direct indexing at a u64 file offset.

```text
[LSR0105] storage index or extent: expected `u32`, found `u64`
```

The compiler supports checking an offset and narrowing it within one
window. It cannot expose a single larger slice this way. The adapter
calls current_exe, reads the executable and calls build_record::why or
the session provider. The platform path logic has Unix coverage only.
K now selects every step, input and publication field. The lookup
record has no provider entry for opening a retained web receipt or
paging its encoded result. Counts and byte spans still require u32.

## Friction

For the certified diagnostic path I wanted to use a no_alloc caller
with an imported, allocation-free function. See other.lsrk and
probe.lsrk. On 3214567e this produced the following.

```text
Lean certify gate failed on `probe` (0 residual site(s)): probe failed certify no_alloc
Lean certify gate failed on `position` (7 residual site(s)): base_toml_position failed certify no_alloc
```

The lead driver now stages the actual definitions together and omits
an unused import of base_Decimal and base_Width. The release build
uses this staging directly. No allocation assertion was removed.

For two writable loans I initially used `edit keys,places: Slice[u8]`.
The compiler reported LSR0105 and LSR0107 for places. I wrote
`edit keys: Slice[u8],edit places: Slice[u8]`. A grouped edit mode
would make this case shorter. In the focused macOS join LSR0203
required an explicit import of XcliSignBundle beside the signer.
The desired form would bring the signature's record into scope.

The four small examples show current representation and ABI limits.
They do not rule out a different protocol using chunks and explicit
resumption. The host and provider contracts are shared across lanes.
See REPORT.md for the integration failures and the comparison reruns.
