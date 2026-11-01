# Laid-out dscan integration notes

<!-- @ref LLP 0002.003.001#718-the-laid-out-dscan-image-proved — close the S6, exported-image and measured-binary boundary. -->

[observed] Lane sc-layout-integ started 2026-11-01 18:47:56 UTC at
7a7c9a2834c524b546b4f1e9ae11b7f4b59089b3. Hard stop: 22:47 UTC.
Working alone, offline, without commits or stash. Read the requested
§§7.13–7.18, aec3630c template, SliceG binding, audit/deployment docs and
LAYOUT3 v2. Applied llp-orient and style; foundation is empty, governing
context is LLP 0002.003.001 §§7.13–7.18 and LLP 0002.003 §3.1/§3.3.
Hand-off: none. No existing Layout proof module outside Integration is edited.

[observed] Initial binary check: all 5,948 SliceG words equal the historical
v2 export and the measured executable's symbol extent, including all pool
and padding. The executable hash is the recorded 6ec55c74…c62bf8. No new
benchmark is run. Exact binding and final checks follow below.

[inferred] Reuse the dscan integration file boundaries. A small Image module
names the original Candidate.image expression for the existing literal API;
StatementPins checks the alias value structurally against the exact literal
words/map pair and pins both original proved statements. The word theorem
reduces SliceG's existing chunked word constant; it does not re-run check.


[observed] First guarded integration build: exit 0, 167.0 s, peak 5.10 GB.
`layoutImage_words_literal` uses only `propext`; both original headline
statements use exactly `propext`, `Classical.choice`, `Quot.sound`.
The audit found 0 admissions, 94,297 reachable declarations, 5,008 owned
Dscan-layout declarations and 8,066 Lean sources, with no project overrides.

[observed] The real-index `git add` fails with `Operation not permitted`
creating `/Users/ccheever/projects/laser/.git/worktrees/sc-layout-integ/index.lock`.
The template's isolated index/object method under `validator-layout/raw/integ-git/`
is used for the tracked-file gate. A scratch Git wrapper clears isolated Git
environment variables outside this checkout, so regression-test repositories
keep their own indexes. The orchestrator must perform real-index staging.
No repository Git configuration, real index or HEAD is changed.

[observed] SHA-256 chain, independently confirmed with the existing Rust
Mach-O extractor (including symbol/section and relocation checks):

| Boundary | SHA-256 |
|---|---|
| Proved SliceG constant / complete literal as 23,792 LE bytes | `90dbcda6de4ebf31b495964b1a0d35b2648b004b6da03bbf8305309ed2c3783b` |
| `image/layout/lexer-image.words` exact UTF-8 bytes | `1f16f03bffc66c142300b1e9a8188cef184c94871cd3141fd47d2807b1e1ce9e` |
| Export decoded to 5,948 words / 23,792 LE bytes | `90dbcda6de4ebf31b495964b1a0d35b2648b004b6da03bbf8305309ed2c3783b` |
| Measured binary's full `_laser_lex_spans_d` extent, file `0x50df0..0x56ae0` | `90dbcda6de4ebf31b495964b1a0d35b2648b004b6da03bbf8305309ed2c3783b` |
| Measured v2 `experiments/raw/layout3/bin/dscan-layout2` executable | `6ec55c74d0f9c6bacefd40eb0e111a1354f8956a04053ad8fbe97190d4c62bf8` |

[observed] The entry virtual address is `0x100050df0`, entry offset 0.
Every word agrees, including the 1,682-word suffix. SliceG's existing
ByteBinding.py also passes unchanged. The words export is byte-identical to
the historical v2 handoff, whose files stay unchanged. The JSON serializer
reads the tracked SliceG word chunks independently of the text export.


[observed] Import inspection (nothing moved): the five new Integration
modules plus `S6Final.Axioms` resolve 7,990 local modules, with zero missing
local imports. Every new module imports tracked source only and introduces
zero file reads or `raw/` paths. In particular, neither the measured executable
nor any `experiments/raw/layout3/` artifact is a compilation input. Details
are in ignored `raw/integ-imports.json`.

[observed] The inherited route-(b) closure still has 19 raw-data readers,
including `SShape.Image` and the promotion/cleanup proposals; this is the
existing §7.15 prerequisite, not a new layout dependency. Their inputs are
reproducible entirely from tracked producers by
`showcase/lexer/regenerate-route-b.sh`, with original `inputs.sha256` pins.
A fresh checkout starts without those ignored files and runs that script
before building the packages. No copied experimental raw evidence is needed.
A literal claim that the whole inherited closure builds without generating
any raw files would be false; no such claim is made here.

