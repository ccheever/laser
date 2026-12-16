# Android tool experiment

Sections follow the order of implementation. Early checkpoints record the boundary at that time. The README and coverage.csv describe the latest code.

## World names

The comparison covers the private Cargo name predicate through the public world_stem entry. K trims Unicode scalars with base snapshot 007 (text unchanged since 006), validates every byte, strips the prefix once and returns offsets into the immutable caller input. Rust still materializes owned results and formats errors. No allocation or release crosses this call. Caller-local storage follows the reserve-before-publish pattern of directory.lsrk and layout_graph.lsrk. No example source was copied.

[Paired samples](oracle/bench.json) include Rust result allocation and formatting on both sides. Each arm ran 330,000 calls per sample. K was slower on all six pairs. Process high-water RSS includes the executable, startup and allocator, so this comparison cannot isolate a per-call allocation cost. It says nothing about integrated APK performance. No optimization was attempted.

The short prefix check first trapped on a one-byte name. The revised guard and the invalid UTF-8 test protect different boundaries. See the [mutation run](oracle/world.tsv). The Rust oracle uses actual test literals and also compares a seeded million strings against the native ABI, including the full public error. Pilot and the two native test builds compare the packed result on the smaller committed corpus. The compiler pin comes from the environment because the generated binding header names the working tree.

## Dependencies

base/text.lsrk equals snapshot 007 byte for byte (unchanged since 006). No local substitute is needed for the world name algorithm. App JSON, workspace TOML, package discovery, generation and file effects remain Rust at this checkpoint.

## APK isolation

All three portable builds and wasm32 replay 106 more vectors. Native differential runs one million iterations with mutated APK and shader bytes and generated text. The oracle links the original library for public world names. It also compiles private Rust functions and the original test ZIP, ELF and shader constructors verbatim with parent visibility in a temporary module. Those are isolated comparisons. The CLI cases include all flags, missing values, overrides and native-view conflicts. The generated corpus does not cover every grammar or every CLI combination. The signer oracle initially found a single-letter digest in the word certificate. It now measures the actual digest after its label.

K owns ZIP32 bounds, local and central field agreement, UTF-8, ELF PT_LOAD constraints, signing block framing, entry exclusions and byte accounting. It uses fixed scratch slots for the six admitted names and commits seven u64 outputs on success. Ordinary failure identifies the diagnostic, entry span or segment. Rust renders diagnostics and retains the call to inspect the signed APK. The package, media, DEX numbering and argv routines operate independently of SDK state. The selected game functions parse shader and asset framing and distinct signer digests. Rust still drives the game and hybrid scans and owns most of the release checks. Vendor directories contain the available Exact3 production sources and shared declarations. Only listed joined modules participate in the build.

The scratch overlay links the generated bindings at runtime, replacing selected functions by name. The unmodified APK scheduling assertion fails on the original and the overlay. No test has been skipped to obtain a green check. Files with any incomplete logic stay partial. No test row claims whole-file replay.

## Host transitions and text

The 263-case replay adds byte comparisons for the two Activity variants, their labels and manifests, Hello arguments, release hashes, resource paths, Kotlin strings and lower-case hex. SHA-256 and quoting use the unchanged base snapshot. The build joins the files and normalizes indentation and module imports only in scratch. Neither the Rust tree nor its templates are needed for the K build. SDK rust-src, delivery and Gradle requests use operation codes with explicit completions. Refusal stops the driver. Private tests check the next operation on failure and a malformed completion. These are synchronous operations. A caller can drop unpublished work between calls. There is no claim about asynchronous cancellation or recovering a published filesystem change.

The ledger row ABI is three rows of seven counters. K checks multiples before measured limits and reports every excess bit in a row. At this point Rust still constructed the TOML values and diagnostics and drove the live build. Later checkpoints add K table decoding and a runtime step driver. In particular the brief's end state for dependency ownership is not met. The collected dependency sources have not been linked into a unified plan, delivery or module owner. No substitute emulates an absent decoder or cryptographic check.

## DEX class definitions

