# Publish integration boundaries

These counts use physical lines at the Exact3 pin. They identify the
smallest affected Rust region, including comments within a function.
They do not estimate equivalent K lines. Integration credit applies to
whole files. No new compiler defect is alleged.

| Rust path below contract/cli | Capability needed | Directly affected region | Probe |
| --- | --- | --- | --- |
| src/publication.rs | A typed journal reader that preserves serde's exact diagnostic and stream position | read_journal, lines 271–312, 42/573 (7.3%). The derive at 174–185 still supplies diagnostics. | [publication](repro/publication.lsrk) |
| src/reach.rs | The declared-manifest callback chain over the original compiler context | Auth and native hatch requests at 34–41 and 54–60, 15/245 (6.1%). The caller cannot finish a declared manifest without them. | [reach](repro/reach.lsrk) |
| src/surface.rs | Streaming declarations and Plan tables wider than a u32 loan | arguments and keys at lines 9–55 and shape at 98–129 have a Rust compatibility path. All 182 lines are below rung 3. | [surface](repro/surface.lsrk) |
| tests/it/launch_identity.rs | A K driver that produces lowering warnings through cli_compile_warned | Both tests, 146/146 (100%) | [launch](repro/launch_identity.lsrk) |
| tests/it/plan_surface.rs | A K compiler driver with terminal and GUI entry points | Both tests, 104/104 (100%) | [terminal](repro/plan_surface.lsrk) |

The reader accepts named and positional records, skips unknown fields
and refuses duplicate or missing fields. Its -2 response loses the
field name and position. On this path only, Rust invokes the reference
row schema with a discarding serde sequence visitor to obtain its error.
The visitor never returns a journal.
A successful Rust decode after K refusal is itself an error. The host
also retains the directory and lock operations, marker and header
checks, required identity observations and OS error construction.
Shared K tables own slot selection, live handle lookup and transfer. Whole-buffer reads can differ from a buffered reader
if the file fails late. The journal probe shows two distinct missing
fields with the same K status.

The manifest cursor requests auth before identity and hatches before
navigation. The host still supplies check_build and hatch_rows, projects
tool names and manifest values, assigns the app ID and converts the shared
K diagnostic into the public Rust type. K resolves source IDs, including
related locations that already carry a file. The separate K agent join
supplies the tool signature and digest. The shared Plan module now
applies the hatch, module and face edits and saves a checked image.
The transport still needs Rust to encode and reconstitute the caller's
Plan between turns. The native, manifest, driver,
analysis and command directories have only inventories. The two
compiler test files need the producer chain through lowering, encoding,
both decoders, generators and command dispatch. Captures alone give
neither file replay credit.

## Reproducing the boundaries

From the publish group, append the two host probes to the same staged
source used by the check. On Darwin use the system linker as in check.py.

```sh
python3 oracle/join.py > "$TMPDIR/boundary.lsrk"
cat repro/publication.lsrk repro/surface.lsrk >> "$TMPDIR/boundary.lsrk"
if [ "$(uname)" = Darwin ]; then export CCC_OVERRIDE_OPTIONS=x-fuse-ld=lld; fi
"$LASER" test "$TMPDIR/boundary.lsrk"
```

Both probes passed on all three native arms. The surface probe reaches
the filesystem request. It does not reproduce a Rust stack overflow.
The actual integration reproducer is ./check.sh and its unmodified
stock_suite and adapter_suite commands. The full suite remains a
separate gate even when all assigned cases pass.

The other three probes use names from the lead's interface. Search the
CLI group sources for a declaration first. No declaration was present
for these three names. Running laser check on each corresponding probe
reported LSR0102, unknown K function cli_hatch_rows, cli_compile_warned
or cli_compile_terminal respectively. The probes exercise linkage only.
The producer signatures cannot be verified until the owning groups
provide them. No stubs are linked into the publisher.

## Friction

The installed compiler rejects native owner imports of executable
modules. After staging the same files as oracle/store.py, save the
following sibling as owner.lsrk.

```text
from "artifacts.lsrk" import CliArtifact, cli_artifact_find

owner CliPubRows:
    rows: Arena[CliArtifact]=arena_new(0)

    fn find(path: u32) -> u32:
        facets no_gc, fuel
        return cli_artifact_find(journal: rows,path:)
```

