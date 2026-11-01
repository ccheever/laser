# Audit the proved lexer images

<!-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — publish the exact artifact boundary. -->

[observed] From the repository root, run:

```sh
cargo run -q -p laser-cli -- audit layout --human
```

<!-- @ref LLP 0002.003.001#718-the-laid-out-dscan-image-proved — the proved measured v2 layout supersedes the unproved handoff. -->

[observed] **The laid-out dscan image (`layout`) is the fastest proved image:**
**0.809–0.835× arm (c)** in the
[recorded Studio A v2 sessions](bench/recorded/2026-11-01-studio-a-layout3.md#v2-the-checker-compatible-re-plan).
`Layout.Dscan.lexer_layout_dscan_refines`,
`Layout.Dscan.layoutImage_words_literal` and `S6Final.layout_source_refines`
bind the closed source-to-image route. The universal `Layout.Dscan.headline`
is pinned and audited too. All 5,948 exported words equal the measured
`dscan-layout2` symbol extent (executable SHA-256 `6ec55c74…c62bf8`);
the [SHA-256 chain and commands](../../validator-layout/Layout/Dscan/Integration/NOTES.md)
are recorded separately. These are the existing measurements; no re-measurement
is included. The old `image/dscan-layout-unproved/` handoff remains as history.

[observed] Select `s3`, `s4homes`, `s4recipe`, `s4lite`, `s4v2`, `inline`,
`promote`, `clean`, `tune`, `shape`, `dscan` or `layout`. The default
requires Python 3 and the source checkout, and does not run Lean. `[now]` means
recomputed from current bytes; `[receipt]` means a recorded Lean result, and
`[recorded]` marks a contract summary or deployment result. The contract's
numeric bounds and layouts are printed summaries, not recomputed deductions. The
existing independent `arm-d/check_literal.py` checks the literal, metadata,
manifest and every receipt source hash, including added/deleted Lean files.
The command also checks the ISA source bytes against the recorded revision's
SHA-256 pins in `validator/conformance/RECORD.md`. Those pins were captured
from local Git objects and compared byte-for-byte with the current files;
running the command requires no Git history or network access. The S6 and
route-(b) inventories use the local Git index plus unignored new files; ignored
`raw/` drivers and build caches are excluded. Imported local Lean modules
must resolve to sources in that audited set; ignored modules cannot supply
proof declarations.
The small `image/**/audit-receipt.json` files bind theorem statements, axiom
reports and admission counts to those literal receipts and the cited evidence.
The shared `image/s6/audit-receipt.json` binds `S6.source_refines` and all twelve
`S6Final` image instantiations, their axiom/admission reports,
and the independent source checker's self-test. It checks the complete local
Lean, build-configuration and `.lsr` inventories against current bytes,
including additions/deletions, `SourceValues.lean` and `check_source.py`.
Receipts are checked-in evidence, not an independent proof checker.
Every object in the audit receipt, literal receipt and image manifest rejects
duplicate JSON keys before any fields are consumed, including nested objects
and objects in arrays. Item 1 identifies and hashes the selected image's package
`lean-toolchain`; every toolchain in its literal receipt source set must be
byte-identical to it. Fresh checks enforce this before starting Lean as well.

[observed] [Directory hashes](../../crates/laser-cli/src/audit.rs) sort relative
UTF-8 paths and hash each entry as an
8-byte unsigned big-endian path byte length, the path bytes, an 8-byte unsigned
big-endian content byte length, and the exact file bytes. Traversal is recursive
and excludes dot paths, `target/` and `raw/`. Encountered symlinks (including the
walk root and otherwise excluded entries) fail, and non-UTF-8 paths fail rather
than being converted lossily. Excluded directories are not traversed. This
encoding replaces the ambiguous `filename:size\n` encoding; the manifest's
separate `frozenProgramHash` retains the existing Lean export format.

[observed] `laser audit s4v2 --check --human` builds the package's `Axioms`
target, runs its admission audit, invokes its receipt executable and bounded
serial kernel replay, and captures Lean's `#check` and `#print axioms` output.
It compares those results with the audit receipt. `--refresh` performs the same
checks and writes the audit receipt; the package executable may also refresh
its literal receipt. Both modes also build `validator-s6final`'s
`S6Final.Axioms`, capture all thirteen exact statements and axiom reports, and
run `python3 validator-s6/check_source.py --self-test`, serially. The source
test checks 23 round trips and 104 mutation/normalization regressions. S6
results are compared with, or refreshed into, the shared S6 receipt. Its
evidence is elaboration and an admission audit; full-closure S6 kernel replay
is not claimed. Before each image receipt executable, the command deletes
that package's `SourceAudit.trace` (the shared route-(b) `Context.trace` for
those seven images) and rebuilds, because copied caches can
retain a different worktree's absolute repository path.
Logs go under ignored `arm-d/raw/s5audit/`. Fresh checks
currently require macOS because the existing replay guards use libproc; the
default receipt audit is portable. Fresh commands have a 38-GB process
guard. Lean report and replay commands have a 900-second limit; prerequisite
builds and the source self-test allow 3,600 seconds because cold proof caches
take longer. Imported objects remain trusted by bounded replay;
full-closure replay remains the integration check.

