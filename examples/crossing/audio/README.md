# Clipped audio history

[Question](brief.md) · [Decision and results](../../../llp/0049.016-frozen-audio.research.md)

Three comparisons share one frozen kit. Reed is the original
K submission. Willow is an independent alternative added at Charlie's
suggestion after the scoring rule was fixed. The second comparison
replaces the auto-vectorized C arm with Willow. It cannot change
Reed's score. Reed used Apple Clang 21 and Willow used LLVM 22.
The third comparison uses LLVM 22 for both authors. The Rust and
expert builds stay fixed across the three runs. Each process includes the same Rust sources and expert
assembly, the original K arm and a second call to its exact functions.

## Replay

From this directory run each with Python 3, assertions enabled.

```sh
python3 -B results.py primary | cmp - primary/results.txt
python3 -B results.py alternate | cmp - alternate/results.txt
python3 -B results.py matched | cmp - matched/results.txt
```

[Primary](primary/results.txt), [alternative](alternate/results.txt)
and [matched](matched/results.txt)
times are nanoseconds per block, or per complete clear in the isolated
clear test. `stream` is one push and eight reads per block. `full` adds
one clear per complete cursor cycle. The three cycles consist of
16, 128 and four blocks. A trial starts at cursor zero or 32 samples
before the end. The group of 24 trials balances four input alignments
and rotates through six arms, each timed in both directions. Each
fresh process contains all arms. Every comparison is within a run.

Take the arithmetic mean of each arm's two passes before dividing
times. Report the median across four placement medians per order.
The ns columns are pooled medians. The first interval resamples
placements, then trials within a placement. The second holds
placements fixed and resamples the same trial IDs across all
placements. Both use 4,000 draws and report central 95% intervals.
The duplicate arm checks order and timer effects. The samples
share a machine, inputs and code. The intervals do not represent
variation between machines.

## Build