[observed] Shared support changes require refreshing exactly six existing
route literal/audit receipt pairs: inline, promote, clean, tune, shape and
dscan. Context adds layout to the cumulative roots; LiteralPins supports a
nested namespace path; AuditSupport checks an expression-valued image and
owns `Layout.Dscan` by module prefix; Receipt replays the original Proved
module. The first five images' receipts and all older image exports remain
unchanged. The shared S6 receipt adds the twelfth image and its sources.

[observed] Reproduce the independent symbol/section binding from the repository
root while the original measured executable is available locally:

```sh
python3 - <<'PY_BIND'
from pathlib import Path
root = Path.cwd()
raw = root / 'validator-layout/raw'
raw.mkdir(exist_ok=True)
modules = ['digest', 'json', 'manifest', 'extractor']
source = '\n'.join(f'#[path = "{root}/showcase/lexer/arm-d/src/{m}.rs"] mod {m};' for m in modules)
source += r'''
fn main() {
    let a: Vec<_> = std::env::args().collect();
    let m = manifest::Manifest::parse(&std::fs::read_to_string(&a[1]).unwrap()).unwrap();
    let w = m.check_literal(&std::fs::read_to_string(&a[2]).unwrap()).unwrap();
    let b = std::fs::read(&a[3]).unwrap();
    let e = extractor::extract(&b, &m, &w).unwrap();
    assert_eq!(e.bytes, w);
    println!("full image: file={:#x}..{:#x} entry={:#x} bytes={} sha256={}",
        e.file_range.start, e.file_range.end, e.entry_address,
        e.bytes.len(), digest::sha256(&e.bytes));
}
'''
(raw / 'integ-binding.rs').write_text(source)
PY_BIND
rustc --edition 2021 -Awarnings validator-layout/raw/integ-binding.rs -o validator-layout/raw/integ-binding
validator-layout/raw/integ-binding \
  showcase/lexer/arm-d/image/layout/lexer-image.json \
  showcase/lexer/arm-d/image/layout/lexer-image.words \
  showcase/lexer/arm-d/experiments/raw/layout3/bin/dscan-layout2
shasum -a 256 showcase/lexer/arm-d/experiments/raw/layout3/bin/dscan-layout2
python3 validator-layout/Layout/Dscan/SliceG/ByteBinding.py
```


[observed] The complete first `laser audit layout --refresh --human` passed
at 19:07 UTC: 546.7 s, peak 6.32 GB. The receipt pins the original
`(Candidate.mk SliceG.words SliceG.map).image.toArtifact` statement and also
records `Layout.Dscan.headline`'s three standard axioms. Its four bounded
replays passed (Proved, Literal, StatementPins, Axioms); imported proof
objects retain the template's bounded-replay trust limitation.

[observed] S6 now has 13 exact statements (generic plus twelve images),
0 admissions, 113,570 reachable declarations, 11,171 owned declarations,
8,547 Lean sources and no project overrides. `layout_source_refines` uses
exactly the standard three axioms. Its independent self-test passed 23/23
source round trips and 104/104 normalization/mutation regressions.
The mandatory default `./target/debug/laser audit layout` and
`./target/debug/laser audit s6` both returned successful audit records;
logs are `raw/integ-audit-{layout,s6}-final.log`.

