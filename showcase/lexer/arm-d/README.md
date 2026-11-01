# Arm (d): image packaging and deployment checks

[observed] The default build uses the real lexer exports,
[`image/lexer-image.json`](image/lexer-image.json) and the independent
[`image/lexer-image.words`](image/lexer-image.words): **17,785 words, 71,140 bytes**,
SHA-256 of the LE image bytes
`af972a8a11b41b749a3e1d48ffbc914c55ba2e3758b9de1dc07544c9f3bee9f9`.
[`lexer_compiles`](../../../validator/Validator/Lower/FragmentV1Alloc/Lexer.lean)
states `compiler.compile lexerS3 = .ok lexerImage`;
[`lexerImage_words_literal`](../../../validator/Validator/Lower/FragmentV1Alloc/Literal.lean)
identifies its words.
[`MetadataLiteral.lean`](../../../validator/Validator/Lower/FragmentV1Alloc/MetadataLiteral.lean)
pins entryOffset=0, codeWords=17707, the 17707-true/78-false bitmap,
poolOffsets=[($threshold, 70828, 309)], frameBytes=25904 and frameAlign=16.
The export-hardening pass kernel-checked all six metadata equalities and reran
the exporter against the current sources; the words and image SHA-256 stayed unchanged.

[observed] The default S3 image has the proved refinement
`Validator.S3.lexer_encoded_refines`; the opt-in S4 image has
`Validator.Lower.FragmentV1.S4Homes.lexer_encoded_refines`. Both use the same
`Refines`, frozen `lexerS3`, observation, safety monitors and ABI contract.
File/loaded equality ties the deployed bytes to each theorem's image.

[observed] The small packaging fixture remains under [`image/standin/`](image/standin/)
and in the unit tests. It returns `ntok=0, nref=0, consumed=n` and is not the lexer.
Select it explicitly with `ARM_D_STANDIN=1`; missing real exports now fail the default
build. Fixture builds should use a separate Cargo target directory.