[observed] `laser audit s6 [--check|--refresh]` exposes the shared S6 gate
without replaying an image. It prints the generic theorem and all twelve image
instantiations. The route-(b) packages add `Integration.Axioms`, complete
word/metadata literal theorems and one receipt executable each; their existing
proofs and image constants are unchanged. Dscan's `ImageCheck` and
`DecodeCheck` read the tracked export; their kernel statements are unchanged.
Bounded replay covers the selected existing headline module and new literal, statement-pin
and integration-audit modules. Their imported proof objects retain the same
bounded-replay trust limitation. The captured V2 output below is historical;
use the command above for current source counts and hashes.

[observed] The seven trust categories follow LLP 0002.003 §3.1 after S6's
exit criterion in §4. Item 6 replaces front-end trust with the explicit
surface meaning, source binding and source entry/observation boundary;
`Simple.tokenBuffer` and `savedBase` are named entry inputs. The front-end
files remain listed with current hashes under a not-trusted heading. The
frozen IR is the proved intermediate program on this route. Lean's kernel
and the platform loaders are external components: repository hashes identify
the toolchain pin and deployment boundary, not vendored kernel/loader sources.
File and loaded-memory equality are recorded deployment evidence. This command
does not rerun a deployed executable or prove the OS, harness or benchmark.
The frozen IR and existing theorem statements are unchanged.