[observed] Exact initial proof/receipt commands, each from validator-layout
(the S6 update runs from validator-s6final):

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/integ-first-build.log lake build Layout.Dscan.Integration.Axioms
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/integ-layout-receipt.log lake --offline exe layout-receipt
CARGO_NET_OFFLINE=true LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/integ-layout-refresh.log ../target/debug/laser audit layout --refresh --human
# In validator-s6final, before the receipt command:
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/integ-s6-update.log lake --offline update
```

[observed] The literal/receipt command passed in 183.4 s, peak 5.10 GB.
Python literal check passed: 5,948 words, 23,792 bytes. Rustfmt passes for
touched Rust files and `git diff --check` passes. The optional workspace-wide
rustfmt check reports pre-existing formatting differences in unrelated files;
no unrelated file is reformatted. Python AST parsing passes; `py_compile`
was replaced by that read-only check because the host's configured bytecode
cache lies outside the writable sandbox.


[observed] Inline's full refresh passed in 377.2 s, peak 6.30 GB.
Its literal receipt changes only the four shared Integration file hashes.
Its audit receipt changes only the literal-receipt digest, capture time and
owned-declaration count 6,309 → 6,310 (the new `pinHeadlineExpr` helper).
The theorem, axiom/admission/reachable/source counts and image export are
unchanged. Later route receipt diffs are checked after the serial refresh.


[observed] Preservation check passes for all six refreshed image receipts.
Each literal receipt changes exactly the four shared Integration source hashes;
source-root lists, key sets and every other hash are unchanged. Each audit
receipt changes only its literal-receipt digest and capture time, plus inline's
single additional owned helper declaration. Every older image export, the
first five receipt pairs, existing Layout proof modules, all validator-dscan
sources and the historical handoff payloads are byte-identical to HEAD.
Every delivered file remains at or below 1,500 lines.

[observed] A compatibility precheck found two **copied ignored diagnostic**
files, `experiments/raw/layout3/v2/CheckV1.lean` and `CheckV2.lean`, outside
the older V2 receipts. Those older inventories still use a directory walk,
so they saw these scratch files even though route/S6 inventories exclude them.
Neither file is imported (the earlier import inspection moved nothing).
Following LAYOUT3's existing `Check.source.txt` convention, the copied
probes were preserved byte-for-byte as `CheckV1.source.txt` and
`CheckV2.source.txt`. No generated proof input or measured binary moved.
Their SHA-256s are respectively
`3644df6173e9fdbcda44d8415ae9de7909d674464c31a33ce1ff57e0b6de2182` and
`9d3ea8a801b80fe6c1d3f9554df7d2ab354524d3b42d8d35364cfacdebe39d1e`.
Both unchanged `s4v2` and `s4lite` literal receipts then pass. The first five
receipts were not refreshed. The rename record is ignored
`raw/integ-scratch-diagnostics.json`; this is scratch cleanup, not a raw-input
clean-build experiment or a source change.


[observed] All six collateral refreshes passed. Elapsed seconds / peak GB:
inline 377.2 / 6.30; promote 390.1 / 6.30; clean 426.4 / 6.30;
tune 441.3 / 6.31; shape 468.8 / 6.30; dscan 514.2 / 6.30.
Each used the existing full refresh method, including bounded image replay,
S6 elaboration/admission audit and the independent source self-test.
The source inventory and all 13 S6 statements remain unchanged across these
checks; only the S6 capture timestamp advances. The repeated preservation
check passes after the full sequence.

[observed] Full Python literal regressions passed **66/66** in **275.408 s**
(exit 0), including the new layout word/metadata mutations, nested namespace
path, all layout proof/configuration roots, additions/deletions, symlink
rejection and pool/zero-gap corruption. Exact command from the repo root:

```sh
python3 -I showcase/lexer/arm-d/test_check_literal.py > validator-layout/raw/integ-python-literal-tests.log 2>&1
```

[observed] Exact collateral refresh commands, from validator-layout:

```sh
export CARGO_NET_OFFLINE=true LAKE_JOBS=1 LEAN_NUM_THREADS=1
for image in inline promote clean tune shape dscan; do
  python3 ~/projects/laser-lanes/_orch/lean-guard.py "raw/integ-refresh-$image.log" ../target/debug/laser audit "$image" --refresh --human
