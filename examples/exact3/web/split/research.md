# Web data split port study

| Type | Status | Systems | Author | Date |
|---|---|---|---|---|
| Research | Draft | Laser K, Exact3 web | Codex | 2026-12-15 |

This is a lane appendix to the parallel port study. The brief limits
writes to this group and bars reviewers. Astra 6.3, Fable and Neon have
open seats. No independent review was conducted. This draft proposes no
language change. No adoption is recommended.

## What K owns

[observed] The staged checkpoints started with the runtime writer, then
added document admission and boot, route recognition, common declarations,
exclusive arm movement and publication. The [interface table](README.md)
names every dependency that remains in the host. This is partial coverage
of all three Rust sources. The generated bindings cross a safe Rust
interface in a separate library because the web crate forbids unsafe code.

[observed] The source graph uses unchanged base snapshot 006 under vendor.
The K portions use base text validation, comparison, search and
JSON quoting. SHA-256 and encoding come through the regions and chunks
helpers. [Staging](oracle/siblings.py) imports the same-crate implementation
of chunk addressing and map integrity. It removes a redundant routing
import and an unused display import in scratch. No private replacement
of a shared Exact3 crate was added. The lead join also needs routing.
Omitting it in the first combined build left routing_bytes.lsrk unresolved.
Adding the owning group resolved it. The [lead recipe](oracle/joined.py)
verified and built both targets with all eight groups. Each had 5,670
approved sites and 3,099 residual checks. All 13 split exports survived.
The lead's embed smoke check ran 189 wasm calls. It tests the combined
artifact's embed interface. The split tests use the smaller staged graph.

[observed] Rust supplies the plan bytecode and Oxc scope and reference
facts. In K, sorted name indexes replace binding maps. One graph stores
the queue, reach and owner state in five words per declaration statement.
An arm's dependencies may also be reachable from the rest of the library
or another arm. Such declarations remain in the library. The tests include
shared dependencies, live writes, reserved bindings, plain calls that must
preserve the receiver, shorthand and the 1,023 to 1,025 byte boundary.

[observed] All tables and buffers have one call lifetime. The caller
allocates, drops and retries. K validates the table shape and owns its
contents during the call. Slot plus one leaves zero available for no
enclosing node or arm. A rejected edit cannot commit. Independent parse
and publication failures still need Rust. No test demonstrates K ownership
of an entire publication or its cleanup.

## Reproduction and counterexamples

[observed] The [evidence](evidence.json) records compiler and reference
pins and all stages. The reference harness adds tests beside the original
private bodies in a disposable copy. It widens boot visibility and does
not alter the oracle logic. Existing Rust test files are compared byte
for byte with the pin. The selector cases are taken from real plans.
Most library and arm vectors are constructed cases. The private runtime
and route_module differentials use the original function source extracted
for rustc. Those two differentials alone cannot establish crate parity.

[observed] The unmodified reference passed 16 split tests. The first adapter
passed 13. Three boot vectors then failed on every K build, with 109 of
112 tests passing. The failure in the Rust tests included this message.

```
index.html has no boot that opens the runtime
```

The generated boot omitted the closing parenthesis on the runtime import.
Fixing the bytes made the three vectors and all 16 tests pass. Rerunning
after moving the route views and publishing the import map kept all 16 green.

[observed] The 123 Rust vectors comprise 85 selectors, 15 library cases,
12 arm cases, four publications, three boots and four runtimes. Eleven
additional tests cover limits, internal shape and misuse. All 134 passed
optimized native, forced checks with ASan and UBSan, Pilot and wasm32.
Eight direct wasm ABI checks also passed. The native module differential
covered 1,000,000 seeded inputs, including short outputs, invalid UTF-8,
malformed wrappers and a byte beyond the output boundary.

[observed] Three of 18 sampled source mutations initially survived.
The tests now reject each one. The table records the first failure.

| Site | Accepted change | Missing observation |
|---|---|---|
| documents.lsrk 95 | row divisibility check replaced by false | Malformed route and path tuple |
| library.lsrk 288 | != changed to == | Retained count in a now empty activation |
| arms.lsrk 188 | or changed to and | Invalid dispatch and selector shapes independently |

