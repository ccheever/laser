# Frozen line index

[Design, limits and disposition](../../../llp/0049.019-frozen-line.research.md).
Development only. Elm is K, Rain is optimized Rust with a safe algorithm,
Gale is independently tuned Rust with unsafe NEON, Gold is agent-written
Arm64. The entries are locked. Use scratch copies to rebuild. The
individual authors' README files describe local development measurements.
Only `mainrun` compares all four on the same driver.

## Reproduce

Darwin arm64, Apple M5 Ultra, Homebrew LLVM 22.1.8, Rust 1.97.0,
Python 3.9 or newer and the project's pinned Lean toolchain.
Keep the experiment from this revision and a separate compiler tree
at `ac21e0854f9feb457deae375cf80ac8d962495fd`. Set `KIT` to that tree.
Run from the experiment repository root. The exact executable hashes
in `freeze.txt` identify the original run. Different build roots
and local toolchains may change them. No frozen binary is distributed.

```sh
set -eu
export PATH=/opt/homebrew/opt/llvm@22/bin:/opt/homebrew/opt/lld@22/bin:$PATH
f="$PWD/examples/crossing/line"
t=$(mktemp -d)
mkdir "$t/freeze"
export CARGO_TARGET_DIR="$t/target"
d="$CARGO_TARGET_DIR/debug"
(cd "$KIT" && cargo build --offline -p laser-cli -p laser-pilot -p laser-ir -p laser-syntax)
(cd "$KIT/lean/LaserCheck" && lake build)
cp "$d/laser" "$KIT/lean/LaserCheck/.lake/build/bin/laser-lean-check" "$t/freeze/"
export LASER_LEAN_CHECK="$t/freeze/laser-lean-check"
cp -R "$f/elm" "$f/rain" "$f/gold" "$t/"
(cd "$f" && shasum -a 256 -c driver.lock)
(cd "$t/elm" && ./build.sh && ./test.sh && ./compare.sh && ./controls.sh)
(cd "$t/rain" && ./test.sh)
(cd "$t/gold" && clang -c asm.S -o asm.o && shasum -a 256 -c SHA256SUMS && ./verify.sh check)
rustc -O --edition=2024 "$f/pilot.rs" -L dependency="$d/deps" \
  --extern laser_ir="$d/liblaser_ir.rlib" --extern laser_pilot="$d/liblaser_pilot.rlib" -o "$t/pilot"
"$t/pilot" "$t/elm/elm.lsrk"
python3 -B "$f/measure_line.py" "$t/smoke" build
python3 -B "$f/measure_line.py" "$t/mainrun" build "$t/elm/native/lib.a" "$t/rain/rust.o" "$t/gold/asm.o"
for exe in first0 first1 first2 first3 last0 last1 last2 last3
do
  (cd "$t/elm" && ./build.sh "$exe" --require-linked-entries "$t/mainrun/$exe" &&
    cmp native/lib.a "$exe/lib.a")
done
```

`check.c` has an independent logical model and verifies every control
before timing. Defining `WRONG` while compiling `smoke.c` changes the
tie rule and should fail in `query`. The linked checks compare address
tables using dyld fixups and compare the words in the disassembly to
the text bytes. The compiler independently requires both K entries.
See `mainrun/build.json` for input and output hashes. Unlinked driver
objects, caches, temporary executables, full exploratory trees and
machine-specific absolute paths are omitted. Text logs and author
CSVs have normalized line endings. The driver's five locked files
and the candidate sources retain their original bytes.

Replay the saved paired data with no build or timing. Each aggregate
gives ordered pairs of fits and, for integrated operation, eight hits.
`repeat` calls Elm again and `extra` charges 25% more repetitions to
the same denominator. These two controls share both code addresses.
The stop counters reconstruct the actual number of accepted advances.
The `full` column in the raw CSV means integrated versus fit-only.

```sh
python3 -B "$f/results.py" "$f/smoke/calibrate.csv.gz"
python3 -B "$f/results.py" "$f/mainrun/confirm.csv.gz"
```

To collect a fresh diagnostic, start with new output directories
from the preceding builds, run `measure_line.py "$t/smoke" calibrate`,
then `measure_line.py "$t/mainrun" confirm` with Python. Run
`results.py` on each plain CSV. Keep new measurements separate.

## Instruction audit

This runs the frozen typed region parser directly on individual rows.
Copy the unchanged modules into a temporary Rust crate so the private
parser stays private. The triple option selects generic Arm spelling
for the same Darwin text. The script checks the original byte hashes
against `mainrun/linked.csv` before parsing. It recognizes aliases for
moves, branch conditions, selected loads and transpose permutations.
A successful row says nothing about composing rows, ABI, verification
or selection. A failed spelling is insufficient to rule out an alias.