Use macOS Arm64 with Xcode command line tools, Homebrew LLVM 22.1.8
including llvm-nm and llvm-objdump, Rust 1.97.0 and the repository
Lean version. Use the Laser repository root as the starting directory.
The harness compiles two unmodified upstream assembly sources, the
routine and its macro include. The public
[FFmpeg interface](https://github.com/FFmpeg/FFmpeg/blob/db69d6d3cbd830f4ef796f4272a99548d7016beb/libavcodec/audiodsp.h#L32-L43)
requires aligned pointers, positive multiples of 32 and bounded
limits. The [wrapper](control.c) preserves these for each nonempty
segment. Only the harness and expert control use these files.

```sh
set -eu
export PATH="/opt/homebrew/opt/llvm@22/bin:/opt/homebrew/opt/lld@22/bin:$PATH"
work="$(mktemp -d)"
mkdir "$work/frozen"
git archive c6f98aea30d1fea3a23032602ab30477a0b71b39 | tar -x -C "$work/frozen"
export CARGO_TARGET_DIR="$work/target"
(cd "$work/frozen" && cargo build --offline --release -p laser-cli)
(cd "$work/frozen/lean/LaserCheck" && lake build)
export LASER="$work/target/release/laser"
export LASER_LEAN_CHECK="$work/frozen/lean/LaserCheck/.lake/build/bin/laser-lean-check"
export LASER_CACHE_DIR="$work/cache"
base=https://raw.githubusercontent.com/FFmpeg/FFmpeg/db69d6d3cbd830f4ef796f4272a99548d7016beb
for f in libavcodec/audiodsp.h libavcodec/aarch64/audiodsp_neon.S libavutil/aarch64/asm.S
do
    mkdir -p "$work/ffmpeg/$(dirname "$f")"
    curl -fsSL "$base/$f" -o "$work/ffmpeg/$f"
done
cd examples/crossing/audio
python3 -B build.py "$work/primary" "$work/ffmpeg" --replication
python3 -B build.py "$work/alternate" "$work/ffmpeg" --replication --alternate
python3 -B build.py "$work/matched" "$work/ffmpeg" --replication --alternate --matched
python3 -B results.py "$work/primary" --measure
python3 -B results.py "$work/alternate" --measure
python3 -B results.py "$work/matched" --measure
```

Omit `--replication` only with the original two executable hashes.
Rebuilding from an archive changes the embedded compiler revision.
The program uses the ordinary public release build. `build.py`
checks object identities, public addresses, both linked function
tables, FFmpeg call destinations and instruction bytes through RET.
It uses the earlier [placement harness](../pyramid/measure.py)
and [text reader](../pyramid/linked.py). The reported byte extent
of a symbol can include alignment padding. The oracle uses a
chronological array and 64-bit arithmetic. Timed runs check sums,
final samples and input preservation independently.

## Portable replay

With the build variables above still set, run from this directory.

```sh
(cd "$work/frozen" && cargo build --offline -p laser-pilot -p laser-ir -p laser-syntax)
d="$CARGO_TARGET_DIR/debug"
rustc -O --edition=2024 -L dependency="$d/deps" \
    --extern laser_pilot="$d/liblaser_pilot.rlib" --extern laser_ir="$d/liblaser_ir.rlib" \
    --extern laser_syntax="$d/liblaser_syntax.rlib" pilot.rs -o "$work/pilot"
"$work/pilot" reed/history.lsrk willow/history.lsrk
```

The independent [Pilot driver](pilot.rs) uses the same K sources.
It checks reads after discarding each input block, uses arbitrary
previous storage, and includes invalid limits and ages.

## Author replays

The [Reed](reed/NOTES.md), [Willow](willow/NOTES.md) and
[Rust](rust/NOTES.md) notes describe the original work directories.
Intermediate experiments and local logs mentioned in them are outside
this tree. The machine reports here are [scalar](reed/scalar.json),
[synthesized](reed/synthesized-native.json) and [unsupported](reed/unsupported.json).
Rebuild in a fresh directory. Elapsed fields vary.

```sh
mkdir "$work/freeze"
cp "$LASER" "$work/freeze/laser"
cp "$LASER_LEAN_CHECK" "$work/freeze/laser-lean-check"
cp -R reed willow rust "$work/"
(cd "$work/reed" && PATH="/usr/bin:/bin:$PATH" sh reproduce.sh)
(cd "$work/willow" && sh replay.sh)
```

## One-variable diagnostic

In the [zero run](zero/results.txt), `--alternate --matched --zero`
substitutes `plain` for both Reed slots. It is Willow with a simple
forward clear, generated from its K source by `build.py`. The compiler
may now use the system zeroing routine. This diagnostic relaxes the
no-external-call condition. It cannot earn a pass. The unmodified
Willow entry stays in the same executable.

```sh
python3 -B results.py zero | cmp - zero/results.txt
python3 -B build.py "$work/zero" "$work/ffmpeg" --replication --alternate --matched --zero
python3 -B results.py "$work/zero" --measure
```

## Follow-up after independent review

The [crossed comparison](cross/results.txt) is the sensitivity run
to use for the revised harness. Use the same tools and paths as above.

```sh
python3 -B results.py cross | cmp - cross/results.txt
python3 -B build.py "$work/cross" "$work/ffmpeg" --replication --alternate --matched --cross
python3 -B results.py "$work/cross" --measure
"$work/pilot" marker/history.lsrk "$work/cross/plain/history.lsrk"
```

Here one process per placement and trial measures ten implementations
and a duplicate of Reed in both directions. The 32 trial IDs span
four source offsets, four destination offsets and two cursor starts.
Offsets are in words from a 64-byte aligned base. Input, age sequence
and order remain deterministic per trial. Each timed entry receives
a separate warmup of its own work. It checks the warmup return
values and skips the large post-run memory scan until after timing.
Every arm, pass and placement uses the counts below. Replay checks
the duration floor of 1 ms, counts, offsets and denominators from
the raw rows. Processes share a machine.

| Capacity | Push cycles | Stream cycles | Full cycles | Clears |
|---|---|---|---|---|
| 512 | 23,552 | 10,240 | 10,240 | 278,528 |
| 4,096 | 512 | 448 | 448 | 40,960 |
| 65,536 | 512 | 480 | 480 | 1,408 |

| Entry | Difference |
|---|---|
| `reed`, `repeat` | Same original K entries compiled with LLVM 22 |
| `natural`, `tuned` | Original Rust entries with system clear |
| `willow` | Independent tiled K with its own clear |
| `expert`, `loop` | Same C ring with handwritten or compiler-generated clip |
| `stores` | Tuned Rust with only the self-contained clear substituted |
| `local` | [Rust](rust/local.rs) with four paired stores per tile, original tuned push and combined alignment checks on read |
| `plain` | K with the plain zero loop and resulting runtime call |
| `marker` | [K](marker/history.lsrk) with a reserved first value per empty tile |

`build.py` checks FFmpeg call targets, resolves linked clear calls
to the indirect symbol for `bzero` and checks the self-contained
arms. `results.py` checks the identical linked pushes of Willow,
Plain and Marker and the identical reads of Willow and Plain.
These last comparisons are intentionally specific to this machine
code experiment and can fail on a different native compiler.

The four earlier datasets retain their original measurements.
For the original timer and oracle use
[68361a04e](https://github.com/ccheever/laser/commit/68361a04eb6c554948046919416078f8eb50bdc5).
The recorded Rust source hash in those datasets includes one
additional final newline removed for repository formatting. Rebuilding
the normalized file produced an identical Rust object. The revised
oracle checks all 31 misalignment residues in capacities, lengths and
cursors, non-null zero-length buffers, previous contents below 65,536
and a one-tile write before the first complete overwrite. It keeps the public caller
precondition that storage covers every declared length.