K validates supported versions, file and container sizes, endian, the three referenced tables, every class and descriptor index, canonical ULEB128, modified UTF-8, surrogate pairs, UTF-16 counts and descriptor grammar. A successful call publishes one dotted UTF-8 name. The initial Rust adapter owned the set and checked duplicate insertion across definitions and DEX entries. The game checkpoint below moves the single-file set to K. It lends a full DEX-sized scratch buffer. That choice avoids a fixed limit but costs memory and is not an allocation-parity claim.

Forty-two DEX vectors and one million deterministic single-byte mutations compared to the original collect_dex_classes. The native comparison checks errors and the resulting set. The portable vectors compare status and individual decoded bytes. Malformed-table coverage includes DEX 041. The SHA, DEX and template work has no separate speed comparison.

## Inspection and app selection

K checks launchable badging, manifest attribute spans, signature schemes, export lists, driver and Naga symbols, dynamic palette presence and raw WGSL markers. The adapter reads the SDK reports, renders errors and still extracts some diagnostic text. The joined module includes the unchanged schema Android manifest merger and plan node predicates. Rust lowers the plan nodes and module records to their input arrays. The dependent implementations are called at run time. The caller still decodes the plan and selects modules.

The app.json reader uses the snapshot 007 pull scanner (unchanged since 006), key comparison and unquoting. It selects only a root worlds field, respects last-wins duplicates including escaped keys, and checks the sole surface rule before publishing offsets. The original errors include sorted object keys or JSON values, so Rust still renders them on failure. The portable comparison records status and output bytes. Native additionally compares a million generated JSON inputs to serde_json and parse_worlds_value. Depth, extreme numbers and the entire invalid JSON language have not been qualified. Vendoring the four shared type and schema inputs requires joining modules with types and functions together. No types were forked.

## Build driver and vectors

The scratch build_with now requests its steps from K. It holds filesystem and SDK handles, the closure and the pending outputs. K selects the optional Hello and delivery branches, stops at the first failed operation, and permits publication only after verification. Rust still owns cleanup through TempDir, individual SDK operations, the signing command and their arguments. The operation-order tests inject a failed completion at each step. A normal run does not exercise signing on hardware.

K checks vector frames with an open-addressed index of byte offsets. This admits site zero and u32::MAX, resolves aliases only backwards and preserves the first error for invalid duplicate records. Tests include every prefix of 13 streams and 12,000 byte changes plus recorded cases. The host lends scratch sized by the shortest record. The class and APK integration still depends on Rust for canonical vector baking.

Other comparisons extract the Rust JDK major check, SDK library filename rule, product switch, Gradle preconditions and pin merge. The 16 combinations of optional Gradle files use real files in scratch. The first pin keeps its original provenance. Runtime product names come from K and are cached in Rust to satisfy static lifetimes. K received separate edit annotations on each writable slice after LSR1003 rejected the grouped parameters.

## Game and delivery cases

K scans the signed game package and returns the library and both shader payload offsets in canonical order, together with all eight counters. Duplicate entries, malformed DEX, duplicate classes, missing entries, compressed entries and malformed Vulkan bundles use separate refusal codes. Canonical lengths, MUTF-8 and descriptor grammar make the original string bytes usable for equality. An index stores the offsets and resolves collisions by byte comparison. Only the single-file lookup uses this index. The hybrid scan still combines names across multiple DEX files in a Rust set.

The native harness checks 1,000,000 byte changes to the original game package fixture against the Rust function, including complete diagnostics and the returned payloads. The portable corpus adds 23 game archives. The caller lends an APK-sized buffer and one slot per 16 bytes plus one, which can over-reserve for large APKs. The full SDK assembly is outside this measurement. A Rust world_stem adapter seeded to return a zero span is required to fail the native comparison.

The delivery cases use the original signed-root test fixture with a current and an expired root, along with absent and malformed files and both products. The portable cases compare terminal stages. Ring supplies the reference signatures. The production bootstrap validation and reserialization and all wall clock reads still run in Rust. The ledger cases include all 21 individual alignment and 21 overspend errors. In one development run a concurrent Cargo build changed exact_svg_parse during the overlay doctest (E0460). Run reference and overlay sequentially in the normal driver.

