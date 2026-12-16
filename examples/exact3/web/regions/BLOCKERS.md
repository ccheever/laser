# Web regions blockers on compiler update 7

Run `./check.sh boundaries` in the group with the lane environment.
The seven files under `repro/` join directly to production K and
exercise both sides of the dependent decision. The compiler accepted
all seven on native O3, ASan/UBSan and Pilot. The missing capabilities
are upstream services. There is no compiler rejection to reproduce.
These tests isolate what changes when a fact is absent. They do not
count as Rust comparisons.

Each row identifies one necessary capability. The fractions measure
the inclusive source ranges in the pinned Rust tree tied to that
capability. They include K decisions that consume the fact and remain
dependent on its producer. Other unported work is named in coverage.csv.
The complement of a fraction is not a port percentage.

| Rust source under web/src | Capability holding back integration | Affected ranges and share | K example |
|---|---|---|---|
| literal_regions.rs | Settle the document URL to the projected route arms used as walk roots. A missing access changes whether two documents conflict. | 365–395, 31/431 (7.2%) | [Cross-document access](repro/literal_regions.lsrk) |
| region_cold.rs | Project the cold plan into a complete page activation, including the controls and runtime. Without the body even the wrapper is invalid. | 487–501, 15/541 (2.8%) | [Activation](repro/region_cold.lsrk) |
| region_drafts.rs | Supply scalar::script after settling the page and lowering expressions. An empty script permits a query shell while a missing script requires dynamic emission. | 294–305, 12/601 (2.0%) | [Script and sample decisions](repro/region_drafts.lsrk) |
| regions.rs | Return the value and reads actually taken by a timer guard. Omitting a read can wrongly drop a timer. | 570–612, 43/759 (5.7%) | [Tracked guard](repro/regions.lsrk) |
| regions/eligibility.rs | Classify expressions with url_inputs::reads. A stack view that reads the URL needs a router even without a slot load. | 249–255, 7/306 (2.3%) | [URL read and transitive input](repro/eligibility.lsrk) |
| regions/name_guards.rs | Obtain view and root VM completions with distinct failure and non-Boolean outcomes. The latter must never retry at the root. | 167–169, 188–197, 13/209 (6.2%) | [VM request](repro/name_guards.lsrk) |
| scalar_region.rs | Lower a plan expression in the activation scope with its helper definitions and diagnostics. A span alone cannot supply its bytes. | 181–184, 254–255, 263–264, 271–272, 10/315 (3.2%) | [Binding span](repro/scalar_region.lsrk) |

The adapter uses the existing Rust producers in a private workspace.
K holds indices, tagged results, byte spans and explicit request state.
The plan still owns the snapshot, lifetime, lazy cache and dependencies.
No owner has been removed from shipping Rust. See [the lead requests](NOTES.md).

## Second audit

The shop test needs the pinned TypeScript tool cache for both providers.
With an absent EXACT_TS_TOOLS_DIR, stock and adapter fail at
data_split_tests.rs:891 with missing bin/esbuild. The [control](tool-gap.json)
still detects every skipped binding. The reviewer did not supply a Linux
panic log, and the lane has no Linux runner. The scoped comparison now
keeps both diagnostics. Browser comparisons still need playwright-core.

## Friction

A single returned slice cannot address an arbitrary Rust String. The
loader now transfers UTF-8 pages, sanitized fragments, slot indices and
u64 absolute offsets. A writer parameter able to flush directly into a
host-owned growable buffer would remove the copy and let K keep the
cursor inside one invocation. The seven partial sources still have
single-buffer operations. The paged tests cross 2^32 arithmetically
without constructing a four-GiB String.

A mixed parser loop and counted writer in web_regions_query failed
Lean's cutpoint check. web_regions_query_rows now handles just the
parser loop, leaving the writer in web_regions_query. A single function
with a checked output cursor would avoid the split.

The plan reader's no_alloc proof did not cross an import of base_validate.
Staging the full text module twice gave duplicate native exports. The
isolated build stages just private base_scalar and base_validate bodies
with the reader, as the route owner does. The web join uses one public
copy. A checked effect on an import should suffice.


A duplicate name for the draft press target selector collided with the
literal action helper. A declaration scan before staging caught it.
The exported name is now `web_regions_press_targets`. A qualified
module import that retained the group namespace after joining would
avoid hand-managed global names.

A parameter called `when` gave LSR0013, “expected expression” near
the end of the signature. `is_when` compiled. A diagnostic pointing
to the reserved identifier would shorten this investigation.

The request-render exclusion initially appeared in both address
detection and data eligibility. This masked the original seeded
admission in the route-requests fixture. The exclusion now belongs to
address detection and the test checks both the real and overridden
answer. The corrected scoped run passed all 25 active tests.

On update 6 a pending-row allocation failure can be tested by lending
a small budget to a copy of the graph walker. A zero budget is unlimited.
For a u32, one byte refuses the first push and four bytes allow just
the root. The production function stays unbounded. Borrowing an empty
slice before filling its array gave LSR1003 in the new defer test.
Moving the write before the loan resolved it.

## Earlier compiler change during the integration run

The full check started under update 4. The sourced compiler changed to
91ed8193ec878057442a32463ff2c33e4a7b57be during Cargo integration.
A clean-cache release build of the unchanged base snapshot 006 number
module then failed on base_scale10 and seven other functions. The loader
needs base_display for numeric JSON cells. The minimal case reduces the
second loop of base_scale10 to its power accumulator. The upstream Rust
entry is web/src/regions/loader.rs lines 6–8, the serializer for rows.
The new pin blocked renewing the proof for the entire production unit.

From this group, with build outputs in scratch, run

```
"$LASER" build repro/compiler/cutpoint.lsrk --release --lean --json --static-lib "$TMPDIR/libcutpoint.a"
```

With a fresh LASER_CACHE_DIR the compiler returned 1 and printed

```
Lean certify gate failed on `cutpoint` (2 residual site(s)): cutpoint.web_regions_power (function 0), declared on K line 2: Lean cutpoint check failed. Function not proved. See the loop on K line 5.
```

The required capability is verification of the bounded multiplication
loop with runtime checks retained. No private fork of base, reduced
proof level or compiler modification was used.

**Resolved during rollout.** At 09:19 Pacific on December 15 the
matching Lean checker replaced the previous executable. With the same
compiler and unchanged source, the reproducer certified on a fresh
cache, the route probe built, and the native and wasm builds passed.
The failure above was transient. The seven missing services remain.