```sh
q="$KIT/crates/laser-pilot/src/region"
mkdir -p "$t/ledger/lanes"
cp "$q/isa.rs" "$q/lanes.rs" "$f/match/words.rs" "$t/ledger/"
cp "$q/lanes/routing.rs" "$t/ledger/lanes/"
rustc --edition=2024 "$t/ledger/words.rs" -L dependency="$d/deps" \
  --extern laser_syntax="$d/liblaser_syntax.rlib" -o "$t/ledger/words"
llvm-objdump -d --triple=aarch64-linux-gnu --no-print-imm-hex "$t/mainrun/first0" >"$t/ledger/input"
python3 -B "$f/match/audit.py" "$t/ledger/words" "$t/ledger/input" >"$t/ledger/coverage.csv"
cmp "$f/match/coverage.csv" "$t/ledger/coverage.csv"
```

## Outside the freeze

With an updated `laser` at `NEW`, run
`python3 -B "$f/probes/replay.py" "$t/freeze/laser" "$NEW"`.
This alternates the order of paired invocations with the same
Lean checker. The first pair warms both compilers. The witness size
in bytes is specific to the input and compiler revision.
The separate `publish` probe intentionally remains incomplete.

For `probes/build.csv`, each compiler had its own scratch `elm`
directory with its own sibling `freeze` directory. Run
`/usr/bin/time -l ./build.sh paired0 --require-linked-entries "$t/mainrun/last3"`
in each. Use a new output per pair through `paired4`, original first on
even pairs. Compare `lib.a` and `elm.portable.json` to the locked build.
Time columns are seconds and maximum RSS is bytes. Exclude pair 0.

## Known-answer reconstruction

The [fourth author](coral/HANDOFF.md) saw Gold and worked on a clean
copy. Keep their portable ABI, private graphs and proof controls separate
from all the timed entries. The following expects a mismatch on **both**
portable entries. The author script checks the reason at byte zero.
`match/compare.py` separately compares lengths, alignment and linked
SHA-256s with the original target, including alignment padding within
the recorded symbol extents. It does not establish runtime dispatch.
The order file depends on this driver and toolchain for alignment.

```sh
cp -R "$f/coral" "$t/"
(cd "$t/coral" && LASER="$t/freeze/laser" TARGET_IMAGE="$t/mainrun/first0" sh run.sh new)
python3 -B "$f/match/compare.py" "$t"/mainrun/first[0-3] "$t"/mainrun/last[0-3]
python3 -B "$f/match/compare.py" "$t/coral/new/testk" && exit 1
printf 'void check(void); int main(void) { check(); return 0; }\n' > "$t/main.c"
clang -O3 -mcpu=native -Wl,-dead_strip "$t/main.c" "$t/mainrun/check.o" \
  "$t/elm/native/lib.a" "$t/rain/rust.o" "$t/coral/new/graph/libline.a" -o "$t/also"
"$t/also"
```

Here `gold ok` means the replacement passed the correctness oracle in
Gold's slot. The submitted assembly is absent from this last link.
[Reproduction log](coral/replay.log).

## Register controls after disclosure

The two frozen tiny graphs fail in the author's `run.sh`. Try the
same contracts, arguments and instruction counts with different
register assignments. Run from the experiment repository root with
`f` and `t` as above and the pinned Lean executable available.
The first two checks should succeed. The third and fourth should
fail. See the matching `.log` files under `match`.

```sh
export ELAN_TOOLCHAIN=leanprover/lean4:v4.36.0
"$t/freeze/laser" test-region "$f/coral/credits/steps.lsrk" "$f/match/separate.lsrm" \
  --replay "$f/coral/credits/steps.cases" --exact-body --json
"$t/freeze/laser" test-region "$f/coral/credits/steps.lsrk" "$f/match/distinct.lsrm" \
  --replay "$f/coral/credits/sentinel.cases" --exact-body --json
"$t/freeze/laser" test-region "$f/coral/credits/steps.lsrk" "$f/match/other.lsrm" \
  --replay "$f/coral/credits/sentinel.cases" --exact-body --json && exit 1
sed 's/mov x2, #0$/mov x8, #0/;s/sub x2, x2, #1$/sub x2, x8, #1/' \
  "$f/coral/hit.lsrm" > "$t/hit-new.lsrm"
"$t/freeze/laser" test-region "$f/coral/line.lsrk" "$t/hit-new.lsrm" \
  --replay "$f/coral/hit.cases" --exact-body --json && exit 1
```