[inferred] (orchestrator) macOS deployment trusts dyld to map the Mach-O image. Linux
deployment trusts the Linux kernel's ELF loader and static musl startup
(`rcrt1` / `__dls2`) to map the ELF image, following the
[arm-d Linux deployment boundary](arm-d/README.md#linux-arm64). Each is trusted
only for its deployment. Both the [Mach-O extractor](arm-d/src/extractor.rs)
and [ELF extractor](arm-d/src/elf_extractor.rs) are listed as deployment evidence.
Linux hardware conformance of the ISA semantics is not recorded.

[observed] The Linux VM record reports a run on Studio A:
all five images passed ELF file/loaded equality, 32 goldens and span equality on
310 dev plus 310 held-out inputs
([`2026-10-26-studio-a-linux-vm-s5.md`](bench/recorded/2026-10-26-studio-a-linux-vm-s5.md)).
That record is present in this checkout, and the audit hashes it. This is deployment testing,
separate from hardware conformance of the ISA semantics.

[inferred] A separate CLI feature module fits the existing argument/output
structure and reuses the repository's JSON/SHA-256 code and literal checker,
without an external crate or a new CI check.

[observed] Full current `s4v2` output, captured at 2026-10-28T09:07:07Z by running
`./target/debug/laser audit s4v2 --human`:

```text
Laser proved lexer audit: s4v2
[now] literal check passed: 8324 words, 33296 bytes; image SHA-256 f2821ad4d1a0ba8bc2c304db3b90a34c610c00fdf5e5c9f6ee9ae92b56d7c7cf
[now] All 3876 receipt file hashes and the exact Lean source set match current bytes.
[receipt] Lean results captured 2026-10-28T08:59:48Z; Lean not rerun; use --check.
  showcase/lexer/arm-d/image/s4v2/literal-receipt.json sha256=a17f6154e1434777e6f7593dd870b3af0f46d786a836f7e349381fb19b94114b
  showcase/lexer/arm-d/image/s4v2/audit-receipt.json sha256=e7f3f2ef61f1be1bdc9e8e934c010e25d5660bcb2c8ec56173262625ce5c5502
[now] Audit provenance (reporting evidence):
  validator-s4v2r/S4V2R/StatementPins.lean sha256=555708751d7b3ce23d4b5888541379c3d0166f98e2c5d7ce8436647ee1a4eb6f
  validator-s4v2r/S4V2R/Axioms.lean sha256=92865a340fc954cb661f414e47a216d309f67d71b832a339b8340756fce76ab8
  validator-s4v2r/S4V2R/KernelReplay.lean sha256=cbcd0d0a358819ca95fba5eb69c1b5d37d9b1d3b4dac8317318cabafadb66d66
[receipt] Headline statement (Lean #check, full names):
S4V2R.V2.lexer_shape_recipe_refines : Validator.Showcase.FragmentV1.Refines Validator.Showcase.FragmentV1.lexerS3
  S4V2R.V2.shapeRecipeImage.toArtifact
[receipt] #print axioms S4V2R.V2.lexer_shape_recipe_refines
  [propext, Classical.choice, Quot.sound]
[receipt] #print axioms S4V2R.V2.shapeRecipeImage_words_literal
  [propext, Classical.choice, Quot.sound]
[receipt] #print axioms Validator.Showcase.FragmentV1.FragmentV1Machine.run_projection
  [propext, Quot.sound]
[receipt] #print axioms Validator.Showcase.FragmentV1.FragmentV1Machine.universal_coverage
  [propext, Classical.choice, Quot.sound]
[receipt] #print axioms Validator.Lower.FragmentV1.refinesAt_of_raw_completion
  [propext, Quot.sound]
[receipt] #print axioms Validator.Lower.FragmentV1.raw_run_of_completion
  [propext, Quot.sound]
[receipt] #print axioms Validator.Lower.FragmentV1.completed_run_abi
  [propext, Quot.sound]
[receipt] S4V2R.Axioms: zero admissions; 43544 reachable declarations; 101 owned declarations; 3863 Lean sources.
[receipt] Bounded kernel replay: passed (bounded; imported objects trusted). Full closure is a separate integration check.
[now] Trusted base (LLP 0002.003 §3.1 after S6; hashes identify current repository bytes):
1. Lean kernel: leanprover/lean4:v4.34.1 (external toolchain; kernel source is not vendored).
  validator-s4v2r/lean-toolchain sha256=d5edba4e4b8faad9c1baeadb265716d20d03be4d1a2647dc5e35b0c0325bea7b
  [now] Every lean-toolchain in the receipt source set is byte-identical to validator-s4v2r/lean-toolchain.
2. Arm64 instruction semantics: current content revision is pinned by these file hashes; the conformance record is finite hardware evidence.
  [now] ISA source bytes match recorded revision 29d316ed4b1b7a83fa24a5e411fd8b1b4b5f20d0 (conformance record SHA-256 pins).
  validator/Validator/Core.lean sha256=a26e3d31d5f4b98d7b26690bfe0c9104d928f25adb42d7d8e23143d62fa4f7af
  validator/Validator/Arm64.lean sha256=73a435dd9767c959a2584398007bd6ece063c814f6ae607df74e0e4897fb896f
  validator/Validator/Arm64/Types.lean sha256=45f074ebc773084d4ab3cebd81aa3d4814355fe5e827fff0074c3bac68485d7d
  validator/Validator/Arm64/Decode.lean sha256=89fcdd8902d5dafa50ec3b0103ec600ed233771b62fb57e640661f28b1c76ca5
  validator/Validator/Arm64/ALU.lean sha256=723ce0c180c5e39aad164880e9f7633d02235bd06e285a7ae70419391becb960
  validator/Validator/Arm64/Memory.lean sha256=907417cc5846eeb70419af3ea38d08ee477edbeaed5de9e9d0ae7f89cd61e717
  validator/Validator/Arm64/Neon.lean sha256=6b9eef42846b829f829442ae8aa1d3d9474f413d2544af542a8fddea4daae0bd
  validator/Validator/Arm64/Exec.lean sha256=03d8a4d533df1115aa6e73ea49b24154956c0f5266ca280c617bc66f4727e7a4
  validator/conformance/RECORD.md sha256=85f5c5568e4027df0415f4b77965b9834de32dc9b88327443697324831921095
  validator/Validator/Arm64/README.md sha256=a5e2fb36cf30c3a3a2499a066decfa98ae3a00a1550c01967df0d95213677386
  Recorded machine: Apple M5 Ultra (Studio A), macOS 27.0.1
  Recorded result: **192 of 192 forms covered; 49,152 cases; 49,152 pass; 0 fail; 0 coverage failures**
  Recorded harness/form revision: 29d316ed4b1b7a83fa24a5e411fd8b1b4b5f20d0. Unaligned Normal memory at EL0 is assumed; Linux hardware conformance is not recorded.
3. Fragment semantics, concrete machine/ghost/safety relation, and theorem statement:
  validator/Validator/Showcase/Fragment.lean sha256=569a61b5936d9a169d31eb64245efad113ba4ab272afe46e2c368bb1a718fcfb
  validator/Validator/Showcase/FragmentV1.lean sha256=4353ac7a55d42ab07ed6d6efe8d9186786faee1c0d4a4facebb4a414a3175b23
  validator/Validator/Showcase/FragmentV1Eval.lean sha256=3c1bee7be062904d3bdedd1c2c3f5d3dcf2cd236a1b2c42c4dacd5b85bc025cf
  validator/Validator/Showcase/FragmentV1Exec.lean sha256=8b3efff1dc356a9f069c845472bdfd795fe050ef46e3e0e62a4f81eddd78aaad
  validator/Validator/Showcase/FragmentV1Check.lean sha256=9fe96c874b255fc48fde15008628d2ec706e85b5f71c396c07b79b44a302127a
  validator/Validator/Showcase/FragmentV1Relation.lean sha256=2d75df573fcb1ecf732d0c31b44c0f22465aa678aeca2e92ab81f856d53aba28
  validator/Validator/Showcase/FragmentV1Machine.lean sha256=baff26a65c97261c3c06eaad00a3107bf0822e910f08ea3a864db8bfff4c36d8
  validator-s4v2r/S4V2R/V2/Headline.lean sha256=1ec73029fee7031e26ca0dd5ec92fd9bc75f836248d5f1ce263299f4ab1912b0
  validator/Validator/Lower/AccessTrace.lean sha256=db17c6977dd2754478a16754e2409be22c96c691fee83c56191560914ef76365
4. Frozen fragment IR is the proved intermediate program on the S6 source-to-image route; goldens remain evidence:
  showcase/lexer/fragment/ir/ (*.lean, 22 files) root-sha256=4c91e8822470e6683b0d889ea5155656c70db1d5b69c3466a965a40b25164468
  validator/Validator/Showcase/LexerS3.lean sha256=e25562945d684548d3d5340bdeec128dc890efe42547466e09872905629bcdf7
  Frozen IR plus LexerS3 frame adaptation: frozenProgramHash=e571fb60f5c09c7fc292ba03197a2075456b7008b04d5a7cffbc46c0c0dbf824
  showcase/lexer/fragment/ (*.lsr, 7 files) root-sha256=7f12a015093d777a979be953bb29138799bfa3e6ae77a7d787c40e26d4bb63d1
  ladder/02-lexer/fixtures/ (*.jsonl, 32 files) root-sha256=76c58250bcccb0ae3e2fd4eaeab644669015bd5ee6dc8e29e01e1ad9cdbbcf7a
  ladder/02-lexer/fixtures/ (*.exact, 32 files) root-sha256=6522abccc5ddcd30cf610077adc3e66cffb1b77b7d51e5630b4897170169c09f
5. Entry contract: InputContract, MachineEntry and ArtifactEntryFor in the relation/machine files above; layouts and padding:
  showcase/lexer/CONTRACT.md sha256=036c5bd590f0154ebe3c272239c02061a8357ba4cb1d2f90a31a605b96ee2c21
  x0=src x1=n x2=tokens x3=tokenCapacity x4=refusals x5=scratch x6=frames -> x0=ntok x1=nref x2=consumed
  [recorded] Entry-contract summary: valid UTF-8; n <= 16777214; 64 LF padding bytes; tokenCapacity >= 2*n+1 and < 2^53; contractual alignment/disjointness/no-wrap; private frame 25904 bytes, alignment 16.
  [recorded] Layout summary: Token 16 bytes/alignment 4 (start@0, end@4, line@8, col_kind@12: u32); 20 Refusals, each 12 bytes/alignment 4 (id@0, line@4, col@8: u32); two 5793-element Level arrays, stride 16/alignment 8 (indent@0: u64, attributes@8: bool).
6. Laser source binding and fragment surface meaning: the front end is no longer trusted for this bound fragment.
  Source completion from a faithful initial state and the image's same observation follow from S6.source_refines; no front-end or source-completion premise remains.
  [receipt] S6.source_refines : ∀ (image : Validator.Showcase.FragmentV1.FragmentV1Machine.Artifact),
  Validator.Showcase.FragmentV1.Refines Validator.Showcase.FragmentV1.lexerS3 image → S6.Root.SourceRefines image
  [receipt] #print axioms S6.source_refines
    [propext, Classical.choice, Quot.sound]
  [receipt] S6Final.s4v2_source_refines : S6.Root.SourceRefines S4V2R.V2.shapeRecipeImage.toArtifact
  [receipt] #print axioms S6Final.s4v2_source_refines
    [propext, Classical.choice, Quot.sound]
  [receipt] S6Final.Axioms: zero admissions; 57440 reachable declarations; 11165 owned declarations; 4895 Lean sources.
  [receipt] Source binding --self-test: 23/23 source round trips passed; 104/104 normalization and mutation regressions passed.
  [receipt] S6 captured 2026-10-28T09:02:03Z; Lean and source self-test not rerun; use --check. This is elaboration/admission evidence; S6 full-closure kernel replay is not claimed.
  [now] S6 receipt and complete Lean/configuration/source-package inventory hashes match current bytes:
  showcase/lexer/arm-d/image/s6/audit-receipt.json sha256=ec5b0cb8d222b214e834f3495c1eb1eeac880e54f19c9d11672386e080b659eb
  validator-s6/S6/Final.lean sha256=5b0d725a6983a6a5b1a727b58d51c97906436ff8ca781c7b996fdcb25f269046
  validator-s6final/S6Final/Headlines.lean sha256=338006ccea723e320e514ea9bb44aa1faada81e84ae733e588797409f4f2927c
  validator-s6final/S6Final/StatementPins.lean sha256=7a3a55e1f7f9fe1d52fbd0504e6e7ab77179b25dd8444ee11637e733a9686ddb
  validator-s6final/S6Final/Axioms.lean sha256=617847f9023909831a14e8855a27f28e7e3eead7a39d8031631e3c5255d675f8
  [now] Trusted source meaning, joint boundary, root entry and observation definitions:
  validator-s6/S6/SurfaceSyntax.lean sha256=7a30c4fbd4a5452af6485b507b6ecdbdfb7ed6342fd16b8ec257e8287686d55b
  validator-s6/S6/SurfaceRuntime.lean sha256=46bbf8ea6e067dbfd6fc4fa2900853a71835de5facefe19a235769d8b4fcb293
  validator-s6/S6/SurfaceMachine.lean sha256=47bf7b2c3ceebb3fc09807145563b52423c133df9c11e839e4a2a1fb46d99407
  validator-s6/S6/SurfaceExact.lean sha256=324f60653d1bd439d0c50ed0ba8f1828a2e8eb4d9342bf4ea5a3b265ed332eb0
  validator-s6/S6/SurfacePaths.lean sha256=4c40079e72a6d4a5e8bf25fc4636269df3e3e6710c153a3a02abbdbb588956ad
  validator-s6/S6/SurfaceObservation.lean sha256=4a6f601a7d2663672586f57d02dd9add37e0349d9faa4924d35a312f8f4d6e97
  validator-s6/S6/SurfaceCallPaths.lean sha256=ea73ae39a4bb8ee49a867d30aea5a7e94105197b3bab7107a5bc97b791989595
  validator-s6/S6/SurfaceIdent.lean sha256=9132ecfc406e4f3fb188679195bc2e5c87cd74f8ef6d8a9178b83c9d8f0d2485
  validator-s6/S6/SurfaceProgram.lean sha256=9104427408ba1225db964f126059e1f1cdd45643aa8a57f802574ef4ecc6e4e5
  validator-s6/S6/SurfaceTerms.lean sha256=d21587d6b23336a698183339036e5e8a75ccd76a1038f1c39df6189aa4b6983e
  validator-s6/S6/SurfaceTermsScan.lean sha256=d00c0ea33dcef7e91c338caa04605d7c4976e438b75742122e621e383a66b200
  validator-s6/S6/SurfaceTermsNumber.lean sha256=ad08f13b7a417a15dbba1696217309bce68ab9db576c5d21d6b23f25be4bb6bf
  validator-s6/S6/SurfaceTermsLexer.lean sha256=21f55b3a7a477ef1d6b60eccc8e8de30341ad00d3ceb88b8940c3a26d4f637e8
  validator-s6/S6/SurfaceTyping.lean sha256=23edd4749cf4573641dc30113b1f989862b15a745a09fd3d1e3f6ff42b696c73
  validator-s6/S6/Joint.lean sha256=10400e8a04718b50a24cf1c8372d0af0f2e43f77edb62224d23cfbd25d2edc93
  validator-s6/S6/LexSpans/Entry.lean sha256=9d3a7611f6f50e0099befb2b3ea8ae3688855b8fee51c5c5c79ba1c85bfe1c7d
  validator-s6/S6/Root/Entry.lean sha256=0c618a993c8b0931e75fec3eaea8a10f9c1cd69247f037484b409f0657d72bee
  validator-s6/S6/Root/Source.lean sha256=29ee7dd89a26d8a2d52e9b89e2d7212655f8f489e84b920dbe87c2a46c5546ce
  validator-s6/S6/Root/IR.lean sha256=dbb2ea7b23d148803d1ea2da124e1b755a3b4c416c197b7f0efdb35f39f7d9e9
  validator-s6/S6/Root/Refinement.lean sha256=42a2c1d6b2539b972d4e6804714979aceb45d6ab4b22ee5c650210b379c2dc26
  validator/Validator/Showcase/LexerLeaf/Simple/TokenStores.lean sha256=06f3b1cbcf60db2dddca79ecd7de107c0ea61257eb45d7c7c04287ca4b5fc679
  validator/Validator/Showcase/LexerCore/Contracts.lean sha256=0df830eeef98c11e53cbae06d7c40a47bca0448cb7a235350246ca60793d72c1
  validator/Validator/Showcase/LexerLeaf/Contracts.lean sha256=09f23eb929f12bf8d01046c405345cb3f34aeff1a44577a0c68da3d2223ead3a
  validator/Validator/Showcase/FragmentV1Rules/Paths.lean sha256=87e3b3b9add127c55896f3434d0378499ccda519765058b27cb791c0e74376d2
  validator/Validator/Showcase/FragmentV1Hoare.lean sha256=e6bfe9662e15fd4e9aaeef242a68da19929edb665140c64a8aed5bcde1246025
  validator/Validator/Showcase/FragmentV1Lemmas.lean sha256=17250a47df57f9eeb769a99ca0a3d65c313d12957579a9fdb523251dcd76b36c
  [now] Trusted entry inputs include Simple.tokenBuffer (TokenStores.lean) and savedBase (Contracts.lean).
  [now] Trusted joint predicates include Inputs and FrameReady (LexerLeaf/Contracts.lean), Checked (FragmentV1Rules/Paths.lean), Segment (FragmentV1Hoare.lean) and Steps (FragmentV1Lemmas.lean).
  [now] Trusted source binding/export and build inputs:
  validator-s6/SourceValues.lean sha256=0b75d23bd62986cd178e49e40c25634a85dafd08910e4b7d46948c2a2a9d1df4
  validator-s6/check_source.py sha256=4716140224a83a8cc61497830f6183f5d9776cecfc70a6673f2b2ea2021317d6
  validator-s6/lean-toolchain sha256=d5edba4e4b8faad9c1baeadb265716d20d03be4d1a2647dc5e35b0c0325bea7b
  validator-s6/lakefile.toml sha256=d20a28b13a7cfeb4e03b41d652ee11c184a149d65643348d63e0e32c28da7170
  validator-s6/lake-manifest.json sha256=b76466a3180133529e329ef83b25111ad3f50c4df4876f0c0388f729450234b7
  validator-s6final/lean-toolchain sha256=d5edba4e4b8faad9c1baeadb265716d20d03be4d1a2647dc5e35b0c0325bea7b
  validator-s6final/lakefile.toml sha256=799eb3c3039398a10d7d47925b764addc6b6b44a610ef69489dcf941dd9c769d
  validator-s6final/lake-manifest.json sha256=4f642d87034070d87ff3e03075e5db0fe323f6cd9659631dccf492541884ae55
  [now] Complete .lsr package inventory (including auxiliary declarations/import checks):
  showcase/lexer/fragment/directed.lsr sha256=3e1278acde240a907991204c818e4c58750a633901422ffb843476ab76c643b6
  showcase/lexer/fragment/goldens.lsr sha256=ccad7029bd5a10a0dca4ad9820d4b40b8aed1d89d6e6b2d9e68bd87bbea46ee5
  showcase/lexer/fragment/lexer.lsr sha256=8ddb6d84400de83ddd7b38fffa14108927f65d654f64d66b1b8004776a157178
  showcase/lexer/fragment/main.lsr sha256=bc011ba04b6f4848d8e52607d523cf611b9000e03e3c4dcb7214a3f3d9f94dde
  showcase/lexer/fragment/number.lsr sha256=736a87c87caaadc1bbbbb63f8758348441d524073e1b68af8042e35330f67a81
  showcase/lexer/fragment/scan.lsr sha256=5d04197a682364f0ba92b02ef5d036b5d973e3d3f5947977f369de1d19400abb
  showcase/lexer/fragment/tests.lsr sha256=95627643580d438c6a8c3c92fcca4f1eac0a37dcbe1f1c4e604e7a64844ff50f
  The surface syntax, arithmetic, permissions, control flow, declarations, literal-kind reconstruction and entry/observation definitions are trusted to express intended Laser meaning. Lean checks the proofs. The independent checker binds the exported terms to source bytes under its lexical normalization. Its filesystem I/O, Python 3 runtime/standard library and Lean export execution remain outside the kernel theorem. This covers the bound closed lexer fragment; arbitrary Laser programs and the Rust producer are not verified.
  [now] Front-end files — not trusted for this bound fragment. They produce the frozen IR; no theorem depends on how they do it:
  crates/laser-core/src/ (*.rs, 7 files) root-sha256=ad5761ffd6390a22dc2a22a8bb27afc98aa2a4c87cdb44e125934bf8df8900b4
  crates/laser-syntax/src/ (*.rs, 24 files) root-sha256=7f29564a4fd87c5c58f8aa999972d71b49cfb12a2df572f21c04d4ba6ab38f18
  crates/laser-sema/src/ (*.rs, 43 files) root-sha256=1b821ca58abefbfa9d048702cddeb9f7f67295236d6c1d3c63e911e6f36ae186
  crates/laser-native/src/fragment/ (*.rs, 7 files) root-sha256=db3169c82870293b9ef1d58a55f92ce203d58254aaeefeddf058d38d5967cbd5
  crates/laser-cli/src/commands.rs sha256=685cf75462be89e41d311b0e01d0e066d2a92038cf8f47aee199711814a7a0bd
  crates/laser-cli/src/input.rs sha256=92c61ea5a4a67be3d1c289d58bd263465e1e15ed95af78b73f2b14bccbc3f426
  crates/laser-cli/src/fragment.rs sha256=0d232864d589af2488f88c08f222ae1fa52f428e01252206e7a87ffc23cd83d7
  crates/laser-native/src/fragment.rs sha256=60039a226457784d98e1bc2a35410b3ed5b6a6c9ef85f90fe7dd4fe019f51f44
7. Loader: macOS deployment trusts dyld to map the Mach-O image.
  Linux deployment trusts the Linux kernel's ELF loader and static musl startup (rcrt1 / __dls2) to map the ELF image; see showcase/lexer/arm-d/README.md, Linux Arm64.
  Each loader/startup is trusted only for its deployment; external components are not vendored or authenticated by this audit.
[now] Image and mandatory literal equality:
  showcase/lexer/arm-d/image/s4v2/lexer-image.words sha256=afabb30222375abdb5f56b0e300309e7ed81c62d1c425f15c7a509b2bc20a7f3
  8324 words; 33296 bytes; LE image sha256=f2821ad4d1a0ba8bc2c304db3b90a34c610c00fdf5e5c9f6ee9ae92b56d7c7cf
  Literal theorem: S4V2R.V2.shapeRecipeImage_words_literal (full word list; equality checked now by check_literal.py).
  validator-s4v2r/S4V2R/V2/Literal.lean sha256=b71e8341a054377c937177f44ace51d0a896c3bc8d658bdf2706251a718fb545
[boundary] Not trusted: compiler, allocator, encoder, writer, C compiler, LLVM, rustc, assembler, linker.
[evidence] Deployment: complete file extent and complete loaded extent (including pool/padding) must equal the literal at the exact address called; hashes alone do not establish equality.
  showcase/lexer/arm-d/src/adapter.rs sha256=0819849e452a8e7bb67db6b178ee8c1bb3f89dfa94c022f9b64736489bdc6620
  showcase/lexer/arm-d/src/extractor.rs sha256=29322b1e76ef90b3f8acb467d25a93dddf8f03c1f0231e8d3911e9a57335d129
  showcase/lexer/arm-d/src/elf_extractor.rs sha256=cfbd64ec98911074a112dbb585eb62216f5fae34f0a63808d18e37da0c4eec33
  validator-s4v2r/S4L-GATE-REPORT.md sha256=c4ac86179bf44d91fe907b8f70fe642f15e76ca808143ef9ce370446a8924b3d
  That report records all five macOS file/loaded checks.
  [recorded] Linux VM on Studio A (orchestrator report): all five images passed ELF file/loaded equality, 32 goldens and span equality on 310 dev + 310 held-out inputs; record: showcase/lexer/bench/recorded/2026-10-26-studio-a-linux-vm-s5.md.
  showcase/lexer/bench/recorded/2026-10-26-studio-a-linux-vm-s5.md sha256=079b7f5e6ef8b6825b696955b9862cfca3fd3c3fd5ad9da35d001a780e7ac221
  These are recorded deployment evidence, not a proof of the OS, harness or benchmark; deployment checks were not rerun by this command. Linux hardware conformance of the ISA semantics is not recorded.
[now] Directory hashes: sorted relative UTF-8 paths; each entry is u64 big-endian path byte length, path bytes, u64 big-endian content byte length, exact file bytes; recursive, excluding dot paths, target/ and raw/; encountered symlinks and non-UTF-8 paths fail.
```