## Mutation and replay evidence

The game archive, app selection, build and SDK expansion replayed 457 private cases, 73 world cases and 14 private invariant or boundary checks. The optimized, forced-check sanitizer, Pilot and freestanding wasm32 runs all passed. All 31 deliberately seeded K faults failed. This includes a corrected edit of the logical operator after the signature-block range comparison. An earlier retry script had matched the letters inside directory. The final seed targets the full condition.

The separate kmutate sampling used ./check.sh mutant against committed vectors. The [world sample](oracle/world.tsv) and [per-file samples](oracle/mutations/) are historical, collected as files landed. The first samples of world names, game framing, hybrid parsing and ZIP checks have 40 changes each. Other implementations and the expanded world file have three each. Earlier survivors were retried with more vectors. Blank seconds mark individual retries. These are 211 probe attempts with 205 refusals and six [equivalent conditions](mutation-survivors.tsv). Two boundaries in manifest scanning led to a bounded line-start traversal and cases for an empty element, a terminal CR and multiple signature lines. No exhaustive operator coverage is implied. Deliberate seeds rerun on every full check, but the separate sampling is not part of that count.

A late sample on the added SDK version reader found that a valid version followed by an invalid UTF-8 byte was untested. The private byte-boundary case now exercises that guard. The typed Rust release reader requires valid UTF-8 before version selection.

## Ledger TOML boundary

