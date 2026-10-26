# Audit the proved lexer images

<!-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — publish the exact artifact boundary. -->

[observed] From the repository root, run:

```sh
cargo run -q -p laser-cli -- audit s4v2 --human
```

[observed] Select `s3`, `s4homes`, `s4recipe`, `s4lite` or `s4v2`. The default
requires Python 3 and the source checkout, and does not run Lean. `[now]` means
recomputed from current bytes; `[receipt]` means a recorded Lean result. The
existing independent `arm-d/check_literal.py` checks the literal, metadata,
manifest and every receipt source hash, including added/deleted Lean files.
The command also checks the ISA source bytes against the recorded revision's
SHA-256 pins in `validator/conformance/RECORD.md`. Those pins were captured
from local Git objects and compared byte-for-byte with the current files;
running the command requires no Git history or network access.
The small `image/**/audit-receipt.json` files bind theorem statements, axiom
reports and admission counts to those literal receipts and the cited evidence.
Receipts are checked-in evidence, not an independent proof checker.

[observed] `laser audit s4v2 --check --human` builds the package's `Axioms`
target, runs its admission audit, invokes its receipt executable and bounded
serial kernel replay, and captures Lean's `#check` and `#print axioms` output.
It compares those results with the audit receipt. `--refresh` performs the same
checks and writes the audit receipt; the package executable may also refresh
its literal receipt. Logs go under ignored `arm-d/raw/s5audit/`. Fresh checks
currently require macOS because the existing replay guards use libproc; the
default receipt audit is portable. Each fresh command has a 38-GB process
guard and a 900-second limit; the prerequisite build allows 3,600 seconds
because a cold recipe proof cache takes longer. Imported objects remain trusted by bounded replay;
full-closure replay remains the integration check.

[observed] The seven trust categories follow LLP 0002.003 §3.1. Lean's kernel
and the platform loaders are external components: repository hashes identify
the toolchain pin and deployment boundary, not vendored kernel/loader sources.
File and loaded-memory equality are recorded deployment evidence. This command
does not rerun a deployed executable or prove the OS, harness or benchmark.
The frozen IR and Lean proofs are unchanged.

[inferred] A separate CLI feature module fits the existing argument/output
structure and reuses the repository's JSON/SHA-256 code and literal checker,
without an external crate or a new CI check.

[observed] Full current `s4v2` output, captured at 2026-10-26T20:52:50Z by running
`./target/debug/laser audit s4v2 --human`:

