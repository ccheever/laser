# Arm (d): image packaging and deployment checks

[observed] This crate currently defaults to the **stand-in, which is not the lexer
and has no Lean theorem**. It returns `ntok=0, nref=0, consumed=n`. Its four hand-assembled
instructions, five pool bytes, and three padding bytes live in
[`image/standin/`](image/standin/). `generate.py` reproducibly writes the small JSON
manifest and independent words fixture. No real export or theorem is claimed here.

[inferred] Lane E implements [LOWERING §7](../../LOWERING.md#7-encoder-mach-o-writer-words-check-and-audit)
and [LLP 0002.003 §3.3](../../../llp/0002.003-validated-native-backend.rfc.md#33-the-proved-boundary-and-the-timed-boundary).
It adds no gate or shared-harness changes. The only Rust dependency is the repository's
`lexer_common` path crate; the standalone Cargo crate has an empty `[workspace]`.

## Trust argument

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

[inferred] The writer, assembler, compiler and linker remain untrusted producers.
Acceptance depends on independent export provenance, full file equality and full loaded
equality, rather than a matching hash or a checked first instruction. Reports on stderr
bind the executable SHA-256, image SHA-256, loaded/called addresses, offsets and manifest
provenance hashes. The OS/dyld loader, mapped memory and the absence of subsequent text
mutation remain trusted; a pre-call check cannot prove them. Neither this Rust reader nor
the harness is kernel verified. A matching file alone does not authenticate the Lean
literal, the exporter, the theorem or its hypotheses. Hashes identify reports only.

## Commands (from the repository root, on this machine)

```sh
python3 showcase/lexer/arm-d/image/standin/generate.py
cargo test --manifest-path showcase/lexer/arm-d/Cargo.toml
cargo test --release --manifest-path showcase/lexer/arm-d/Cargo.toml
cargo build --release --manifest-path showcase/lexer/arm-d/Cargo.toml

showcase/lexer/arm-d/target/release/arm-d-image write \
  showcase/lexer/arm-d/image/standin/lexer-image.json /tmp/arm-d-standin.o
otool -l /tmp/arm-d-standin.o
nm -n /tmp/arm-d-standin.o
xcrun llvm-objdump --macho --disassemble --full-contents /tmp/arm-d-standin.o

showcase/lexer/arm-d/target/release/arm-d-image check \
  showcase/lexer/arm-d/image/standin/lexer-image.json \
  showcase/lexer/arm-d/image/standin/lexer-image.words \
  showcase/lexer/arm-d/target/release/arm-d
showcase/lexer/arm-d/target/release/arm-d-image loaded
showcase/lexer/arm-d/target/release/arm-d --image-info
showcase/lexer/arm-d/target/release/arm-d --spans ladder/02-lexer/bench/input_small.exact
```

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

## Lane B export and orchestrator procedure

[inferred] The JSON schema is the orchestrator's `laser-arm64-image-v1`. This lane
uses SHA-256 of **LE image bytes** for `wordsSha256`. The S3 frame contract is checked
as `frameBytes=25904, frameAlign=16`. The optional `codeBitmap` is supported as one
boolean per image word, with exactly `codeWords` true entries; absent means the code
prefix. Pool intervals cannot overlap fetchable words or each other.

[inferred] **Additional lane-E integration choice:** B writes the independent small
text file `image/lexer-image.words` directly from its kernel-checked Lean literal,
alongside `image/lexer-image.json`. Do not derive that text from the JSON. Its exact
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

[inferred] The numbers above describe only the packaging fixture. B substitutes the
real data and supplies its Lean `decide`/`#eval` export-equals-literal check, kernel word
equality and axiom report. These proof artifacts, the repaired relation, coverage,
whole-lexer theorem and ABI theorem must be audited by the orchestrator; this crate
cannot infer them from the manifest's hash strings.

1. Export and check B's literal and both files. Place the real files at the default
   paths above, or set **both** `ARM_D_IMAGE` and `ARM_D_WORDS` to absolute paths.
   The build fails if one is missing or the independent export disagrees. When a
   default real manifest exists there is no fallback on parse/check failure. To force
   the packaging fixture explicitly, set `ARM_D_STANDIN=1` instead of either path.
2. Run both Cargo test commands and build release again. Inspect the object under
   Cargo's `target/{debug,release}/build/lexer_arm_d-*/out/lexer-image.o` with the SDK
   tools. Run `arm-d-image check` on the final `arm-d` executable using the **real**
   manifest and independent words paths. Run `arm-d --image-info` and preserve stderr.
3. Run `arm-d --goldens ladder/02-lexer/fixtures`. This invokes common `check_goldens`
   over public and withheld projections; the stand-in refuses this command.
4. Build the normal arm (b), then compare real dev files and obtain a **local unofficial**
   ratio with the runner below. It checks goldens and both `--spans` and `--project`
   equality on every dev file before timing. It interleaves b/d, reverses order each
   round, reports consumed bytes, raw samples, median ratios and executable/input
   digests, and rejects the stand-in. `throughput_d_over_b = b_ns/d_ns`; greater than
   one means d is faster. Shared-machine numbers are not official Studio A evidence.

```sh
cargo build --release --manifest-path showcase/lexer/arm-b/Cargo.toml
python3 showcase/lexer/arm-d/compare.py \
  --dev /absolute/path/to/held-out.exact --dev /absolute/path/to/another.exact \
  --iters 15 --warmup 5 --rounds 3
```

[inferred] Use `--equality-only` to skip timing, and `--arm-b`, `--arm-d` or
`--fixtures` to select existing local artifacts. The runner has no remote execution or
build step. The orchestrator owns official measurements and shared benchmark integration.