The joined reader and position code are base snapshot 007, byte for byte. Its event stride is 16 words (006 used 13; words 8 and 9 still hold an integer's low and high halves). The second audit found the vendored reader still at 006 after 007 was published, which stopped `check.sh` at the integration revision (G1). It was re-vendored and `ledger.lsrk` now requires 52 × 16 = 832 event words. A closed ledger in the supported table representation contains 52 nodes, including the root. K requires the count, looks up all named children, admits nonnegative integer nodes, then checks the 21 ceiling steps and measured values. Rust constructs typed rows from the output and renders errors. For syntax and type refusals it still consults the original deserializer to obtain the source excerpt. A schema accepted by Rust outside the supported table representation would be a mismatch. No claim is made for arbitrary TOML documents. During development an invalid-field vector exposed a missing deny_unknown_fields attribute in the isolated oracle copy of Sizes. The harness now keeps that restriction. The original crate was unchanged.

The signed APK, delivery, ledger and SDK expansion uses the following supporting files. Of 469 vendored K files, nine come from base and 460 are unchanged dependency inputs. No local replacement for a shared schema, plan decoder, bootstrap validator or Ibex verifier was used. Helpers specific to this crate include at_trim, at_eq, at_prefix, at_end, at_decimal, the DEX index, the vector index and the ZIP cursor. A complete port would still need the remaining shared entry points and host policies listed in the README. No ABI that could replace all those callers was exercised.

The named benchmark includes both Rust allocation and Rust diagnostic formatting in the K arm. Median elapsed time across six paired samples of 330,000 calls was 18.66 ms for Rust and 29.88 ms for K. Maximum observed process RSS was 2,211,840 bytes for Rust and 2,228,224 bytes for K on this Mac. The machine was shared during the run.

The two opt-in native resource checks exercise the Android SDK's manifest packaging and conflicting-resource refusal and relinking. They run separately from the default Cargo counts. Gradle, full release builds and an independent dependent are outside this evidence.

## Original reader run before update 4

The final reader expansion passed 469 private and 73 public vectors plus 14 private tests across the three K arms and wasm32. Lean approved 1,753 of 2,905 sites on each target. The 1,152 residual sites retain runtime checking where required. All 32 deliberate faults were refused, as was a zero-span bypass of world_stem. The [second sampling](oracle/mutations/expanded/) adds 18 refusals over six changed files. It initially exposed missing cases for JDK input validity, short game output buffers, corrupt argv metadata and a wraparound hash collision. After extending the private boundary checks, the sampled faults were refused. The three-arm and wasm32 suites were rerun with the strengthened tests and RUST_TREE unset. Sample counts across checkpoints include repeated sites.

Cargo recorded 94 passes, one failure and ten ignored tests in each tree. Both failed the same assertion at tests/fixtures/probe_schedule.rs line 215 with `expected the Android hybrid test with RUSTFLAGS`. The native command in the pinned loop adds a features argument where the fixture requires the package to end the line. The reference and overlay results remain red. The [additional SDK run](oracle/sdk.json) passed both selected tests on each binary. These results are separate from Cargo's default counts. No real dependent was available in cargo metadata. The current mixed adapter and these checks cannot establish rung 3.

## Update 4 audit

After merging the local integration branch the nine base sources still match snapshot 006. Refreshed 18 plan and core-plan files, including eight additions. The initial joined implementation has 346 declarations, no duplicates, no f32 types, no signed i64 slice, and at most 3,040 bytes of local numeric arrays per function. The compiler checks undeclared calls at this pin. No Android tool lines appeared in the silent-findings or stale-base lists. The nine dynamic eq_at sites all have extent guards. A new test distinguishes equal, different, offset and short dynamic needles. Existing release hashing exercises a local arena borrowed as a byte slice.

## Gradle resolver

The scratch adapter replaces the whole module. K matches Unix path components, chooses the next source, advances the copy cursor, checks lock and build files, supplies the export script and process arguments, requires graph publication and selects the error. The host joins the selected paths, performs the I/O and process operations and displays their results. The script is a constant emitted by K. The Rust oracle reads the original constant from the pin. A seeded million paths compare the suffix to Path::strip_prefix, with dots, repeated separators, parent components and non-UTF-8 names. The optional Gradle end-to-end build still needs the external resolver.

The focused mutation command is `python3 -B oracle/sample.py gradle` from the copy. It joins the implementation, its direct helpers, private state checks and committed vectors on Lean-checked Wasm. Forty default mutations failed. Two altered loops stopped advancing and exceeded the three-second execution limit inside the command. Those are nontermination detections. The trace includes failed creation, copy, execution, script generation and missing output. These effects do not imply a rollback of earlier successful file writes.

## Activity compilation

The scratch adapter replaces activity.rs. The module schema supplies the manifest. The K driver constructs Java, class and resource names and XML, and requests the SDK commands in order. Host-side PathBuf handles, command execution, I/O and presentation of operating system errors remain Rust. One million generated names compare the Java file test and the class name bytes to the pinned Rust logic. Replay includes the SDK request trace, failures and short buffers. The same mutation method as Gradle with the activity argument rejected 40 of 40 mutations. Cargo passed 94, ignored ten and failed the same probe schedule case seen at the pin.

## Regenerating the oracle and testing bypasses

The full check reads iteration counts from stderr after each successful comparison loop. The generated ZIP, DEX and ELF streams mutate framed fixtures, the text streams combine grammar elements and the TOML stream includes incomplete and complete tables. Ledger, exports and WGSL generated checks compare acceptance. Public error formatting is separately tested where implemented. These counts measure comparisons, not unique inputs or public Rust tests.

The second native driver uses exactly the same generated bindings with a selectable early return before the native call. It first has to emit the unchanged committed vectors. Each switch must then be reached and fail an assertion. Only that second driver shortens generation. Normal native and Wasm checks and Cargo continue to use the original bindings. A separate control still removes the call from the actual world wrapper. This checks the ABI edges exercised by the oracle. It does not attribute an unexercised Cargo path to K.

## APK verifier

The verifier now orders read, measure, ceiling check, inspection, product badge and native extraction in K. The inspector requests zipalign, apksigner, signature screening, aapt2 badging and xmltree. The host retains a pending FnOnce callback, process handles, Path and the original Rust error presentation. The overlay removes the ZIP integer helpers it no longer uses. The exported halfword reader also covers the two other modules that use it. Export checks now produce both ordered lists in K on failure, including repeated entries. The host formats the returned spans with Rust Debug. Scratch size grows with input on the error path.

The verification corpus includes an archive whose structural entries overlap. The pin allows exactly zero overhead, but rejects a payload sum one byte larger. A separate empty entry ends at the payload limit. The three focused mutation commands use verify, symbols and manifest. Each joins the three files, shared functions and the applicable committed Rust cases. The first run exposed missing boundaries in the ELF header table, ZIP lengths, badge quoting, manifest scope, driver names and markers at offset zero. The added cases are in oracle/verify.lsrk and the regenerated private corpus.

## Sizes and preflight

All 128 combinations of ledger overages compare the complete message, including u64::MAX, to the pinned Sizes::check. K now supplies part names and preflight requests. The original Sizes serde implementation remains reachable from the ledger parse-error path. Accordingly tool.rs stays partial. The tool mutation sample rejected 40 of 40 changes after adding the stale completion test.

## Test-only signing and JSON

The module uses six further vendored files, unchanged from data/crypto, trust and modules/subtle-crypto. The digest snapshot already supplies crypto_compress and crypto_sha512. oracle/signing.py joins the complementary segmented SHA-512 declarations and the three supporting functions from the KDF and error modules, leaving overlapping definitions out. The Ed25519, field and trust verification files join intact. The public test seed, role formatting, expiry arithmetic, three role records, signature and exact compact JSON bytes are K decisions. Wall time, TempDir and write are host operations. The experimental variable-time signer is used only for the public test fixture. The production delivery reader still requires authenticated bootstrap decoding and canonical JSON.

The Rust oracle derives the public key with ring and signs three payloads using the pinned fixture. They cover zero, a modern timestamp and the last timestamp with a representable 90-day expiry. The JSON oracle compares a temporary file including control bytes, quotes and non-ASCII text. Mandatory storage includes the closing JSON fields even when the quoted value fits. The focused test uses 193 and 194 bytes with an empty root.

## Compiler update 4 checks

The complete joined module has 404 declarations, nine guarded dynamic comparisons and no duplicate names, signed i64 slices or f32 declarations. The largest summed numeric fixed-array extent reported per function is 3,400 bytes. The final native driver counted 36 generated comparison streams and 36,000,008 iterations across them. Several streams use the same input and different entry points. They include 1,000,008 vector cases, a million mutated game archives and a million ledger inputs. These are deterministic comparisons and include duplicate inputs. No whole-crate parser-equivalence claim follows from them.

### Final rerun

The three-arm and Wasm runs both passed all 825 checks, including 719 private and 73 public vectors. Native and Wasm builds each recorded 2,134 Lean approvals out of 3,493 sites. All 32 deliberate faults failed, as did each of the 71 early-return controls and the separate world wrapper bypass. All seven final focused samples rejected 40 changes each. A recheck of both native oracles with ./check.sh compare corrected a literal backslash-n separating the command and product iteration counts. The collector now rejects malformed counter lines. The measured counts matched the full run after separating those two records. The K source, vectors and integration adapter did not change between the runs.

The reference and mixed Cargo runs each recorded 94 passes, ten ignored tests and the same one failure in probe_schedule. Neither the fixture nor the scheduler was patched. The SDK probe discovered and passed two aapt2 cases on each side. A build from an archive of the committed code, using an empty compiler cache without RUST_TREE, produced byte-identical joined source and static library and passed the local replay.

## Update 5 audit response

The audit (lane `AUDIT.md`) found three gaps. [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) answers each one. This section records what the work taught about K and about the check.

**Inputs of 4 GiB or more.** Rust's `verify::measure` takes any `&[u8]`, but a K slice length is a `u32`. A ZIP32 archive keeps every offset in a `u32`, so the bytes K must read fit in two loans: the payload below the central directory and the directory itself. Two entries, `at_footer` (footer with a `u64` end) and `at_measure_parts` (two loans), let the adapter measure an APK past 4 GiB without choosing any outcome in Rust. The 64-bit cases in `oracle/parts.rs` allocate sparse zeroed memory. A relocated signed APK past 4 GiB and a 3 GiB sparse signature block both agree with Rust. Text readers (`attribute`, `launchable`, `native_extraction`, `no_driver`, `exports`) still take one slice. Text of 4 GiB or more panics in the adapter where Rust answers, so `verify.rs` is partial. Splitting text at newlines would not cover a single 4 GiB line, the auditor's input. A `u64`-length slice, or a K reader over a host-owned cursor, would remove this limit. Neither is in the language at this pin.

**Proving the adapter calls K.** The early-return controls only proved that the oracle reached each binding. A harness edge list (`oracle/adapter-calls.tsv`) now ties each adapter function to its K entries. The switch fires only when the caller's line is inside the adapter (`#[track_caller]`). In the staged Rust crate, an AT_TRACE/AT_SKIP pair records which K entries the unmodified Cargo suite reaches. It requires that suite to fail when each reached entry alone is skipped. Eleven entries are not reached by any default Rust test (`oracle/rung3-unreached.tsv`). Ten need the Android SDK or an APK of 4 GiB or more, and `at_bound` needs native view staging with a byte bound.

**Mutation sweep.** Exhaustive `kmutate` on every file found a defect in the check itself, not in K. The focused driver chose tests by the names they mention, so the DEX decoder, reached only through game archives, had no tests in its sweep. Making selection transitive, and adding tables that check the numbers in Rust's DEX errors, accounts for most of the change in `dex.lsrk`. The other survivors were boundaries with no vector on one side (R5), K ABI refusals that the Rust adapter never triggers (small buffers, out-of-range requests), or equivalent programs. The equivalent programs fall into four patterns: capacities larger than any write, refusals after a guard that makes them unreachable, loop bounds whose extra pass is a no-op, and hash constants. `mutation-survivors.tsv` gives each one with a reason.

**Friction.** `BLOCKERS.md` ("Friction on update 5") records three things. A view's loan lasts to the end of its block rather than its last use, which forced a helper function per table record. A single table test exhausted the Pilot's default fuel. And `kmutate` copies a live directory.

## Update 6 rerun

The compiler at `335a4d45` changed no result here. All 1,807 K tests pass on native O3, ASan/UBSan and the Pilot, and all 1,807 pass on wasm32 under Node, with no fuel exhaustion. Lean approves 2,138 of 3,503 obligations on both targets. The update 4 run approved 2,134 of 3,493; the update says counts may rise. The 13 boundary probes in the lane's `repro/` still pass on all three arms. None of this K uses the update's new features (shared records, function parameters, borrowed arenas). Moving the partial rows' Rust storage into K is the use the update suggests, and it is not done here.

**The wiring check was wrong, not K.** The rung-3 check counted a skipped K entry only if the `skipped NAME` line appeared in cargo's output. The line is lost in two cases. A CLI child's stderr stays inside the test that spawned it (`at_preflight`). An earlier passing test can also cache the skipped value, so a later test fails without printing the line (`at_part_name`). The check now records skips in a file that children inherit. Four entries (`at_export_names`, `at_product`, `at_product_text`, `at_read_half`) let every Rust test pass when they return the type's default, because 0 can be the right answer (product 0 is Hello). They fail the suite only when they return all ones. This weakens the evidence for these four: the unmodified Rust suite tells K's answer from a wrong answer only for some wrong answers. Each still has a harness edge and direct vectors.

**Sweep.** The last sweep of each of the 20 implementation files seeded 4,966 mutants, refused 4,787 and left 179 survivors. Each survivor was then either refused by vectors added afterwards or listed with a reason in `mutation-survivors.tsv`. The added vectors are all on the boundary between Rust and K. Each pins a branch that the fixture-derived inputs never reached:
- a ZIP whose last central record is exactly 46 bytes;
- flag and version bits next to the data-descriptor bit;
- bytes between the directory and its footer;
- entry sizes that make the parts sum exactly to the file length;
- a shader key row whose word block is longer than the rest of the bundle;
- a 12-byte asset bundle;
- nested `worlds` values followed by another key;
- ledger fields read from the document root, and negative ledger values whose high word is exactly `0x80000000`;
- non-UTF-8 export and package text at the K ABI.

`ledger.lsrk` `n!=676` → `false` survives, and no input was found that tells the two programs apart. The row says that this is not a proof of equivalence.

**SDK paths.** With build-tools 37.0.0, platform 36 and JDK 17, `check.sh sdk` passes three normally ignored tests (two aapt2 library tests and the Reference APK build with module manifests) on the reference and the staged crate. These tests reach six K entries that the default suite does not, and each of the six fails them when skipped. `at_asset`, `at_footer`, `at_measure_parts`, `at_java_file` and `at_bound` are still reached by no Rust test that runs here.

## Second audit and update 7

The second audit (lane `AUDIT.md`, verdict VERIFIED WITH GAPS) found five gaps. [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) answers each one with the check that now covers it. This section records what the round taught.

**Bounded loans generalize.** `measure` already answered past 4 GiB by lending K the ZIP32 footer and two ranges, each bounded by a ZIP32 word. `signature` and `entry` fit the same pattern. The block's 24-byte footer and 8-byte head are fixed-size loans with a `u64` directory offset. An entry needs only its local header, name and extra field, plus a `u64` count of the bytes available after it. K decides in all three cases, and the adapter only slices. The pattern needs every quantity K compares to be either a loan's length or a `u64` passed beside it, and positions to be rebased by the caller. The remaining 4 GiB limit is text, where no format word bounds the loan.

**A base offset of zero hides a boundary.** The sweep found that `at_entry` survived `available: limit-pos` → `limit+pos`. Every replayed `at_entry` call measured the archive's first entry, whose local header is at offset 0, so `limit+pos` equalled `limit-pos`. One K test with the header at offset 4 refuses the mutant. The same blind spot would hide any bound computed relative to a position that the fixtures always set to zero.

**Equivalent guards cluster at exported entries.** Most new survivors repeat a check that the next callee also makes: `at_signature` checks `directory<32` before `at_signature_footer` does, and `at_entry` checks `row.len<6` before `at_entry_local`. Each export guards its own ABI, so callers inside K make the check twice. These guards are listed as equivalent, and K tests call each new export directly at its own boundary (`test_signature_bounds`, `test_entry_limit`). Without those tests, a guard in an export that only K callers reach would look unguarded.

**The reader's layout decides which mutants are observable.** Under base 006 the ledger reader linked siblings only at the end, so a document that overflowed the 52-node buffer left no usable index. Removing the `n!=676` check therefore changed no answer, and the mutant survived unproven. Base 007 inserts each node into its table's AVL index as it reads. A complete ledger followed by one more key now fills the buffer with every lookup target already indexed, and only the event count refuses it. The `n!=832` mutant is refused, and the new vector pins that case directly.

**Controls per adapter entry.** For each adapted function with a callable Rust original (25 of 30), a generated build calls K and then returns the Rust answer. Answers cannot detect this, because Rust's answer is right. The per-edge skip can: once the adapter ignores K, skipping K's call changes nothing, and the control is refused because some edge goes undetected. The other five functions are fragments inlined into larger Rust bodies and have no callable original.

**Overflow settings.** Release Rust wraps on overflow and the test profile panics. The oracle now runs both ways and gives the same 1,677 answers and 35 family counts. The only overflow found was in the harness (`n + 8` at `u64::MAX`). K traps on overflow, so a Rust body that wrapped on a compared input would have shown up as a difference.

**Update 7.** K needed no change. All 1,812 K tests pass on native O3, ASan/UBSan and the Pilot, and on wasm32 under Node. Lean approves 2,258 of 3,697 obligations (update 6: 2,138 of 3,503, before this round's new entries). The check reads `laser test` report v2, requires one `complete` entry and allows a one-hour native timeout. BLOCKERS.md ("Friction on update 7") records the timeout and three harness defects found this round.

**Sweep.** On `3214567e`, the 20 implementation files seeded 5,032 mutants: 4,852 were refused, none timed out and 180 survived. Every survivor has a row saying why the changed program is the same program, and no row is unproven. The previous sweep (`335a4d45`) is no longer counted. The 007 reader, the new K tests and the new `verify.lsrk` entries changed its inputs, and a cached count is evidence only for the inputs it names (`oracle/mutations/sweep/MANIFEST.tsv`).
