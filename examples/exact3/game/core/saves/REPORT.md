# Game core saves audit response

All [seven assigned rows](coverage.csv) reach rung 3. Three source
files remain partial (2,007 lines). Four test files are replayed (1,243
lines). No file has a highest rung of 0, 1, 2 or 4. The two reviews
and earlier fixes are in the [audit response](AUDIT-RESPONSE.md).

## What moved into K on Update 6

1. **save.rs** — K [binds saved names](capabilities.lsrk) to capability
   payloads, returns the first unknown name and checks the content
   digest exemption against typed initialiser rows. The live restore
   path reuses K's resource slot table. Rust still invokes the registered
   game implementations.
2. **save/migration.rs** — K [permutes and frames](arrange.lsrk)
   the shape and payload bytes in stable order. It builds the descriptor
   table and keeps columns separate from resources. The adapter no
   longer drains Rust collections or reorders their owned values.
3. **save/adopt.rs** — K [builds Data nodes](description.lsrk) from
   borrowed declaration rows and writes the canonical description.
   The adapter maps K's emitted label bytes to a static reference.
   The Rust label cache is gone.

The compiler now accepts a named operation bound to a concrete function.
It still cannot store a game-provided decoder or migration function for
later dispatch. The const label interface also remains open. These gaps
keep the source statuses unchanged.

## Results on Update 6

The full pre-change baseline on 335a4d45 reproduced the Update 5 counts.
The [new receipt](evidence.json) records compiler 335a4d45,
Rust 1.100.1 and Exact3 fa6a2bcc on Linux x86-64. All 20 assigned Rust
tests ran unchanged. [Research](research.md) records the changes and failures.

| Check | Result |
| --- | --- |
| Native64 and wasm32 Lean | 1,466 of 2,503 approved, 1,037 residual per target |
| Combined 203-source Core library | 6,860 of 12,500 Lean sites approved on both targets |
| Stock Rust | 17 fixture tests and seven matching tables |
| Generated comparisons | 2,655,998 trials for each of six entries and 1,000,000 complete rewrites |
| New typed inputs | 1,000,000 comparisons each for bindings, content policy, migration ordering and description bytes |
| Three-arm replay | 226 main and 26 diagnostic tests passed |
| Wasm | 2,090 comparisons passed |
| Integrated Core and Drift | Core 887 passed, 19 ignored. Drift 16 passed |
| Additional save-check tests | 45 passed across eleven files |
| Stock and integrated traces | 122 registration and adoption rows, six candidate traces, 25 diagnostics and 21 large-frame rows matched |
| Adapter controls | 42 of 42 bypasses refused. Five successful-result edits detected. Changes to each of three header fields reached all eight valid rows among 70 inputs |
| Named mutations | All 35 rejected |
| Updated K files on 335a4d45 | [120 edits](mutation-update6.tsv), 118 refused and two equivalent |
| Unchanged files on 91ed8193 | [440 edits](mutation-audit.tsv), 434 refused and six equivalent |

The unedited default check passed from an archive of 42b411ba37 with
fresh build and compiler caches. The new receipt was byte-identical
to the committed one. All 51,329 regular file hashes matched afterward.
Both group ledger modes passed and each assigned Rust path appeared
once across Exact3.

The unchanged Rust capability test failed when the harness swapped
two payload indices, rejected the digest or changed the migration
result. Corrupting the first description changed adoption from
continued to restored. Changing the emitted label changed the public
text to restarted. The control traces matched stock Rust.

The [eight equivalent edits](mutation-survivors.tsv) have individual
arguments. No mutation timed out. The standalone build with both Rust
source variables unset reproduced the joined source, native archive,
bindings and Wasm byte for byte.

The [identity benchmark](bench-update6.csv) measured medians of 26.30 ms
for Rust, 9.59 ms for K and 26.29 ms for the Rust control across batches
of 500,000 calls. Peak process RSS was 10,752 KiB. Concurrent builds
and the small fixed header limit the scope of this measurement.

## Remaining work

- **Save.** Registered games need K resource codecs, capability owners
  and a live World provider. Rust constructs the simulation, settles
  queued values and rebuilds derived state. Affected regions span
  417 of 956 lines. The segmented Rust reader handles another 140 lines
  for saves over u32::MAX bytes after K reads the header. Moving those
  reads and supporting large writes need separate section loans with
  a 64-bit cursor. The current writer requires each buffer to fit one
  K slice.
- **Migration.** Rust retains registration storage, typed transforms
  and defaults, recursive shape traversal, conversion and column hooks.
  Registered games must supply their K implementations. Affected
  regions span 409 of 914 lines.
- **Adoption.** The generated runtime binding cannot supply the
  original const as_str method. Rust reports E0015. The affected
  method spans seven of 137 lines. All region sizes include some work K performs.
- **Host checks.** I checked the Python 3.9 grammar and malformed rows
  on Linux. I had no macOS arm64 or Python 3.9 runtime. The optional
  Guide test requires ALSA development metadata. The host reports
  `Package 'alsa', required by 'virtual:world', not found`. Drift is
  the complete dependent.

[The lead requests](NOTES.md) describe the remaining provider needs.
The lane blocker report contains the source ranges and minimal
reproductions, including the successful named-function control.
