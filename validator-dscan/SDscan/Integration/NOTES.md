# Direct-scan integration notes

[observed] Lane `sc-dscan-integ`, Studio B, started 2026-10-31 19:20:27Z.
Time box ends at 23:20:27Z (four hours), before the 23:30Z hard stop.
No agents, network, remote commands, clones, stash or commits.

[observed] Orientation (`llp-orient`): scope is the dscan artifact boundary,
S6 instantiation, CLI audit and arm-d selection. Foundation is empty; current
contains the Draft backend RFC. Governing context is
LLP 0002.003#31-the-theorem-and-its-trusted-base,
LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary,
LLP 0002.003.001#713-route-b-integration-s6-and-laser-audit-cover-every-proved-image
and LLP 0002.003.001#714-the-direct-scan-image-proved. The whole image,
canonical unconditional headline, standard axioms and source inventory must
remain bound. Bounded replay trusts imported objects. No proof module under
`Split/` or image constant is edited. Hand-off: none.

[observed] Template: 56c47652 and 301378d1, shape's four Integration modules,
shared route receipt support, source inventory and symlink rejection. The
`style` skill was read for the cross-file structure. Shared Context,
AuditSupport and Receipt changes require refreshed literal receipts and their
downstream audit hashes for inline, promote, clean, tune and shape, exactly as
301378d1 refreshed receipts after shared support changed. Other image receipts
are left alone. S6 adds dscan to its complete source/configuration inventory.

[observed] Binding: reconstructing stage1–4's chunk replacements
from unchanged `SDscan/ImageData.lean` over shape's tracked export yields all
6,105 words of `experiments/raw/dscan/dscan-all.words` and `.bin`. Those bytes
occur exactly once in the recorded executable at file offset `0x50df0`.
The binary SHA-256 matches the Studio A benchmark record:
`ce769a3df39b4ab008397a38db6435f2e49aa8d9210557a7514970e24075bd4c`.
LE image bytes SHA-256:
`15c204c800f6576163a778ee6902a94d9857d850d7bc14ca60d85416a43ef806`.
The tracked words text SHA-256 (16 words/line to respect the line cap):
`d891c87250477bb22114891d99986aac7de6462e9fe6161cf41ed6110da42ece`.
The canonical bitmap has 4,423 prefix words including zero holes; the
experimental manifest marked 4,406 nonzero code words. The complete bytes
are identical; metadata is taken from the proved constant.

[observed] Integration proof commands run inside validator-dscan or
validator-s6final, with LAKE_JOBS=1 and LEAN_NUM_THREADS=1, wrapped by
`python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/integ-*.log ...`.
Only one integration command tree invoking Lean runs at a time. The workspace
suite also invokes Lean inside its existing `semantics/` package (pinned to
the same 4.34.1). Its initial guard omission and final serial rerun are recorded
below.

[observed] Independent symbol binding uses the existing bounds-checked Rust
Mach-O extractor (including its relocation checks), with the proved manifest
and words as the expected extent. It reports file range `0x50df0..0x56d54`,
virtual/entry address `0x100050df0`, 24,420 equal bytes, the image SHA above.
Reproduce from the repository root while the original measured binary is
available locally (no benchmark execution):

```sh
python3 - <<'PY_BIND'
from pathlib import Path
root = Path.cwd()
raw = root / 'validator-dscan/raw'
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
rustc --edition 2021 -Awarnings validator-dscan/raw/integ-binding.rs -o validator-dscan/raw/integ-binding
validator-dscan/raw/integ-binding \
  showcase/lexer/arm-d/image/dscan/lexer-image.json \
  showcase/lexer/arm-d/image/dscan/lexer-image.words \
  showcase/lexer/arm-d/experiments/raw/dscan/bin/dscan-all
shasum -a 256 showcase/lexer/arm-d/experiments/raw/dscan/bin/dscan-all
```

[observed] The binary hash is pinned in
`showcase/lexer/bench/recorded/2026-10-30-studio-a-dscan.md`; its 36
`dscan-all` raw rows name that executable path.
`experiments/DSCAN.md` remains the historical measurement report from before
the proof. Integration changes neither that record nor its experiment files.

[observed] Real-index staging is blocked by the workspace sandbox:
`git add validator-dscan/SDscan/Integration showcase/lexer/arm-d/image/dscan`
failed to create `/Users/ccheever/projects/laser/.git/worktrees/sc-dscan-G/index.lock`
with `Operation not permitted`. The tracked-file gate will instead use an
isolated index and object directory under `validator-dscan/raw/integ-git/`,
initialized from the real index, as the historical DSCAN lane did. This
stages every changed/new file for that gate without changing the shared index.
The orchestrator must stage them in the real index before committing.