[inferred] Lane E implements [LOWERING §7](../../LOWERING.md#7-encoder-mach-o-writer-words-check-and-audit)
and [LLP 0002.003 §3.3](../../../llp/0002.003-validated-native-backend.rfc.md#33-the-proved-boundary-and-the-timed-boundary).
The bench tools accept this binary like the other arms. It adds no repository gate. The only Rust dependency is the repository's
`lexer_common` path crate; the standalone Cargo crate has an empty `[workspace]`.

## Select any audited image

[observed] `ARM_D_IMAGE` and `laser audit` accept all twelve proved images:

| Name | Receipt package | Receipt executable |
|---|---|---|
| `s3` | `validator` | `literal-receipt` |
| `s4homes` | `validator-s4homes` | `s4homes-receipt` |
| `s4recipe` | `validator-s4homes` | `s4recipe-receipt` |
| `s4lite` | `validator-s4v2r` | `s4lite-receipt` |
| `s4v2` | `validator-s4v2r` | `s4v2-receipt` |
| `inline` | `validator-inline` | `inline-receipt` |
| `promote` | `validator-promote` | `promote-receipt` |
| `clean` | `validator-clean` | `clean-receipt` |
| `tune` | `validator-tune` | `tune-receipt` |
| `shape` | `validator-shape` | `shape-receipt` |
| `dscan` | `validator-dscan` | `dscan-receipt` |
| `layout` | `validator-layout` | `layout-receipt` |

<!-- @ref LLP 0002.003.001#718-the-laid-out-dscan-image-proved — the proved measured v2 layout supersedes the unproved handoff. -->

[observed] **The laid-out dscan image (`layout`) is the fastest proved image**,
at **0.809–0.835× arm (c)** in the
[2026-11-01 Studio A v2 record](../bench/recorded/2026-11-01-studio-a-layout3.md#v2-the-checker-compatible-re-plan).
All 5,948 words (23,792 bytes), pool and padding included, equal those linked
into that record's `dscan-layout2` executable, SHA-256
`6ec55c74d0f9c6bacefd40eb0e111a1354f8956a04053ad8fbe97190d4c62bf8`.
The proved/exported/linked LE payload SHA-256 is
`90dbcda6de4ebf31b495964b1a0d35b2648b004b6da03bbf8305309ed2c3783b`;
[the integration notes](../../../validator-layout/Layout/Dscan/Integration/NOTES.md)
give the binding and exact commands. No new timing is claimed.
The proved export at [`image/layout/`](image/layout/README.md) is the source
of truth; `image/dscan-layout-unproved/` remains historical evidence.

[observed] The seven route-(b)/layout images use `image/<name>/` exports and receipts.
Their new `Integration/Literal.lean` files pin every word and metadata field
with kernel-checked equalities against the existing image constants. Receipt
execution checks current source/configuration hashes, rebuilds the integration
audit and replays its selected headline, literal, statement-pin and audit
modules serially. Layout additionally pins and audits the universal checker
headline and replays `Layout.Dscan.Proved`. Imported proof objects remain
trusted by bounded replay.
The proved modules and image constants are unchanged. Dscan's literal and
decode checks now use the tracked export, so dscan's own checks need no
untracked scan files. [observed] Its imports still reach upstream route-(b)
modules that read regenerated inputs (for example `SShape.Image`'s
`raw/shape/shaped.bin`); on a fresh checkout run
`showcase/lexer/regenerate-route-b.sh` first. Their source inventory includes tracked files and unignored new sources, excluding ignored
scratch drivers and caches. See [AUDIT.md](../AUDIT.md) for current checks.

```sh
# From the repository root; this may spawn Lean, so use the lane memory guard.
showcase/lexer/regenerate-route-b.sh   # fresh checkout only
ARM_D_IMAGE=layout cargo build --release --manifest-path showcase/lexer/arm-d/Cargo.toml
cargo run -q -p laser-cli -- audit layout --check --human
cargo run -q -p laser-cli -- audit s6 --check --human
```

## Select the proved S4 homes image

[observed] S3 remains the default. Select S4 explicitly:

```sh
ARM_D_IMAGE=s4homes RUSTFLAGS='-C target-cpu=native' \
  CARGO_TARGET_DIR=showcase/lexer/arm-d/target/s4homes \
  cargo build --release --manifest-path showcase/lexer/arm-d/Cargo.toml
showcase/lexer/arm-d/target/s4homes/release/arm-d --image-info
```

[observed] This selects [`image/s4homes/`](image/s4homes/): **11,542 words /
46,168 bytes**, SHA-256
`650cbfbd6c967fe8af445653fd79959b78503bbc6c10f6a9ef59df9e1557252c`,
exactly R1's session-1 export. It uses eight-byte scalar homes and omits the
undefined-local zero prefix. The entry/ABI and frame size are unchanged;
codeWords=11464 and poolOffsets=[($threshold, 45856, 309)].
`ARM_D_IMAGE=s3` explicitly selects the default. Named selections reject
`ARM_D_WORDS`; existing paired JSON-path/words-path overrides continue to use
S3's gates. `ARM_D_STANDIN` conflicts with every explicit selection.

[observed] The S4 build runs `lake exe s4homes-receipt` in
[`validator-s4homes/`](../../../validator-s4homes/) and
`python3 -I check_literal.py --image s4homes`. Its default audit target checks
zero admissions, constructor dependencies, implementation overrides, the exact
headline type and all eight literal theorem types. The source scan covers every
Lean file in both packages and the frozen IR, both lakefiles and their options.
R1's two exact checked declaration insertions are the sole additional source
allowance; candidate-only unsafe snapshot elaborators receive no insertion or
option exemption. Their kernel-checking argument is in
[`SourceAudit.lean`](../../../validator-s4homes/S4Homes/SourceAudit.lean).

[observed] The independent S4 receipt records all three source roots, both
packages' toolchains, lakefiles and manifests, and the S4 words file. Before
writing it, the executable compares the entire tree with its elaboration-time
hashes and replays exactly `S4Homes.Attempt`, `S4Homes.Axioms`, `S4Homes.Literal`
and `S4Homes.MetadataLiteral` with `leanchecker`, each in its own process with
the same memory/time guard as S3. Imported modules remain trusted by this bounded
replay. The orchestrator runs the full closure after merge:

```sh
(cd validator-s4homes && LEAN_NUM_THREADS=1 lake env leanchecker --fresh S4Homes.Axioms)
```

[observed] Regenerate the S4 exports/literals and receipt, or check them directly:

```sh
(cd validator-s4homes && LEAN_NUM_THREADS=1 lake exe s4homes-export)
(cd validator-s4homes && LEAN_NUM_THREADS=1 lake exe s4homes-receipt)
python3 -I showcase/lexer/arm-d/check_literal.py --image s4homes
```

[inferred] Use separate Cargo target directories when keeping both executables
for comparisons. Both selections use the same Mach-O writer, complete linked and
loaded extent checks, caller storage and harness. The S3 sources, literal files
and receipt are unchanged. Studio B timings are unofficial; held-out inputs stay
sealed until S5.

## Select the proved S4 recipe image

[observed] `ARM_D_IMAGE=s4recipe` selects the `compiler atomicWide` image,
which adds atomic expression and operand recipes to the homes configuration.
S3 remains the default; the existing homes selection retains its checks.

```sh
ARM_D_IMAGE=s4recipe RUSTFLAGS='-C target-cpu=native' \
  CARGO_TARGET_DIR=showcase/lexer/arm-d/target/s4recipe \
  cargo build --release --manifest-path showcase/lexer/arm-d/Cargo.toml
showcase/lexer/arm-d/target/s4recipe/release/arm-d --image-info
```

[observed] [`image/s4recipe/`](image/s4recipe/) contains 10,024 words /
40,096 bytes, SHA-256
`b742be3db0651fb600eb3388f7c99a142d9135f0294977ee420f8d94e2478b42`.
All words equal the original atomic recipe prototype. There are 9,946 code
words, followed by the 309-byte threshold pool at byte 39,784 and zero padding.
Entry offset is zero; the frame is 25,904 bytes aligned to 16.
The canonical theorem is
`Validator.Lower.FragmentV1.S4Homes.Recipe.lexer_encoded_refines`.

[observed] The real build runs `lake exe s4recipe-receipt` and
`python3 -I check_literal.py --image s4recipe`. The default S4 audit checks
both headlines, exact empty admission equality and all sixteen literal theorem
types. Its source scanner covers every recipe Lean source with no new allowance.
The separate recipe receipt covers all three source roots, both package
configurations and the recipe words file. It rejects changed, added and deleted
sources against the compiled audit snapshot, before and after kernel replay.
The recipe replay checks exactly `S4Homes.Recipe.Headline`, `S4Homes.Axioms`,
`S4Homes.Recipe.DeployedImage`, `S4Homes.Recipe.Literal` and
`S4Homes.Recipe.MetadataLiteral`, serially with the existing memory/time guard.
Imported declarations are trusted during this bounded replay; the full-closure
command above remains the orchestrator's after-merge check.

```sh
(cd validator-s4homes && LEAN_NUM_THREADS=1 lake exe s4recipe-export)
(cd validator-s4homes && LEAN_NUM_THREADS=1 lake exe s4recipe-receipt)
python3 -I showcase/lexer/arm-d/check_literal.py --image s4recipe
```

[observed] Named selections reject `ARM_D_WORDS` and conflict with
`ARM_D_STANDIN`. The same writer and complete linked/loaded byte comparisons
apply to each selected image. See
[`S4R-GATE-REPORT.md`](../../../validator-s4homes/S4R-GATE-REPORT.md) for dev,
golden and unofficial Studio B timing evidence.


## Select the proved V2 and V2-lite recipe images

[observed] S3 remains the default. The two additional named selections export
exactly the compiler images pinned in `validator-s4v2r/`:

| Selection | Words / bytes | Code words | SHA-256 of all LE words |
|---|---:|---:|---|
| `s4v2` | 8,324 / 33,296 | 8,246 | `f2821ad4d1a0ba8bc2c304db3b90a34c610c00fdf5e5c9f6ee9ae92b56d7c7cf` |
| `s4lite` | 9,723 / 38,892 | 9,645 | `027b3c9eca126162507c393cca3c3a2643a0320f2031a2336242ede4be08b41c` |

[observed] Both have entry zero, frameBytes=25904, frameAlign=16, the original
309-byte threshold pool and three padding bytes. Their canonical refinement
headlines are now **unconditional**:
`S4V2R.V2.lexer_shape_recipe_refines` and
`S4V2R.Lite.lexer_lite_recipe_refines`. The whole-type pins in
[`StatementPins.lean`](../../../validator-s4v2r/S4V2R/StatementPins.lean)
reject added or missing premises. See
[LLP 0002.003.001 §4](../../../llp/0002.003.001-s4-search-record.research.md#4-s4-result-v2-proved)
for the completed S4 result and
[S4L-GATE-REPORT.md](../../../validator-s4v2r/S4L-GATE-REPORT.md) for gate evidence.

```sh
ARM_D_IMAGE=s4v2 RUSTFLAGS='-C target-cpu=native' \
  CARGO_TARGET_DIR=showcase/lexer/arm-d/target/s4v2 \
  cargo build --release --manifest-path showcase/lexer/arm-d/Cargo.toml
ARM_D_IMAGE=s4lite RUSTFLAGS='-C target-cpu=native' \
  CARGO_TARGET_DIR=showcase/lexer/arm-d/target/s4lite \
  cargo build --release --manifest-path showcase/lexer/arm-d/Cargo.toml
python3 -I showcase/lexer/arm-d/check_literal.py --image s4v2
python3 -I showcase/lexer/arm-d/check_literal.py --image s4lite
```

[observed] Each build runs its `s4v2-receipt` or `s4lite-receipt` executable in
`validator-s4v2r/`, then the independent checker. The receipt requires the default
`S4V2R.Axioms` build and replays the selected assembly, audit, deployed-image,
word-literal and metadata-literal objects in five bounded serial kernel runs.
Imported objects remain trusted by this per-build replay. The compiled receipt
snapshot and independent Python check bind all Lean sources in six roots (the
frozen IR, validator, homes, shape, V2R and the imported experiments source root),
all four packages' configurations and the selected words file. The source scan
retains homes' checked bridge allowance and permits only the existing exact
memory-limit settings and bounded validation's `Elab.async false` scope.

[observed] `S4V2R/{V2,Lite}/DeployExport.lean` exposes `DeployExport.write root`;
these export the actual image directly without rewriting its literal proofs.
To regenerate from the repository root:

```sh
mkdir -p validator-s4v2r/.lake
cat > validator-s4v2r/.lake/DeployImages.lean <<'LEAN'
import S4V2R.V2.DeployExport
import S4V2R.Lite.DeployExport
#eval S4V2R.V2.DeployExport.write ".."
#eval S4V2R.Lite.DeployExport.write ".."
LEAN
(cd validator-s4v2r && LEAN_NUM_THREADS=1 lake build S4V2R.V2.DeployExport S4V2R.Lite.DeployExport)
(cd validator-s4v2r && LEAN_NUM_THREADS=1 lake env lean -M 30000 .lake/DeployImages.lean)
(cd validator-s4v2r && LEAN_NUM_THREADS=1 lake exe s4v2-receipt)
(cd validator-s4v2r && LEAN_NUM_THREADS=1 lake exe s4lite-receipt)
```

[observed] Both tuples in `S4V2R/StatementPins.lean` now name the unconditional
headlines. The [audit command and captured V2 output](../AUDIT.md) publish the
headline, axiom report, admission counts, source hashes and deployment boundary.
Full-closure replay after integration remains the orchestrator's check:
`(cd validator-s4v2r && LEAN_NUM_THREADS=1 lake env leanchecker --fresh S4V2R.Axioms)`.

## Trust argument

[observed] Before a real-image build writes an object, [`build.rs`](build.rs) runs
`lake exe literal-receipt` from this tree's `validator/` directory and fails if
the Lean audit or kernel replay fails. It then runs `python3 -I check_literal.py`
on the selected JSON and words files, including explicit
`ARM_D_IMAGE`/`ARM_D_WORDS` overrides. [`check_literal.py`](check_literal.py) uses only
the Python standard library. It reads the **theorem statements** in `Literal.lean`
and `MetadataLiteral.lean`, independently of the exporter, and compares every word
and every Image metadata field in each file against those literals. It checks the
complete bitmap, pool names/order/offsets/lengths, and frame fields. Its narrow Lean
parser ignores nested comments and pins the complete file skeleton, including
imports, namespace, options, declarations and trailing commands. Missing,
extra, duplicate or mistyped JSON fields fail. Fixed schema/ABI strings are checked
against explicit schema constants; they are not Image projections proved by Lean.

[observed] The same checker verifies wordsSha256 from the literal's complete LE
bytes and all three provenance hashes against current source bytes. The frozen hash
uses `Encode/Export.lean`'s convention: sort frozen IR `.lean` files by basename,
append `basename:byteLength\n` and exact file bytes for each, then append the
length-delimited `LexerS3.lean` adaptation. Relation and machine hashes cover their
exact file bytes. Cargo tracks both complete source directories, the top-level
Lean module, toolchain, Lake configuration/manifest, checker, exports and receipt,
so edits, additions and deletions rerun the check. Only explicit `ARM_D_STANDIN=1` skips Lean and this check
for the separate packaging fixture. The successful check prints the image SHA-256.

[inferred] Choosing the build hook keeps this check at the image consumer and covers
direct Cargo invocations as well as bench-driven builds, without changing the shared
bench driver. The source parser requires a current receipt from `lake exe
literal-receipt`, whose imports build both literal proofs and the failing S3 audit.
The checked-in receipt is a record; the consumer's Lean invocation supplies the
build evidence. Python alone validates consistency and cannot prove Lean ran.

[observed] [`writer.rs`](src/writer.rs) consumes the JSON manifest and serializes an
ARM64_ALL little-endian `MH_OBJECT`, with two load commands: `LC_SEGMENT_64` and
`LC_SYMTAB`. The unnamed object segment contains one `__TEXT,__text` section, including
all code, pools, and padding without relocation entries. The mixed section has
`S_ATTR_SOME_INSTRUCTIONS`, never `S_ATTR_PURE_INSTRUCTIONS`. There is no atom-splitting
header flag. `_SYMBOL` denotes the image start; `_SYMBOL_end` denotes its exclusive end.
The entry is `start + entryOffset`, including when that offset is nonzero.

[observed] Field layouts were read locally from the installed SDK:

- `/Applications/Xcode.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk/usr/include/mach-o/loader.h`:
  `mach_header_64`, `segment_command_64`, `section_64`, `symtab_command`, dyld opcodes.
- `/Applications/Xcode.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk/usr/include/mach-o/nlist.h`:
  `nlist_64`, `N_EXT`, `N_SECT`.
- `/Applications/Xcode.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk/usr/include/mach-o/fixup-chains.h`:
  chained-fixup headers, starts, pointer formats, and stride/next fields.

[observed] [`extractor.rs`](src/extractor.rs) imports no writer code, layout constants,
or parsing helpers. It bounds-checks the commands, tables, symbols, section and VM/file
mapping independently, locates the two external section symbols, checks exact size and
entry offset, and compares **every byte** of their extent with LE bytes of the independent
literal export. It checks ordinary legacy rebase/bind/weak/lazy destinations and chained
fixups. For conservative rejection it forbids all section relocations and
dyld fixups anywhere in its `__TEXT` segment, including outside the
image. Chained lists in other segments are walked with page, file, format, and destination
bounds so they cannot escape into the image. Unsupported threaded binds, dynamic
relocation tables, firmware chain-start sections, encrypted images, function-variant
fixups, unknown pointer formats with chains, FAT images, ARM64E, and stripped symbols
fail closed. Only thin ARM64_ALL objects/executables are supported.

[observed] Every segment permits only `SG_NORELOC` and `SG_READ_ONLY` flags;
`SG_HIGHVM`, protected segments, and other flags fail closed before any mapping
or chain inspection. The image's initial protection must be RX without write;
`MH_EXECUTE` additionally requires that of its maximum protection. Chained imports
support formats 1–3 with bounded import tables and terminated names in the symbol
pool. Compressed and unknown symbol formats fail closed.

[observed] [`adapter.rs`](src/adapter.rs) repeats the file check, then compares the
whole **actual loaded extent** as a generated `static IMAGE_START: [u8; N]`, where
`N` is the independent literal's byte length, and requires the linker end symbol
at exactly `start + N`. This supplies one complete Rust object for comparison.
It calls exactly the returned
`base + entryOffset` address using inline assembly: x0–x6 contain source, logical length,
token pointer/capacity, refusal pointer, scratch, and frames; x0/x1/x2 become `LexOut`.
Per-thread caller storage has two 5793-entry, 16-byte Level partitions (185,376 bytes)
and a separate 25,904-byte, 16-aligned private frame region. Scratch and frame bytes use
`MaybeUninit`; there is no per-call allocation or clearing. The image must initialize
every byte it reads. TLS setup and equality checks precede the common harness's timing.
The adapter has the same five-argument `LexFn` interface as the other arms; common
`Padded`, `project`, goldens and timing are reused unchanged.

[inferred] The exporter, writer, assembler, compiler and linker remain untrusted producers.
Acceptance links the kernel-checked source literals to both exports, the full linked
extent and the full loaded extent. Hashes identify the source revisions and image;
word-by-word equality supplies the image check. Reports on stderr
bind the executable SHA-256, image SHA-256, loaded/called addresses, offsets and manifest
provenance hashes. The OS/dyld loader, mapped memory and the absence of subsequent text
mutation remain trusted; a pre-call check cannot prove them. Neither this Rust reader nor
the harness is kernel verified. A matching file alone does not authenticate the Lean
literal, the exporter, the theorem or its hypotheses. Hashes identify reports only.

## Linux Arm64

[observed] Linux selects an ELF container for exactly the same image words,
bitmap, pools, padding and entry offset. S3 remains the default; the original
five S3/S4 images were cross-built with the Linux path. [`elf_writer.rs`](src/elf_writer.rs)
emits ELF64 little-endian AArch64 `ET_REL`, with one allocated executable
`.laser_image` section (`SHF_ALLOC|SHF_EXECINSTR`), no relocations, and global
start/end extent symbols. Local `$x`/`$d` mapping symbols describe code/data
transitions. The empty, non-allocated `.note.GNU-stack` requests a non-executable
process stack. The existing Mach-O writer is unchanged.

[observed] Layouts were read from primary sources on 2026-10-26, rather than
reconstructed from memory:

- System V [gABI ELF Header](https://gabi.xinuos.com/elf/02-eheader.html),
  [Sections](https://gabi.xinuos.com/elf/03-sheader.html),
  [Symbol Table](https://gabi.xinuos.com/elf/05-symtab.html),
  [Relocation](https://gabi.xinuos.com/elf/06-reloc.html),
  [Program Loading](https://gabi.xinuos.com/elf/07-pheader.html) and
  [Dynamic Linking](https://gabi.xinuos.com/elf/08-dynamic.html), online 4.3 draft:
  `Elf64_Ehdr`, `Shdr`, `Sym`, `Rela`, `Phdr`, `Dyn` and their field meanings.
- Arm [AAELF64](https://github.com/ARM-software/abi-aa/blob/main/aaelf64/aaelf64.rst),
  §§5.2, 5.6.5, 5.7 and 5.7.15: machine 183, zero processor flags, mapping
  symbols, relocation encodings and dynamic write footprints.
- Arm [AAPCS64](https://github.com/ARM-software/abi-aa/blob/main/aapcs64/aapcs64.rst),
  §§6.1.1–6.1.2 and 6.4.5: register preservation and 16-byte SP alignment.

[observed] [`elf_extractor.rs`](src/elf_extractor.rs) shares no code, constants
or parsing helpers with either writer. On Linux, `prepare()` reads
`/proc/self/exe`, checks `ET_EXEC` or static PIE `ET_DYN`, bounded headers,
sections, symbols, file and virtual ranges, and exact start/end size. The
entire image section must map into exactly one file-backed, readable,
executable, non-writable `PT_LOAD`, with the expected file/virtual translation.
Overlapping load page ranges and writable file aliases fail. Every image byte,
including pools and padding, must equal the independent literal.

[observed] The reader checks RELA tables both through section headers and
independently through `PT_DYNAMIC`, including `DT_JMPREL`; hiding a relocation
section does not hide its dynamic table. Every supported linked relocation's
whole write must lie in a writable, non-executable load segment. This also
rejects writes that begin before the image and overlap it. `DT_RELACOUNT` is
bounded and its prefix must consist of symbol-free `R_AARCH64_RELATIVE` entries.
Unsupported relocations, REL/RELR, Android packed/authenticated encodings,
text relocations, unknown dynamic tags, external interpreters/libraries,
extended table numbering and stripped symbol tables fail closed. The supported
deployment profile is a static musl executable or static PIE with ordinary
RELA fixups. Byte-level fixtures exercise both forms on macOS; these cross-builds
are static `ET_EXEC` without a dynamic segment.

[inferred] The trust argument retains all build-time receipts and literal
checks. On Linux, the kernel's ELF loader and musl's startup replace dyld as
trusted loading/startup components. The same adapter then compares the complete
loaded Rust array and exclusive end symbol before calling `start + entryOffset`.
The reader enforces `PT_LOAD` file/address congruence modulo both `p_align` and
64 KiB, and excludes every segment except the image's own `PT_LOAD` from its
64 KiB-rounded pages, conservatively covering 4 KiB, 16 KiB and 64 KiB kernels.
The reader does not prove the kernel's actual page permissions, musl's behavior,
ISA/hardware correspondence, or absence of subsequent text mutation. Linux
execution and the span/golden checks must be completed in the VM; cross-building
and parsing the executable on macOS are not execution evidence.

[observed] **Entry-contract finding.** In
`validator/Validator/Showcase/FragmentV1Machine.lean:109`, `SPConstant` fixes SP
at every prefix. `ReservedConstant` at `:114` fixes x18, x29 and full v8–v15 at
every prefix; `ABIFrame` at `:124` restores SP, original LR/x30, x18, x19–x29
and full v8–v15 on completion. `Refines` at `:671` includes these obligations
alongside `RefinesAt` (`FragmentV1Relation.lean:321`), safety and termination.
`MachineEntry` (`FragmentV1Relation.lean:287`) supplies x0–x6. The image and
return PC are 4-aligned, private frames 16-aligned (`ArtifactEntryFor`,
`FragmentV1Machine.lean:211`); the theorem does **not** assume or establish an
initially 16-aligned host SP. It preserves whatever SP the caller supplies.

[observed] [`scan_registers.py`](scan_registers.py) independently decodes each
literal's fetchable words, excluding pools/padding by the literal bitmap. Its
closed scalar opcode list fails on unknown instructions and reports read/write
counts, implicit BL/LR use, every x18 access and forbidden register uses. All
57,008 code words decode: S3 17,707; homes 11,464; recipe 9,946; V2 8,246;
lite 9,645. There are zero x18 or x29 accesses, SP accesses, x6 writes, SIMD
instructions or system instructions. x19–x28 are used temporarily; their
restoration comes from the theorem, rather than the static scan. The scan is a
stricter sufficient operand check, not a proof of arbitrary A64 ABI preservation.

[inferred] These guarantees cover the base AAPCS64 preservation rules, with
stronger x18 and vector preservation. Linux's caller supplies the aligned SP;
the image never changes or accesses it. Apple/Linux differences in variadic or
stack argument packing and signed `char` do not arise: seven fixed, pointer/size
arguments occupy x0–x6 and source bytes are unsigned. The assembly bridge retains
the explicit x0/x1/x2 result convention. This is **not** an ordinary C function
returning a three-word `LexOut` aggregate (which would use AAPCS64's indirect
result convention). There are no floating-point/control-state instructions or
stack frame/unwind records in the image. Hardware/OS execution assumptions and
this caller bridge remain outside the Lean theorem; no Lean proof was changed.

[observed] Cross-build on this Apple Arm64 host (installed Rust musl target;
no C cross toolchain or external crates required):

```sh
mkdir -p showcase/lexer/arm-d/raw/linux
for image in s3 s4v2 s4homes s4recipe s4lite inline promote clean tune shape; do
  ARM_D_IMAGE="$image" RUSTFLAGS='-C target-cpu=native -C linker=rust-lld' \
    CARGO_TARGET_DIR="showcase/lexer/arm-d/target/linux-$image" \
    cargo build --release --target aarch64-unknown-linux-musl \
      --manifest-path showcase/lexer/arm-d/Cargo.toml --bin arm-d
  cp "showcase/lexer/arm-d/target/linux-$image/aarch64-unknown-linux-musl/release/arm-d" \
    "showcase/lexer/arm-d/raw/linux/arm-d-$image"
done
RUSTFLAGS='-C target-cpu=native -C linker=rust-lld' \
  CARGO_TARGET_DIR=showcase/lexer/arm-d/target/linux-arm-b \
  cargo build --release --target aarch64-unknown-linux-musl \
    --manifest-path showcase/lexer/arm-b/Cargo.toml --bin lexer_arm_b
cp showcase/lexer/arm-d/target/linux-arm-b/aarch64-unknown-linux-musl/release/lexer_arm_b \
  showcase/lexer/arm-d/raw/linux/arm-b
shasum -a 256 showcase/lexer/arm-d/raw/linux/arm-b showcase/lexer/arm-d/raw/linux/arm-d-*
python3 -I showcase/lexer/arm-d/scan_registers.py --self-test
python3 -I showcase/lexer/arm-d/scan_registers.py
```

[inferred] Arm (c) is skipped: its C emitter requires a C cross toolchain.
`target-cpu=native` deliberately targets the same Apple hardware running the
Linux VM; these executables are not a portable baseline for other Arm64 CPUs.

[observed] Copy [`linux-check.sh`](linux-check.sh) with the six executables
to a bundle directory. Add `dev/` containing the existing dev inputs and
`goldens/` copied from `ladder/02-lexer/fixtures/` (including `public/` and
`withheld/`). In the VM run `sh linux-check.sh /path/to/bundle`. The script
requires S3, V2 and arm (b), checks any supplied optional images, runs each
arm (d) binary's startup self-check and 32 projected goldens, rejects stand-ins,
checks arm (b)'s `--project` against every golden, then compares every binary's
`--spans` output against arm (b) with `cmp` on every dev and golden input.
This is the same byte-equality convention as `bench/same-spans.mjs`, using only
the shell and standard Unix tools; Node is unnecessary. All detected execution
and equality failures are reported before a nonzero exit.

## Commands (from the repository root, on this machine)

```sh
# Regenerate the receipt first; this builds both literal proofs and the S3 audit.
(cd validator && LEAN_NUM_THREADS=1 lake exe literal-receipt)
python3 -I showcase/lexer/arm-d/check_literal.py
python3 -I showcase/lexer/arm-d/test_check_literal.py
export RUSTFLAGS="-C target-cpu=native"
cargo test --manifest-path showcase/lexer/arm-d/Cargo.toml
cargo test --release --manifest-path showcase/lexer/arm-d/Cargo.toml
cargo build --release --manifest-path showcase/lexer/arm-d/Cargo.toml

ARM_D_STANDIN=1 CARGO_TARGET_DIR=showcase/lexer/arm-d/target/standin \
  cargo test --release --manifest-path showcase/lexer/arm-d/Cargo.toml

showcase/lexer/arm-d/target/release/arm-d-image write \
  showcase/lexer/arm-d/image/lexer-image.json /tmp/arm-d-real.o
otool -l /tmp/arm-d-real.o
nm -n /tmp/arm-d-real.o

showcase/lexer/arm-d/target/release/arm-d-image check \
  showcase/lexer/arm-d/image/lexer-image.json \
  showcase/lexer/arm-d/image/lexer-image.words \
  showcase/lexer/arm-d/target/release/arm-d
showcase/lexer/arm-d/target/release/arm-d-image loaded
showcase/lexer/arm-d/target/release/arm-d --image-info
showcase/lexer/arm-d/target/release/arm-d --spans ladder/02-lexer/bench/input_small.exact
```

[observed] `literal-receipt` imports both literal modules and `Validator.S3.Axioms`.
The audit compares the entire type of each of the eight literal theorems with
canonical projections and numeric data parsed from source. Expected numerals use
fixed constructors and instances; imported numeral instances cannot redefine the
expected words. It pins the headline's complete `Refines` statement and canonical
program/image arguments in all three corollaries. It requires the exact admissions
in `expectedOpen` (currently empty), and rejects reachable project implementation
overrides. Constructor, numeral-instance, alias and statement-substitution probes
run in restored local environments and export no probe declarations.

[observed] The source scan covers both package roots contributing to the imported
audit: `validator/` and `showcase/lexer/fragment/ir/`. Imports select these roots
from the two source locations in `lakefile.toml`; the compiler need not supply
`LEAN_SRC_PATH`. The scan rejects spelled or assembled unchecked kernel APIs,
declaration insertion outside restored audit probes, and Boolean option setters
or option scopes except the exact existing scheduling/warning lines. It also
rejects Lake option/argument override fields and kernel-related `-D` settings.
The audit checks its running kernel option, and the executable checks the options
captured at its own elaboration; it accepts no runtime option arguments.
`semantics/`, including its deliberate forge fixture, is outside this closure.
Receipt execution repeats the source/configuration scan and runs the pinned
toolchain's `leanchecker`; a replay failure prevents receipt generation.
[observed] A fresh replay of the whole imported environment was stopped after
900.659 seconds on 2026-10-25, with peak sampled RSS of 25,554,812,928 bytes
(23.8 GiB). The receipt therefore uses a bounded replay: `Validator.S3`,
`Validator.S3.Axioms` and both literal modules (about 13 s in all).
`ZContract` alone exceeds 38 GB (its `decide +kernel` contract proof), so it
and the rest of the closure are replayed once per merge to main, recorded in
LLP 0002.003 §11.7. A single prefix invocation exceeded 40 GB, so each exact
module is replayed in a separate process. Since `leanchecker` selects prefixes, the receipt makes
temporary exact-byte copies of each object (including any server/private parts)
under an isolated name; the objects' canonical import names remain unchanged.
Declarations imported from other modules are trusted by this replay; the source,
axiom, admission and override audits still cover their stated scopes. Each run
prints elapsed time and `/usr/bin/time -l` memory statistics.

[observed] [`image/literal-receipt.json`](image/literal-receipt.json), format v2,
records SHA-256 for every Lean file under those roots, `lean-toolchain`,
`lakefile.toml`, `lake-manifest.json`, and the words file. Python recomputes the
same exact path set and hashes. Any source edit, addition or deletion makes the
record stale. The executable also compares its elaboration-time imported-input
hashes with this tree before and after replay, and refuses a changed tree or a
different working directory. It has no optional repository-root argument.
A missing/stale receipt fails Python with the regeneration command above; the
Cargo hook regenerates it through Lean automatically. [inferred] This is a local
build record, not a signed attestation; Lean, its pinned toolchain and the build
machinery remain trusted.

[observed] `arm-d-image extract MANIFEST WORDS MACHO OUTPUT` also writes the exact
extracted raw extent. Put large raw outputs under a `raw/` directory or temporary storage.
Apple ld warns that the minimal object has no platform load command and assumes macOS;
this is expected for this intentionally two-command object.

[observed] The tests cover writer → system link → final-executable extraction with
both legacy dyld opcodes and chained fixups; every byte flipped in the object and each
linked fixture; truncations and malformed metadata; relocation and fixup rejection in
code/pool/padding; nonzero entry offsets; SHA-256 vectors; the actual test executable's
loaded extent and ABI call. Another test copies the stand-in into a private mapped page,
makes the page executable, checks it, and calls the very checked address. It then makes
that mapping writable and detects a flip at **each** of its 24 byte positions with the
production loaded checker. This avoids mutating signed executable text. No corrupted
image is executed. Tests with real exports also retain the independent stand-in tests.
The page-copy and exhaustive byte-flip tests always use the small stand-in fixture.
A separate generated 17,785-word (71,140-byte) fixture checks multi-page packaging,
both linker formats, and corruption at page boundaries and the final pool/padding.
The linked fixture's size check derives its expected extent from its manifest.

[observed] `test_check_literal.py`, also run by `cargo test`, rejects one-word
mutations at code/pool/padding boundaries and one-field metadata mutations in either
or both exports. Updating wordsSha256 to match corrupted words does not bypass it.
It also covers stale provenance, schema fields, missing/extra/duplicate fields,
types, truncation, and commented/duplicate Lean theorem declarations. Receipt
regressions change `S3.lean`, frozen-IR files and all three configuration files,
and cover source additions/deletions and every recorded hash.

## Lane B export and orchestrator procedure

[inferred] The JSON schema is the orchestrator's `laser-arm64-image-v1`. This lane
uses SHA-256 of **LE image bytes** for `wordsSha256`. The S3 frame contract is checked
as `frameBytes=25904, frameAlign=16`. The optional `codeBitmap` is supported as one
boolean per image word, with exactly `codeWords` true entries; absent means the code
prefix. Pool intervals cannot overlap fetchable words or each other.

[observed] B writes the text file `image/lexer-image.words` from `image.words`,
alongside `image/lexer-image.json`. Both serializers are unverified; agreement between
them alone cannot authenticate the files. The build's independent Python check binds
both files to the kernel-checked word and metadata literals. Do not derive the text
from the JSON. Its exact
format is below; numbers are decimal, words are eight-digit hex, pool lines retain
manifest order, and bitmap entries are `0`/`1` for every word. Blank lines and full-line
`#` comments are ignored. The size is the word count times four. Metadata duplication
lets the checker reject changes to the entry, code bitmap, pool offsets and frame
contract as well as changes to the words.

```text
laser-arm64-words-v1
entryOffset 0
codeWords 4
frameBytes 25904
frameAlign 16
codeBitmap 1 1 1 1 0 0
pool standin 16 5
words
0xaa0103e2
0xd2800000
0xd2800001
0xd65f03c0
0xefbeadde
0x00000042
```

[inferred] The numbers above describe only the packaging fixture. For the real data,
the literal modules supply kernel word/metadata equalities and axiom reports, and
the independent Python check authenticates the deployed files. These proof artifacts,
the repaired relation, coverage,
whole-lexer theorem and ABI theorem must be audited by the orchestrator; this crate
cannot infer them from the manifest's hash strings.

1. Consume B's independently exported literal and manifest; never regenerate either
   from the other. Place the real files at the default
   paths above, or set **both** `ARM_D_IMAGE` and `ARM_D_WORDS` to absolute paths.
   The build fails if one is missing, either file differs from the Lean literals,
   or a provenance hash is stale. When a
   default real export is absent or invalid there is no fallback. To force
   the packaging fixture explicitly, set `ARM_D_STANDIN=1` instead of either path.
2. Run both Cargo test commands and build release again. Inspect the object under
   Cargo's `target/{debug,release}/build/lexer_arm_d-*/out/lexer-image.o` with the SDK
   tools. Run `arm-d-image check` on the final `arm-d` executable using the **real**
   manifest and independent words paths. Run `arm-d --image-info` and preserve stderr.
3. Run `arm-d --goldens ladder/02-lexer/fixtures`. This invokes common `check_goldens`
   over the 23 public and 9 withheld test fixtures; these are separate from the sealed
   held-out corpus. The stand-in refuses this command.
4. Build the normal arm (b) and arm (c) with the bench's documented flags. Use
   [`same-spans.mjs`](../bench/same-spans.mjs) for span/refusal/consumption equality
   and [`compare-ladder.mjs`](../bench/compare-ladder.mjs) for spans and byte-for-byte
   projection against the ladder oracle. Both accept repeated `--input FILE`, which
   bypasses corpus discovery, including for test fixtures and `dev-accepted.cat`.
   Stop and report any mismatch; do not change the image or frozen IR to hide it.
5. Use the normal [`run.mjs`](../bench/run.mjs) timing procedure, labelled unofficial
   on shared Studio B. It rotates all three arms, retains d's full equality report
   as `audit_stderr` on each row, and rejects the stand-in. The orchestrator records
   official numbers on Studio A. Use **dev-accepted.cat**, never dev.cat, for timing.

```sh
node showcase/lexer/bench/same-spans.mjs \
  showcase/lexer/arm-b/target/release/lexer_arm_b \
  showcase/lexer/arm-d/target/release/arm-d \
  --input showcase/lexer/bench/raw/dev-accepted.cat
node showcase/lexer/bench/compare-ladder.mjs \
  showcase/lexer/arm-d/target/release/arm-d /path/to/ladder-exact_lexer \
  --input showcase/lexer/bench/raw/dev-accepted.cat
node showcase/lexer/bench/run.mjs \
  showcase/lexer/arm-b/target/release/lexer_arm_b \
  showcase/lexer/arm-c/target/release/arm-c-O3 \
  showcase/lexer/arm-d/target/release/arm-d \
  --input showcase/lexer/bench/raw/dev-accepted.cat \
  --rounds 9 --iters 100 --warmup 5 --unofficial \
  --out showcase/lexer/bench/raw/session3-studio-b-unofficial.jsonl
```

[observed] `compare.py` remains available for legacy local b/d comparisons; the shared
bench driver above is the session-3 timing path. The held-out corpus stays sealed until S5.

## Session 3 observations (2026-10-25 UTC)

[observed] The real default build passed all 15 packaging tests in debug and release.
An explicit stand-in build also passed 15/15. The real `arm-d` file and the loaded
extent in both binaries matched all 71,140 independent literal bytes, including pool
and padding. The release `arm-d` executable SHA-256 is
`1e9f22b99af918f865dbc6fff6d9d44f82b6aea638e115db97b0d84ae0a3b3dc`.
Source: the Cargo commands and `arm-d-image check`, `arm-d-image loaded`,
`arm-d --image-info` above, run in this worktree.

[observed] Differential tests found zero mismatches:

| Input | Counts | Comparisons |
| --- | --- | --- |
| 32 test goldens | 20 accepted, 12 refused; 379 tokens, 22 refusals; 1,686 bytes consumed | Common projected goldens; b/d spans; b and d vs ladder spans and byte-for-byte projection |
| `dev-accepted.cat` | 259,741 tokens, 0 refusals; 1,451,061 bytes consumed | b/c/d spans; b and d vs ladder spans and byte-for-byte projection |
| 310 individual dev files | 309 accepted, 1 refused | b/d spans; d vs ladder spans and byte-for-byte projection |

[observed] Sources: `same-spans.mjs` and `compare-ladder.mjs` runs over the listed
inputs, plus common `--spans` headers. Only `raw/dev/` and `dev-accepted.cat` were
copied from the existing local corpus; the corpus generator was not run. Neither
`dev.cat` nor the held-out corpus was read or executed. Bench CLI tests passed 6/6;
their held-out isolation case uses synthetic temporary files.

[observed] **Unofficial Studio B timing**, shared Apple M5 Ultra, 2026-10-25:
process starts 09:32:32–09:33:05 UTC, nine rotating rounds, 100 samples per process, five warmups,
normal common-harness calibration (batch 1 for all three arms). All 27 processes
reported 259,741 tokens, zero refusals and 1,451,061 consumed bytes, with zero failures.
The table uses the median of each arm's nine per-process medians.

| Arm | Median time (ms) | MB/s | d time / arm time |
| --- | ---: | ---: | ---: |
| b (default features) | 1.4096045 | 1,029.41 | 21.21 |
| c (`clang -O3`) | 2.7016250 | 537.11 | 11.07 |
| d (real image) | 29.9005830 | 48.53 | 1.00 |

[observed] Source: [`session3-studio-b-unofficial.jsonl`](../bench/raw/session3-studio-b-unofficial.jsonl)
and `session3-timing.stderr` in ignored `bench/raw/`. Every row says `official: false`;
each d row contains its exact executable/image digest and loaded/called addresses in
`audit_stderr`. Input SHA-256:
`eb0a89da0b4ae5c1847d8e9d2260e8cacfdbb8f00dab2a3fd031b54e087d470b`.
Official Studio A measurements and the whole-lexer correctness theorem remain outstanding.

[observed] Milestone timestamps from `date -u`, 2026-10-25:

| Milestone | UTC | Agent-minutes since previous milestone |
| --- | --- | ---: |
| Start | 09:28:00 | 0.00 |
| Real build checks pass | 09:29:17 | 1.28 |
| Test goldens pass | 09:29:17 | 0.00 |
| Dev equality | 09:30:00 | 0.72 |
| Bench wiring checked | 09:32:22 | 2.37 |
| Unofficial timing completion recorded | 09:34:10 | 1.80 |

[inferred] Agent-minutes here use elapsed wall time for this single active lane;
some checks overlapped. S3 A/B/D word-composition minutes contributed by this
packaging session: **0**. The final handoff records end time and total agent-minutes.
Interface requests: none. No new Lean proof obligations or `sorry` were introduced.
