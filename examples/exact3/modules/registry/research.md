# Registry experiment

## What moved

K builds the locked roster, materializes schemas, generates host support,
resolves the manifest, sanitizes release records and controls the exporter.
The production K has no Rust callbacks. The source comments that mention
62 packages are stale. The pin contains thirteen. The last two are
local-server (Tier1B, Wave1B) and keyboard (Tier1A, Wave2). Sorting
manifest keys must preserve these source positions for the tags.

There are no local substitutes for other Exact3 crates. The build joins
reachable declarations from unmodified vendor copies of the thirteen
package schema providers, module schema and base snapshot 007. It checks
each file against its published source. Door, doubles and secrets are
dependencies of the Rust tests. This port claims no work in those crates.

The schema port's row format keeps the adapter independent of JSON.
K reads the package declarations into typed rows, validates schemas,
chooses filenames, computes declaration JSON and sorts keys. The host
fulfills requests for metadata, iteration, file type, bytes, exclusive
creation, write, close, rename and cleanup. K retains control after
each completion. In particular a failed create does not grant ownership
of an existing temporary file. A failed write must close the owned
file before removal. Failure to clean up leaves the primary error intact.

Three local operations proved useful. mr_replace skips a whole UTF-8
match, then later passes see inserted placeholders. mr_next keeps the
last matching tuple in a duplicate-key run and visits distinct names
in byte order. mr_read_map implements ordered map insertion semantics
for deserialization. Repeated scans cost quadratic time on many distinct
keys. The roster is fixed, while user-supplied JSON can grow.

## Correctness and limits

The oracle extracts the E14 and declaration drift fixtures from the
pinned tests. All zero-argument roster and schema calls share the same
input. The CLI harness checks the exit code, stderr and preservation
of the supplied destination. The replay uses 152 Rust data vectors
and three usage vectors. It also composes declaration list cases,
exercises fourteen scripted host traces and checks private boundaries.
The host traces include synthetic I/O errors, stale completions and
capacity retries. The seven real filesystem comparisons use the two
binaries on isolated copies, including a symlinked directory, a linked
file, a subdirectory, an unknown file, a missing directory, creation
and replacement. The injected cleanup failures are simulated.

K validates UTF-8, keeps Unicode whitespace trimming and honors the
Rust digest rule. The error asks for hexadecimal but the code checks
only the length in bytes. The native generated comparison uses the
original Rust functions and the K bindings. JSON success compares
typed rows and the exact compact encoding. JSON refusal compares status.
The arbitrary generic Serialize and Deserialize traits of the five
public value types stay in Rust for callers. The K codec does not
duplicate the error messages of arbitrary deserializers. No registry
algorithm uses those traits in the adapter.

Single rows, including expanded output, must fit the u32 slice ABI.
Rust can represent larger values. Output retries saturate at the ABI
limit. The largest fixed work areas hold only the pinned schemas.
The timing run and seeded comparisons do not establish behavior for
multi-gigabyte records. The Rust test files stay unchanged. Only four
provide inputs to registry operations. Sixteen exercise unrelated
dependency interfaces or support platform suites. Their own results
do not count as K replay. A platform test that reuses the fixed roster
can supply that input even while its platform build remains ignored.

## Misses and fixes

* The first replay returned zero in test_fs_11 on Pilot, native-o3
  and native-asan-ubsan. An iterator error supersedes preceding unknown
  names. The buffer must hold the transient error too. The corrected
  trace supplies that space and a separate case retries a short loan.
* The first declaration mutation survived with
  `declaration.lsrk:40 not -> (removed) SURVIVED`. Comparing the complete
  plan and a valid schema followed by each invalid one refused it.
  The automatic sweep samples one mutation per implementation file.
  The named faults target specific observable behavior. Neither is an
  exhaustive enumeration of changes.
* The adapter's first test build failed at src/tests.rs:959:31 with
  ``error[E0425]: cannot find function `export_declaration_json` in this scope``.
  Restoring the test-only schema import fixed it without editing tests.