Running `laser build owner.lsrk --owner CliPubRows --lean --release --emit-abi owner_abi --static-lib librows.a`
on 3214567e gives `owner dependencies must contain only public records and imports`.
A native owner that can call the imported functions would retain the
typed arenas directly. The ordinary multi-module build works with
K-written checkpoints in private buffers. It has to reconstruct arena
rows across calls, adding work proportional to the stored journal on
each step. Reopening the slot image also repeats duplicate-name checks.

* Importing cli_declarations_begin and the other turn functions without
  their return type gave LSR0203, missing CliDeclarationTurn. Import
  the record explicitly alongside its functions. The compiler resolves
  the shared files as siblings. Hard links in scratch keep the imports
  on the lead's originals. Relative imports from a shared module
  directory would remove this staging step.

* Joining space-indented base digest with tab-indented modules raised
  a mixed-indentation diagnostic. Normalize indentation in scratch and
  include each declaration once. Module-level imports of private helpers
  would avoid this staging step.
* A mutable byte view raised LSR1013 and a take directly on a byte literal
  raised LSR0107. Use an immutable local followed by a prefix of variable
  length. A conditional loan expression would make the trace simpler.
* The journal decoder initially used ordinal*=2 and declared two editable
  buffers in one group. K rejected the assignment and treated the second
  buffer as read-only. Use ordinal=ordinal*2 and repeat edit for each loan.
* A flipped loop condition can run indefinitely. A CPU bound applies to
  each mutant after an unchanged baseline. Stock and adapter test logs
  include expected panics with an extra annotation. Parse that annotation
  and resume previously unreported names after a process abort.
* The Darwin LLD override failed on SDK stubs and unresolved printf in a
  standalone probe. The system linker succeeded, as in the main harness.
* The lead inventory counts newline separators plus one, producing
  1,255 inventory lines for 1,250 physical lines.

* The operation parameter for a pair of byte slices requires both
  input labels. An unlabeled comparator failed with LSR0105. The tool
  lookup now declares both labels and passes a named equality function.
* The native binding refuses lengths above u32::MAX before the K call.
  The adapter checks both file length and packed Plan extent. Removing
  Rust from this exceptional path needs a streaming decoder with wide
  byte positions and segmented strings or a wider host transport.
  The small-limit and boundary checks are in oracle/adapter/boundaries.rs.


* A Plan replay grew Wasm memory, detaching the runner's DataView.
  Reacquiring the view after each call fixed the runner. The compiler
  produced the right bytes. A native owner importing the shared codec
  would allow a single open Plan across all callbacks.
* An oversized declaration and a failed short-loan retry previously
  shared an exit. The retry probe demonstrated a silent Rust answer.
  Only size preflight now uses the exceptional path. Allocation failure
  and bad replies stay errors, including in the execution trace.

## Wide declarations

The lead's CliSourceMap and CliPublicationDeclarations support the
TypeScript producer in src/map.rs. They carry no structured game
argument rows, warning map, streaming input or wide Plan directory.
The supplementary observation exercises that separate producer.
It cannot remove the game reader's exceptional transport path.

The [minimal entry](repro/wide.lsrk) returns a u64 length. Building
with `laser build wide.lsrk --release --lean --emit-abi wide-abi --static-lib libwide.a`
still generates the following input conversion.

```rust
let _len_input = u32::try_from(input.len()).map_err(|_| LaserError::OverflowTrap)?;
```

The 64-bit Unix mapping test reaches this error at exactly 2^32 bytes.
The Rust argument and key readers accept a slice at that length. Their
ordinary results for a leading zero byte are a parse error and an empty
map. The compatibility reader now returns both results. A segmented
input with wide offsets would let the K parser cover this case itself.

## Full integration

Both stock and adapted Cargo runs exit 101 on rustc 1.100.1. The notes
instruction ceiling is 33,762,858. This run measured 34,201,041 on stock
and 34,307,633 on the adapter. The targets reporting failures were
compile_cost, it, llp1248_wave1, pages, ported and vnext. Both runs
also aborted with `fatal runtime error: stack overflow, aborting` in
stack_depth::deep_whens_fit_a_small_stack. See the full failed names
and abort records in evidence.json. A clean differential leaves all
three source files below rung 3.