[observed] Preflight gate: `npm run check` with the isolated index passed in
6.34 s: 22/22 caps regressions, issues valid, 132 LLP documents and 10,565
references checked, zero errors/unchecked. Final checks will be recorded below.

[inferred] For a staging-capable orchestrator, ordinary `git add -A` followed
by `npm run check` is the equivalent real-index gate. In this sandbox the
exact isolated-index preparation, from the repository root, is:

```sh
integ_git="$PWD/validator-dscan/raw/integ-git"
mkdir -p "$integ_git/objects"
integ_real_index="$(git rev-parse --path-format=absolute --git-path index)"
integ_real_objects="$(git rev-parse --path-format=absolute --git-path objects)"
cp "$integ_real_index" "$integ_git/index"
export GIT_INDEX_FILE="$integ_git/index"
export GIT_OBJECT_DIRECTORY="$integ_git/objects"
export GIT_ALTERNATE_OBJECT_DIRECTORIES="$integ_real_objects"
# After creating the scratch Git wrapper documented below:
export PATH="$integ_git/bin:$PATH"
git add -A -- .
npm run check
```

[observed] `Split/Quote/NativeImages.lean` is an optional historical diagnostic
with experimental raw inputs; it is not in the default-target import closure.
The default targets cover 1,032 dscan modules. Their only image file read is
the tracked export in `ImageCheck`; the other proposal JSON files are tracked.
The protected `Split/` sources remain unchanged.

[observed] First full integration build passed in 3,654.6 s (60m54.6s),
peak 25.23 GB. Repairing the generated-file checks invalidated their existing
proof dependents; the default import closure was rebuilt serially. The literal
receipt and four bounded module replays passed in 39.3 s, peak 2.70 GB.
The first combined `laser audit dscan --refresh` passed in 528.5 s,
peak 6.25 GB, including S6 and source self-test.

[observed] Captured dscan audit: 0 admissions, 89,621 reachable declarations,
17,417 owned declarations, 7,848 Lean sources. The headline uses exactly
`propext`, `Classical.choice`, `Quot.sound`; the whole-word literal uses only
`propext`. Captured S6: 0 admissions, 108,896 reachable declarations,
11,170 owned declarations, 8,329 Lean sources. All 12 statements (generic
plus eleven images) are pinned; `dscan_source_refines` uses exactly the three
standard axioms. Source self-test: 23/23 round trips and 104/104 regressions.

[observed] An explicit LLP 7.13 reference was then added to the generated
literal's comment. Its theorem and all words are unchanged. The final refresh
below records this last source-byte change before handoff.

[observed] First guarded commands (working directory shown by each `cd`):

```sh
cd validator-dscan
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/integ-first-build.log lake build SDscan.Integration.Axioms
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/integ-literal-receipt.log lake exe dscan-receipt
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/integ-audit-refresh.log ../target/debug/laser audit dscan --refresh
cd ../validator-s6final
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/integ-update.log lake update
```

[observed] The original measured harness's retained `image-info-dscan-all.log`
names binary SHA-256 `ce769a3d…075bd4c`, the full image SHA-256 above,
24,420 bytes and entry offset 0; its loaded and called addresses are equal.
The current independent extractor check compares every file byte at that
symbol. The OS loader remains an external deployment assumption.

[observed] Clean-input check passed with the entire experimental `raw/dscan/`
directory and both validator-generated binaries temporarily absent:
`ImageCheck.lean` elaborated in 15.8 s (8.22 GB), `DecodeCheck.lean` in 6.4 s
(4.09 GB), and the default `lake build` passed in 141.3 s (5.03 GB).
All original experimental inputs were restored. This tests fresh source
elaboration and a default build without generated inputs, retaining the warm
cache of unrelated proofs; it is not a second cold rebuild of the whole stack.

[observed] The final refresh's first attempt stopped safely: `compiled receipt
sources changed; rebuild the receipt executable`. Lake cannot infer the
receipt macro's external source-file dependency from a comment-only edit to
Literal. The direct admission audit had passed. Only each route receipt
module's `.trace` was removed to force its compiled source-hash snapshot to be
rebuilt. No proof cache was removed, and no receipt/hash check was relaxed.

```sh
# From the repository root, before the final refresh loop:
python3 - <<'PY_TRACES'
from pathlib import Path
for name, owner in [('dscan', 'SDscan'), ('inline', 'SInline'),
                    ('promote', 'SPromote'), ('clean', 'SClean'),
                    ('tune', 'STune'), ('shape', 'SShape')]:
    Path(f'validator-{name}/.lake/build/lib/lean/{owner}/Integration/Receipt.trace').unlink(missing_ok=True)
