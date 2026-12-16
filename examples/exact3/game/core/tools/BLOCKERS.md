# Core Tools

## Remaining dependencies on live owners

Compiler 3214567e49a7c269f30b969994aa3e2fde1541a2. Run
`laser verify repro/NAME.lsrk --lean` for each row below. Each file
demonstrates a rejected representation on this pin. The requested
capability is the live binding in the middle column. A new language
feature alone would not supply the actual game or its state.

The line counts are physical Rust lines whose **complete** claim
remains blocked. Each row already has a working rung 3 projection.
These 1,207 lines include code that has moved to K.

| Source and lines | One required capability | Minimal example and observed diagnostic |
|---|---|---|
| diff.rs · 622 | Dispatch the registered typed comparator on two retained page versions. K requests a page by id. Rust still holds the registered operation, its concrete payload, and the typed input extension decoder. | [diff.lsrk](repro/diff.lsrk) line 2, `expected one typed field per line` for a stored comparator. |
| watch.rs · 261 | Lend a live typed history slice with the lifetime of the issuing simulation. K keeps schema, directory, byte ranges and history. The caller still needs real Rust strings and static locations in each RowChange. | [watch.lsrk](repro/watch.lsrk) LSR1002, `returns a second-class view without exactly one ... root parameter`. |
| warn.rs · 143 | Bind a static Store source site to its original Rust Location for the life of the warning. A byte copy suffices for K display and equality. It cannot supply the static reference. | [warn.lsrk](repro/warn.lsrk) line 2, `public record fields require a fixed-width integer, float, bool or shared record`. |
| why.rs · 116 | Share the live deadline owner's entity or instance claim with the returned Running row. The adapter carries a temporary ordinal and clones the original Rc for a keyed owner. | [why.lsrk](repro/why.lsrk) LSR0105, `private payloads cannot be stored in records or slabs`. |
| order.rs · 65 | Advance two private History copies through their registered Game implementations. Only the host currently has those live roots and the concrete operations. | [order.lsrk](repro/order.lsrk) LSR0105, `function parameters require a private function. Export a wrapper with a concrete target`. |

For closed operations, K dispatches tags and issues ordered requests.
No host addresses are stored. The lead can bind game-specific operations
by identifier and issue scoped claims instead of exposing callbacks
or foreign references. The lead requests are in the Tools NOTES.md.

## Friction

* The zero-sized fixed array used in a boundary test fails with LSR0102,
  `FixedArray[T, N] requires positive integer length N <= 1048576`.
  For bytes use `var a: FixedArray[u8,1]=fixed_new()` followed by
  `a.as_mut_slice().take_mut(0)`. I wanted to exercise the exact empty
  array accepted by the Rust ABI.
* `groups.as_mut_slice().take_mut(2)` on an array of numeric records
  gave LSR0107, `unknown method ... for this receiver` and
  `unsupported call target in K`. I used separately sized local arrays
  for the short and exact loans, and Rust empty slices for invalid entry
  guards. I wanted writable row windows with the scalar slice semantics.
* Cargo 1.100.1 places dependencies in individual build directories.
  The harness reads the emitted artifact paths.

## Friction with a borrowed report

Rust watch.rs exposes Sim::watched(&self, id: &WatchId) -> &[RowChange].
The smallest version of the desired K loan was verified with
laser verify loan.lsrk --lean on 3214567e49a7.

    @export_abi
    pub fn watched(bytes: Slice[u8]) -> Slice[u8]:
        return bytes

  [LSR1002] Error line 2:1 (12..58): function `watched` returns a second-class view without exactly one `project` root parameter (found 0; Law 1a)
    hint: Mark exactly one `in`/`inout` parameter `project`, or return a value `Span`/`Handle[T]`.

Trying the suggested spelling with project bytes instead yields
project.lsrk: K line 2: expected parameter or edit parameter

I wanted a checked view tied to one immutable input. The implementation
returns the checked directory index and offsets into retained text. The
Rust-facing view also needs real Strings and static Location references.

## Friction with a nested result

Rust diff.rs returns Difference containing Section. The smallest version
of that foreign result, verified as above, was

    sum Kind:
        Main
        Other
    record Answer:
        which: Kind
    @export_abi
    pub fn answer() -> Answer:
        return Answer(which: Kind.Main)

  [LSR0105] Error line 7:1 (63..89): nested outcome has no checked foreign mirror

I wanted a checked mirror of a sum inside a returned record. The current
ABI uses a numeric section and an accompanying flat row instead. The
core value layout is unchanged.

## Friction with live typed operations

Rust diff.rs looks up a registered comparator in registration.paged.
The direct stored-function spelling for a toy operation was

    record Columns:
        read: fn(u64) -> u64

pointer.lsrk: K line 2: expected one typed field per line

The desired replacement under the Core plan is static dispatch on a
registered schema id. The K selector yields id and index to the adapter.
There is no need to add foreign function pointers to K.