All 18 were refused after the additions. The zero-result bypass experiment
also has a failing witness for each of the 13 exported split functions.
That experiment changes direct replay calls. It cannot detect Rust work
left outside those calls. Mutation sampling leaves untested combinations.

[observed] The five complete app builds compared identical file sets and
contents, 52 files and 833,455 bytes in all. The raw comparisons used
build_unmeasured with development disabled. The reference digests in the
ledger identify the trees. The case order matches [sites.rs](oracle/sites.rs).

| Fixture | Files | Bytes |
|---|---:|---:|
| Notes | 8 | 98,371 |
| Routed fixture | 9 | 67,981 |
| Read routes | 9 | 66,234 |
| Stack routes | 10 | 93,129 |
| Shop | 16 | 507,740 |

## Authoring and performance

[observed] Named slice arguments make ownership and edit permissions easy
to review. Flat tables need repeated width and position checks. A mutable
loan of an Arena[u32] failed with LSR0107. Checked prefixes of caller
storage worked. A single combined declaration walk also failed to verify
with Lean. Splitting the read set, intersection and pruning into bounded
helpers worked. No isolated Lean counterexample was retained, so this is
authoring friction only. The lane blocker file records the arena reproducer.

[observed] The runtime benchmark alternates paired batches of 10,000 calls
after one discarded warm-up pair for each input. Both allocate and compare
every byte to the same answer. Rust uses the pinned format expression.
K uses the generated ABI with a zeroed destination and checked conversion
back into a String. Both implementations run in one process. Peak resident memory was 2,588,672 bytes. The [raw pairs](baseline.json)
give these batch medians and observed ranges in milliseconds.

| Input | Rust median [range] | K median [range] | Median paired K/Rust |
|---|---:|---:|---:|
| No library | 0.987 [0.884, 1.296] | 10.027 [9.515, 10.612] | 9.68 |
| With library | 1.091 [0.842, 1.802] | 13.180 [12.425, 14.497] | 12.38 |

[observed] K lost all 14 pairs. This is one loader microbenchmark on a
shared host. Seven pairs per input and one combined RSS cannot establish
uncertainty for a full build or memory by implementation. No integrated
optimized comparison was run. An earlier run without RUST_TREE raised
KeyError. The launcher now uses the reference under LANE_ROOT when present.

[inferred] Packing the entire plan for each selector query and repeatedly
validating strings could dominate a real build. Profile the integrated
publisher before changing either. Reuse validated inputs only with a
lifetime guarantee from their owner. Compare equivalent optimized Rust and
the shipping configuration, including allocation costs, before considering
adoption. The measurement does not justify switching to K.

## Limits of the integrated runs

[observed] All 16 split tests reached K. Two exercise eligibility alone.
For the separate trace run the harness included web_regions_read and
the regions owner's data_eligible conversion. The generated safe binding
records only a completed call and associates it with the Rust test thread.
The loader is called inside the publication graph. The trace sees calls
from Rust to K, so it does not count that internal edge separately.

[observed] The first routes run had 84 passes and seven failures. Two
tried to create files under a missing workspace target directory while
Cargo used an external target directory. The rerun created the scratch
directory and both passed. The other five failures remain in the ledger.
The additional dependent exact-sdui-server passed 40 cases. Its live
web tests build sites before returning early when Playwright is absent.
That result supplies no browser execution evidence.

[observed] A preliminary exact-session-web attempt produced six passes
and 65 failures across its library and conformance suites. The CLI target
was interrupted after discovery of a literal /tmp path and nested Cargo
invocation. Some temporary files may have been created there. No completed
CLI count is claimed. Representative output follows.

```
error: Cannot find module '$TMPDIR/reference/node_modules/playwright-core'
path must be shorter than SUN_LEN
error: test failed, to rerun pass `-p exact-session-web --test cli`
```

The first web invocation was also stopped during compilation to address
a hardcoded temporary directory. For the completed run a Node preload
redirects only the literal /tmp/exact-p2-sh- prefix to scratch. This
preserves file I/O and leaves the test source and assertions unchanged.
The two Rust files assigned to this group are checked against the pin
before use. The full suite still fails. No snapshot or byte ceiling was
updated. See [evidence.json](evidence.json) for the failures and the
selected comparisons with unmodified Rust.
