# Design rows

## Friction

* Each mutable slice needs its own edit keyword. Writing
  `edit kept, omitted: Slice[u32]` produced
  `[LSR1003] cannot write to read-only slice parameter omitted`.
  I used `edit kept: Slice[u32], edit omitted: Slice[u32]`. A
  group annotation could cover both if the syntax distinguished it.
* For a prefix of writable storage, I wrote
  `edit dst: dst.as_mut_slice().take_mut(0)`. The shorter
  `edit dst: dst.as_mut_slice().take(0)` gives
  `expected MutSlice[u32], found Slice[u32]`. I wanted the slice
  operation to infer the writable loan from the edit argument.
* For growing scratch IDs I used a caller loan
  `edit ids: Slice[u32]`. I wanted to grow an Arena in K and call
  `cl_rows_grouped(keys:,edit dst: ids.as_mut_slice())`.
  The compiler reported `[LSR0107] Error line 4473:3 (1186245..1186306): unknown Arena method \`as_mut_slice\``.
  The caller provides one disjoint ID per occurrence.
* The original class cross product had nested loops in
  `cl_control_roles_rows`. The output included
  `new.cl_control_roles_rows (function 283), declared on K line 3629: Lean cutpoint check failed. Function not proved. See loops on K lines 3633, 3637, 3639, 3643.`
  Splitting the work into cl_dr_extend and cl_dr_given handles this.
  I would prefer an indication of the conflicting loop invariant.
* A K record name left in a comment must not count toward the import
  list. The minimal projection `from "types.lsrk" import ClRow`
  followed by `// ClRow` and an unrelated scalar function produces
  `[LSR0202] unused import \`ClRow\` from module \`types\` (Go/Roc hygiene rule)`.
  The trimmed mutation runner now excludes comments. A generated
  import list based on lexical uses would save this pass.

* Putting validation, symbol lookup and literal scanning into the same
  cl_rows_select loop caused a Lean cutpoint failure. Splitting the
  walk into cl_dr_candidates, cl_dr_any_word and cl_dr_literal_hit
  verified. An invariant diagnostic at the offending edge would help.

## Retaining the bound design generation

One capability holds theme/rows.rs at partial, 1,211 physical lines
counted once. The capture needs to keep a typed design generation
from scan through later calls to check and first_failing. That includes
the live syntax, typing, declared fonts and bound context addressed by
ClRow. The file size is the credit held back, not a measure of Rust
work remaining. The other two assigned files have no such dependency.

The lead now supplies visit IDs, cached name table handles, class
sources and tuple text selection. Each works within one invocation.
A ClOccurrence refers to an external Expr. Neither ClDesignState nor
ClThemeStore contains a callable LowerCx, and a ClClassSource alone
does not synthesize a conditional attribute. The detailed missing
loans and replies are in NOTES.md.

The design writer supplies the K leaf visitor and word scanner.
Its retained scan and bind functions still lack a callable generation
carrying these payloads. Scope and shape services, the quiet sink and
the provider objects still live in Rust. See NOTES.md for the requested
producer interface. File observations are Path::canonicalize,
std::fs::metadata and Metadata::modified. K issues and checks each
request and short-circuits on a changed resolution.

[The small case](repro/capture.lsrk) isolates the direct Rust bridge.
From this group with the lane environment loaded, run

    mkdir -p "$LANE_ROOT/scratch/repro"
    cp ../types.lsrk repro/capture.lsrk "$LANE_ROOT/scratch/repro/"
    cd "$LANE_ROOT/scratch/repro"
    "$LASER" build capture.lsrk --release --lean --static-lib libcapture.a --emit-abi abi
    grep cl_rows_store abi/capture.{h,rs}

On 3214567e49a7 the build succeeds. The two generated lines are

    abi/capture.h:uint32_t laser_cl_rows_store(LaserArena * rows, uint32_t attr, bool *out_ret);
    abi/capture.rs:    // C only. No Rust ABI for cl_rows_store.

A generated Rust owner with typed generation loans would enable the
direct arena route. Borrowed arenas already work inside K. An owner
entry on its own cannot materialize the missing provider payloads.
The actual integration dependency is the shared producer described
above. The repro only shows why exporting its arena directly to the
current Rust caller does not provide that bridge. The overlay uses
disjoint slices and invocation-local arenas for now.

## Shared checks at e8e8008207

The parent coverage audit now passes. The earlier bundled.rs
disagreement no longer blocks this checkout. Parent assembly stops
at groups.py:63 with
`ValueError: unreviewed vendor difference: controls/vendor/color/common.lsrk versus vendor/color/common.lsrk`.
The check exits 1 before compilation. The shared gate stays enabled.
See joined.json for the run and tool identities.