PY_TRACES
```

[observed] Final receipt refreshes all passed: dscan 370.4 s, inline 390.5 s,
promote 388.6 s, clean 422.5 s, tune 436.9 s, shape 464.7 s (peaks
6.21–6.22 GB). The named native dscan release build passed in 35.1 s,
peak 2.70 GB. The shared support edits require refreshed literal/audit receipts
for inline, promote, clean, tune and shape. Their image exports and the first
five images' receipts were not changed.

[observed] The first workspace test run found one remaining stale assertion:
standalone S6 now prints 12 axiom reports, while the second count assertion
still expected 11. It was corrected to 12 for generic plus eleven images.
The suite invokes Lean from its existing `semantics/` package; the initial
run was not wrapped by the lane guard. The final run repeats the entire
workspace under the guard with `RUST_TEST_THREADS=1`, `LAKE_JOBS=1` and
`LEAN_NUM_THREADS=1`, so these subprocesses are serial too. An edit command
initially used a repository-relative path from validator-dscan and failed;
the already-started guarded run therefore used the old test binary. The
corrected assertion is compiled and checked in the final rerun below.

[observed] Final slow checks, completed 2026-10-31 21:32:38Z:

| Check | Result |
|---|---|
| Guarded, serial `cargo test --workspace` | 923 passed, 0 failed, 3 ignored; 230.6 s; peak 7.72 GB |
| Python literal regressions | 66/66 passed; 245.291 s |
| `laser audit dscan` | exit 0; 6,105 words / 24,420 bytes; 0 admissions in image and S6 audits |
| `laser audit s6` | exit 0; generic plus eleven instantiations; 0 admissions |
| `ARM_D_IMAGE=dscan` release build | exit 0; 35.1 s; peak 2.70 GB |
| New native file/loaded image equality | full 24,420 bytes equal; loaded address equals called address; entry offset 0 |
| New native public goldens | 32/32 projected goldens passed |
| `git diff --check`, rustfmt check, touched-file line cap | passed; every touched/new file at or below 1,500 lines |

[observed] Exact final commands (guard logs are package-relative; `cargo`
finds the repository workspace from validator-dscan):

```sh
# From the repository root:
python3 -I showcase/lexer/arm-d/test_check_literal.py
./target/debug/laser audit dscan
./target/debug/laser audit s6
showcase/lexer/arm-d/target/release/arm-d --image-info
showcase/lexer/arm-d/target/release/arm-d --goldens ladder/02-lexer/fixtures

cd validator-dscan
RUST_TEST_THREADS=1 CARGO_NET_OFFLINE=true LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/integ-workspace-tests-verified.log cargo test --workspace
ARM_D_IMAGE=dscan CARGO_NET_OFFLINE=true RUSTFLAGS='-C target-cpu=native' LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/integ-armd-build.log cargo build --release --manifest-path ../showcase/lexer/arm-d/Cargo.toml
for image in dscan inline promote clean tune shape; do
  LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py "raw/integ-refresh-$image.log" ../target/debug/laser audit "$image" --refresh --human
done
```

[observed] The clean-input commands, run inside validator-dscan while the
original experimental raw directory and both generated binaries were absent:

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/integ-no-raw-imagecheck.log lake env lean -M 30000 SDscan/ImageCheck.lean
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/integ-no-raw-decodecheck.log lake env lean -M 30000 SDscan/DecodeCheck.lean
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/integ-no-raw-default-build.log lake build
```

[observed] Both ImageCheck pins report only `propext`, `Quot.sound`.
DecodeCheck.checked reports `propext`, `Quot.sound`; covered reports only
`propext`. None reaches sorryAx. The final whole-image literal reports only
`propext`; the headline and S6 instantiation report the standard three axioms.
Final dscan receipt captured 20:44:50Z, shared S6 receipt 21:23:03Z.

[observed] Final SHA-256 chain (all 6,105 words, including pool and padding):

| Stage | SHA-256 |
|---|---|
| Proved `SDscan.dscanImage` as LE bytes, pinned by ImageCheck and `dscanImage_words_literal` | `15c204c800f6576163a778ee6902a94d9857d850d7bc14ca60d85416a43ef806` |
| Tracked `image/dscan/lexer-image.words` exact UTF-8 bytes | `d891c87250477bb22114891d99986aac7de6462e9fe6161cf41ed6110da42ece` |
| That export decoded to 24,420 LE bytes | `15c204c800f6576163a778ee6902a94d9857d850d7bc14ca60d85416a43ef806` |
| Full symbol-backed extent in the measured binary, `0x50df0..0x56d54` | `15c204c800f6576163a778ee6902a94d9857d850d7bc14ca60d85416a43ef806` |
| Original measured `dscan/bin/dscan-all` executable | `ce769a3df39b4ab008397a38db6435f2e49aa8d9210557a7514970e24075bd4c` |