```text
Laser proved lexer audit: s4v2
[now] literal check passed: 8324 words, 33296 bytes; image SHA-256 f2821ad4d1a0ba8bc2c304db3b90a34c610c00fdf5e5c9f6ee9ae92b56d7c7cf
[now] All 3876 receipt file hashes and the exact Lean source set match current bytes.
[receipt] Lean results captured 2026-10-26T20:51:36Z; Lean not rerun; use --check.
  showcase/lexer/arm-d/image/s4v2/literal-receipt.json sha256=7715bbb3dfc5809791a72b737d464bfcee22739479ad0499c036901fc016f359
  showcase/lexer/arm-d/image/s4v2/audit-receipt.json sha256=12410a202476328372192443058c8b79e96738da206a4db4572359b8c749b85a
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
[now] Trusted base (exactly LLP 0002.003 §3.1; hashes identify current repository bytes):
1. Lean kernel: leanprover/lean4:v4.34.1 (external toolchain; kernel source is not vendored).
  validator/lean-toolchain sha256=d5edba4e4b8faad9c1baeadb265716d20d03be4d1a2647dc5e35b0c0325bea7b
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
4. Frozen fragment IR is the specification; Laser source and goldens are readable companions:
  showcase/lexer/fragment/ir/ (*.lean, 22 files) root-sha256=235701717e82911d0b9acfd695b66e17edc562be5a1dde9c65784b1d7caf40b8
  validator/Validator/Showcase/LexerS3.lean sha256=e25562945d684548d3d5340bdeec128dc890efe42547466e09872905629bcdf7
  Frozen IR plus LexerS3 frame adaptation: frozenProgramHash=e571fb60f5c09c7fc292ba03197a2075456b7008b04d5a7cffbc46c0c0dbf824
  showcase/lexer/fragment/ (*.lsr, 7 files) root-sha256=944388ff5880ae99aef54380c1d5355f09eba8c0893baaefa9d7df501650de2b
  ladder/02-lexer/fixtures/ (*.jsonl, 32 files) root-sha256=faf5b1b6d08371b895085ffcabd281f814e21d009c418abf7a5a33498f33ac8b
  ladder/02-lexer/fixtures/ (*.exact, 32 files) root-sha256=5f0c123c0f711a2ec4f5e8949e826b6b6266107422ef28fd908201599db2cbdd
5. Entry contract: InputContract, MachineEntry and ArtifactEntryFor in the relation/machine files above; layouts and padding:
  showcase/lexer/CONTRACT.md sha256=036c5bd590f0154ebe3c272239c02061a8357ba4cb1d2f90a31a605b96ee2c21
  x0=src x1=n x2=tokens x3=tokenCapacity x4=refusals x5=scratch x6=frames -> x0=ntok x1=nref x2=consumed
  Valid UTF-8; n <= 16777214; 64 LF padding bytes; tokenCapacity >= 2*n+1 and < 2^53; contractual alignment/disjointness/no-wrap; private frame 25904 bytes, alignment 16.
  LE layouts: Token 16 bytes/alignment 4 (start@0, end@4, line@8, col_kind@12: u32); 20 Refusals, each 12 bytes/alignment 4 (id@0, line@4, col@8: u32); two 5793-element Level arrays, stride 16/alignment 8 (indent@0: u64, attributes@8: bool).
6. Laser front end is trusted until S6 (source -> IR is not proved):
  crates/laser-core/src/ (*.rs, 7 files) root-sha256=7cb7e1e0ecbd149f99ba7f1f04a7f2008b68229e927f2ebeda52543b6d00ce44
  crates/laser-syntax/src/ (*.rs, 24 files) root-sha256=fd3aae4853003fb3cdf9cb2060f42dd5d8d08371f26c6b792ed914217707a29a
  crates/laser-sema/src/ (*.rs, 43 files) root-sha256=bb0340dc4eafd20707001cbfaa3197a4477f982dc52fdb4a68dc0c9658b1d90a
  crates/laser-native/src/fragment/ (*.rs, 7 files) root-sha256=65b960a693000913f2682f7b1775caf43489d58a0b3c93421c16db87ada51391
  crates/laser-cli/src/commands.rs sha256=685cf75462be89e41d311b0e01d0e066d2a92038cf8f47aee199711814a7a0bd
  crates/laser-cli/src/input.rs sha256=92c61ea5a4a67be3d1c289d58bd263465e1e15ed95af78b73f2b14bccbc3f426
  crates/laser-cli/src/fragment.rs sha256=0d232864d589af2488f88c08f222ae1fa52f428e01252206e7a87ffc23cd83d7
  crates/laser-native/src/fragment.rs sha256=60039a226457784d98e1bc2a35410b3ed5b6a6c9ef85f90fe7dd4fe019f51f44
7. Loader: macOS dyld maps the Mach-O image (external OS component, not vendored or authenticated by this audit).
  Linux kernel ELF loader is trusted when the ELF deployment port is used; this checkout's audit makes no Linux deployment or hardware-conformance claim.
[now] Image and mandatory literal equality:
  showcase/lexer/arm-d/image/s4v2/lexer-image.words sha256=afabb30222375abdb5f56b0e300309e7ed81c62d1c425f15c7a509b2bc20a7f3
  8324 words; 33296 bytes; LE image sha256=f2821ad4d1a0ba8bc2c304db3b90a34c610c00fdf5e5c9f6ee9ae92b56d7c7cf
  Literal theorem: S4V2R.V2.shapeRecipeImage_words_literal (full word list; equality checked now by check_literal.py).
  validator-s4v2r/S4V2R/V2/Literal.lean sha256=b71e8341a054377c937177f44ace51d0a896c3bc8d658bdf2706251a718fb545
[boundary] Not trusted: compiler, allocator, encoder, writer, C compiler, LLVM, rustc, assembler, linker.
[evidence] Deployment: complete file extent and complete loaded extent (including pool/padding) must equal the literal at the exact address called; hashes alone do not establish equality.
  showcase/lexer/arm-d/src/adapter.rs sha256=ecd68404b386ffa5fccdfd63c06c0751ad8b32d4ca8298ad88af0b72ff6e29bf
  showcase/lexer/arm-d/src/extractor.rs sha256=29322b1e76ef90b3f8acb467d25a93dddf8f03c1f0231e8d3911e9a57335d129
  validator-s4v2r/S4L-GATE-REPORT.md sha256=c4ac86179bf44d91fe907b8f70fe642f15e76ca808143ef9ce370446a8924b3d
  That report records all five file/loaded checks. They are recorded deployment evidence, not a proof of the OS, harness or benchmark; deployment checks were not rerun by this command.
[now] Directory hashes: sorted relative UTF-8 filename:size\n followed by exact file bytes, recursively, excluding dot paths, target/ and raw/.
```