* The first standalone Wasm link reported
  `error: stack frame size (131296) exceeds limit (65536) in 'laser_mr_manifest'`.
  The other frames were 82,064 bytes in mr_collect and 131,120 in
  mr_support. The library requests a 1 MiB stack. The replay needs
  space for fixtures too and requests 4 MiB. The join normalizes tabs
  after selecting complete K definitions. The initial join of a tabbed
  codec test and space-indented dependencies failed with
  `K line 4956: mixed indentation. Use one tab or two spaces per level throughout the file`.
* The repository-wide diff check flags
  `vendor/schema/fields.lsrk:172: new blank line at EOF.` That file is
  identical to the shared source. Removing the line would fork it.

## Repository checks

The shared host timed out three times under npm run check, at 60.64,
60.03 and 60.11 seconds. The final invocation with the new files
tracked ended with the following output, with the Node path abbreviated.

    caps tests: spawnSync node ETIMEDOUT
    issues: spawnSync node ETIMEDOUT
    LLP references and metadata: spawnSync python3 ETIMEDOUT
    Gate exceeded its 60-second budget.
    4 check(s) failed in 60.11s.

Following compiler update 2, all four commands ran separately after
each timeout. In the last set node scripts/caps.mjs passed seven budget
categories, node scripts/caps.test.mjs passed 22/22 and node
scripts/issue.mjs check passed issue formatting. python3 ref-check
reported 337 LLP documents and 2,307 references in 60,956 files with
zero errors and zero unchecked.

A rerun against the same Cargo target after changing the workspace
directory failed with `AssertionError: ('missing', b'')`. Cargo had
reused a stock exporter compiled with the previous CARGO_MANIFEST_DIR.
The missing-directory case exposed it even though the Rust tests had
passed. Copying the crate with fresh file times forces the embedded path
to be rebuilt while preserving source bytes. The stock binary then
passed all seven private directory cases. One earlier staging run
was stopped while waiting for the Cargo build lock to restart with
the final adapter and substitution controls.

## Recorded result

On compiler 3214567e and Exact3 fa6a2bcc with rustc 1.100.1, Lean
approved 1,871 sites and retained 1,440 run-time checks on each of
native64 and wasm32. All 180 tests agreed across native-o3, native
ASan and UBSan, Pilot and the Wasm replay. The harness refused 29
named faults and seven sampled kmutate faults. No sampled survivor
remained.

| Native differential | Result |
| --- | --- |
| Sanitizer | 1,000,000 equal records |
| Manifest | 224 equal manifests, 999,776 equal errors and 128 invalid UTF-8 refusals |
| JSON | 290,389 equal decode and encode pairs and 709,611 invalid JSON and loan refusals |

Cargo ran the same registry test names twice, with 42 passes and
23 upstream ignores each time. The check compares every Rust test
file byte for byte before testing the adapter. It refuses a stock-only
run and thirteen missing call markers. The separate substitution
controls compile eight bypass executables. Each calls K but returns
the Rust answer. Perturbing nine valid binding results distinguished
the actual adapter from each bypass. These probes run only after
the normal test suites. The check restores the normal build afterward.

Cargo tree found zero reverse dependencies. The downstream evidence
comes from the entire unmodified web/tests/package_admission.rs target.
It consumes generated declarations through the filesystem. The stock
target passed 2/2. The K exporter then populated an empty directory
with thirteen byte-identical files. Withholding device.json produced
the expected failure in static_publication_preserves_manifest_admission_issues.
Restoring it gave 2/2. Rung 3 here covers that file consumer and the
registry tests. It makes no claim about other web test targets.

## Timing and memory

The optimized sanitizer benchmark compares 5,000 cloned release records
of eight lines per arm. The K path includes allocation, loan encoding,
the generated binding, scratch space and reconstruction. Seven pairs
alternate execution order and have a second Rust control. LTO is
disabled for Cargo release builds. The raw samples are in
oracle/baseline.json. Median time was 5.629 ms for Rust, 18.681 ms for
K and 5.100 ms for the Rust control. K took 3.32 times the Rust median
on this loaded arm64 Mac. The child process peaked at 2,555,904 bytes
RSS across both arms. The combined peak cannot isolate K memory cost
and this shared-host run does not establish a stable ratio.