[observed] The final literal receipt SHA-256 is
`ac2ad397a5354dbaa78d2430886c81048022585c59e4fc079f023747f57ca20a`;
the dscan audit receipt is
`a0bddb6368e68fc2158f23c7733381d75174f05a529712127e3a2c78ac4e0a49`;
the shared S6 receipt is
`9f788bbdf56a4870eaee833f082162990f2eb10bce29d8e2907fa64c50e4a4b5`.
The newly built native harness has a different executable hash
(`7dce78dfd33f5f8f2f26089172d22ab34f7b735410b7207aa38ff77e63eccca8`)
and the same proved image bytes. Only equality and public goldens were run;
there was no new benchmark or timing session.

[observed] The first five images' literal/audit receipts are byte-identical
to HEAD. For inline/promote/clean/tune/shape, exactly three source hashes
changed in each literal receipt: shared `Integration/Context.lean`,
`AuditSupport.lean` and `Receipt.lean`. Each corresponding audit receipt
changed only `literalReceiptSha256` and `capturedUtc`; all theorem, axiom and
admission/count fields are unchanged. Every older route image export is
byte-identical to HEAD. All protected Split modules and image constants are
unchanged. No commit was made; real-index staging remains for the orchestrator.

[observed] Provisional gate output: `npm run check` reported success with all new and
changed files `git add`ed in the isolated index. It passed 22/22 caps
regressions, issue formatting and 132 LLP documents / 10,755 references,
0 errors and 0 unchecked, in 9.73 s. `git diff --cached --check` also passed
for that complete staged tree. The staging environment and exact gate
command are above. The real index remains sandbox-blocked; the orchestrator
must stage the files in the real index before committing.

[observed] All implementation and slow verification work is complete.
Verification reached 2026-10-31 21:36:10Z; elapsed lane time
2h 15m 43s from the initial clock check.
HEAD remains b96be6aee10b737f57bf5116749d1e4d3547adce. No repository commit, spawned agent, clone,
network/remote command, stash or new timing session was used.

[observed] Final staging check found that the caps regression fixtures inherit
GIT_INDEX_FILE/GIT_OBJECT_DIRECTORY and replace the isolated index while
creating their own temporary repositories. The provisional gate output above
was therefore insufficient for final issue-inventory validation, although its
initial budget phase saw the complete staged source set. The real index and
HEAD were untouched. A scratch-only Git wrapper now clears these three Git
environment variables for calls outside this checkout, so regression fixtures
use their own normal indexes. Root calls retain the isolated index. No gate
or repository script was changed; the wrapper lives under ignored raw/ only.
The complete staged path set is checked before and after the final gate.

[observed] Reproduce the wrapper before running the isolated-index preparation
above (from the repository root):

```sh
python3 - <<'PY_GIT_WRAPPER'
from pathlib import Path
wrapper = Path('validator-dscan/raw/integ-git/bin/git')
wrapper.parent.mkdir(parents=True, exist_ok=True)
wrapper.write_text('''#!/usr/bin/env python3
import os, sys
from pathlib import Path
root = Path(__file__).resolve().parents[4]
cwd = Path.cwd().resolve()
env = os.environ.copy()
if cwd != root and root not in cwd.parents:
    for name in ('GIT_INDEX_FILE', 'GIT_OBJECT_DIRECTORY', 'GIT_ALTERNATE_OBJECT_DIRECTORIES'):
        env.pop(name, None)
os.execve('/usr/bin/git', ['/usr/bin/git', *sys.argv[1:]], env)
''')
wrapper.chmod(0o755)
PY_GIT_WRAPPER
```

[observed] Authoritative final gate: `npm run check` with the scratch Git
wrapper passed in 8.66 s; 22/22 caps regressions, issue format and all LLP
references/metadata passed. The isolated staged change set remained exactly
41 paths before and after the gate, with all 38 tracked issue files retained.
`git diff --cached --check` passed on that complete tree. HEAD remains b96be6ae.
The final notes update is staged and checked once more before handoff.

[observed] Closing verification at 2026-10-31 21:40:16Z:
elapsed lane time 2h 19m 49s.
All implementation, binding, clean-input, native, workspace and audit checks
are closed. Only real-index staging is blocked by the workspace sandbox and
remains for the committing orchestrator.