done
```


[observed] The mandatory **`cargo test --workspace` passed: 923 passed,
0 failed, 3 ignored**, across 22 reported suites. Guard result: exit 0,
231.8 s, peak 7.71 GB. In particular, `all_twelve_selections_and_s6_instantiations_are_available`,
`rejects_stale_receipts_and_nonstandard_axioms` (including the layout alias
and missing universal-report mutations) and `selected_audits_run_against_current_tree`
all pass. Exact command, from validator-layout:

```sh
RUST_TEST_THREADS=1 CARGO_NET_OFFLINE=true LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/integ-workspace-tests.log cargo test --workspace
```

[observed] After all receipt refreshes, both mandatory default audits pass
again (exit 0) against the final tree. Exact commands, from the repo root:

```sh
./target/debug/laser audit layout > validator-layout/raw/integ-audit-layout-final.log
./target/debug/laser audit s6 > validator-layout/raw/integ-audit-s6-final.log
```


[observed] The mandatory **`ARM_D_IMAGE=layout` native build passed**:
exit 0, 38.8 s, peak 2.74 GB. The new native harness passes full file/loaded
image equality (all 23,792 bytes), reports loaded address equal to called
address, entry offset 0, `standin=false`, and passes **32/32 projected goldens**.
Its executable SHA-256 is
`5b0ea596973904f0a52587153fa049906368380027efd11378bf5b07b665a4b5`;
its image SHA-256 is the same proved `90dbcda6…c3783b`. This is a new
verification build, distinct from the previously measured `6ec55c74…c62bf8`
executable. No timing or benchmark session was run.

[observed] Exact native commands (first from validator-layout, then the
remaining commands from the repository root):

```sh
ARM_D_IMAGE=layout CARGO_NET_OFFLINE=true RUSTFLAGS='-C target-cpu=native' LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/integ-armd-build.log cargo build --release --manifest-path ../showcase/lexer/arm-d/Cargo.toml
# From the repository root:
showcase/lexer/arm-d/target/release/arm-d --image-info > validator-layout/raw/integ-native-image-info.log 2>&1
showcase/lexer/arm-d/target/release/arm-d --goldens ladder/02-lexer/fixtures > validator-layout/raw/integ-native-goldens.log 2>&1
```

[observed] The complete isolated staged set has **47 paths**, including all
11 new files. `git diff --cached --check` passes. The gate's Git wrapper
keeps test-fixture repositories on their own indexes; the path inventory is
compared before and after the gate. Exact staging/gate commands, from root:

```sh
source validator-layout/raw/integ-git/env.sh
git add -A -- .
git diff --cached --check
git diff --cached --name-only > validator-layout/raw/integ-staged-before.txt
npm run check > validator-layout/raw/integ-npm-check.log 2>&1
git diff --cached --name-only > validator-layout/raw/integ-staged-after.txt
cmp validator-layout/raw/integ-staged-before.txt validator-layout/raw/integ-staged-after.txt
```


[observed] **Repository gate passed** with every changed/new file added to
that isolated index: **22/22 caps regressions**, issue formatting, **132 LLP
documents / 10,830 references / 15,191 files**, zero errors and zero unchecked
references, **10.73 s**. The staged path list is exactly 47 paths before and
after the gate; all tracked issue files remain present. Staged whitespace
checks pass. A final rerun follows this notes update.

[inferred] To reconstruct the scratch Git environment before the staging
commands above, copy the real index into writable scratch storage and use a
root-scoped Git wrapper (the actual run prepared the same data with Python):

```sh
integ_git="$PWD/validator-layout/raw/integ-git"
mkdir -p "$integ_git/objects" "$integ_git/bin"
integ_real_index="$(git rev-parse --path-format=absolute --git-path index)"
integ_real_objects="$(git rev-parse --path-format=absolute --git-path objects)"
cp "$integ_real_index" "$integ_git/index"
cat > "$integ_git/bin/git" <<'PY_GIT'
#!/usr/bin/env python3
import os, sys
from pathlib import Path
root = Path(__file__).resolve().parents[4]
cwd = Path.cwd().resolve()
env = os.environ.copy()
if cwd != root and root not in cwd.parents:
    for name in ('GIT_INDEX_FILE', 'GIT_OBJECT_DIRECTORY', 'GIT_ALTERNATE_OBJECT_DIRECTORIES'):
        env.pop(name, None)
os.execve('/usr/bin/git', ['/usr/bin/git', *sys.argv[1:]], env)
PY_GIT
chmod +x "$integ_git/bin/git"
export GIT_INDEX_FILE="$integ_git/index"
export GIT_OBJECT_DIRECTORY="$integ_git/objects"
export GIT_ALTERNATE_OBJECT_DIRECTORIES="$integ_real_objects"
export PATH="$integ_git/bin:$PATH"
```

[observed] Final receipt SHA-256s:

| Receipt | SHA-256 |
|---|---|
| layout literal | `e0f652d09c998a21e6f306631b60b22c5372acf8749ebb74ad1a7521c8a5a3ae` |
| layout audit | `91073f012da40e4dfa376b5991ce620935ea67d13c16ee458b19ebc0a489cab0` |
| shared S6 audit | `e86a6ba04518f21654e02771a981170eec9909e79128345bcab1c1dbc3e5000f` |

[observed] Implementation, measured-binary binding, import inspection,
standard-axiom/admission audits, all six collateral refreshes, workspace and
literal regressions, native build/equality/goldens and repository gate are
closed. New modules introduce no raw inputs; fresh builds retain the existing
tracked route-input regeneration prerequisite explained above. Real-index
staging remains for the orchestrator because the sandbox prevents it here.
No commit, agent, clone, network/remote command, stash or new timing session
was used. HEAD remains 7a7c9a2834c524b546b4f1e9ae11b7f4b59089b3.

[observed] Handoff recorded 2026-11-01 19:59:53Z; elapsed to this point
**4317.1 s = 1.1992 lane-hours**.
The final gate rerun is recorded in `raw/integ-npm-check-final.log`.
