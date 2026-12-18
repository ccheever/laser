# Count differing pixels in two one-bit images

Two independent submissions to [the frozen trial](../../../llp/0049.013-frozen-bitmap.research.md)
use the same [brief](brief.md) and public interface. Give each
implementation two borrowed, possibly overlapping arrays of u64
words of equal length divisible by four. The status and answer
are returned by value. A shape error gives status 4. The fastest
path is not selected automatically.

* [Blue](blue/compare.lsrk) counts an odd final row before
  processing the prefix. It chooses x9 and x10 for the joint loads.
* [Gold](gold/tile.lsrk) counts it after the prefix. It chooses x0
  and x2 and pins the instruction words of all three operations.
* [Rust](rust.rs) includes a safe iterator implementation behind a
  C adapter and a separately tuned Arm64 implementation.
* [The driver](driver.c) compares both K implementations, both
  portable K bodies, both Rust functions and two unmodified libyuv
  assembly functions. The direct assembly comparisons on valid
  inputs omit shape checks. A second pair wraps them in the same
  slice interface, including chunking and failure reporting.

## Reproduce

Use Darwin Arm64 with an Apple CPU supporting dot-product instructions.
The original machine used LLVM 22.1.8, Rust 1.97.0 and Lean 4.36.0.
Start in the Laser checkout containing this example. Keep a new
output directory and a local copy of the libyuv source at the
given revision. The script checks the digest of the file it uses.

```sh
work=$(mktemp -d)
export PATH="/opt/homebrew/opt/llvm@22/bin:/opt/homebrew/opt/lld@22/bin:$PATH"
mkdir "$work/kit"
git archive a4d8355f04d1c47b15fd8237d15a1c1b20c5b3b9 | tar -x -C "$work/kit"
export CARGO_TARGET_DIR="$work/build"
(cd "$work/kit" && cargo build --release --offline -p laser-cli)
(cd "$work/kit/lean/LaserCheck" && lake build)
export LASER="$work/build/release/laser"
export LASER_LEAN_CHECK="$work/kit/lean/LaserCheck/.lake/build/bin/laser-lean-check"
git clone https://chromium.googlesource.com/libyuv/libyuv.git "$work/libyuv"
git -C "$work/libyuv" checkout --detach bf53e344621b84b0f1fa9245a59e1ab4b641bf3a
cd examples/crossing/bitmap
python3 -Bu run.py "$work/study" "$work/libyuv"
python3 -Bu results.py "$work/study/samples.csv"
python3 -Bu probes.py "$work/probes" "$work/study"
python3 -Bu prove.py "$work/study" "$work/probes"
```

For the saved data alone use `python3 -B results.py`. The
[measurements](samples.csv) include an identical repeat of Blue.
The [layout log](links.txt) gives each executable's addresses in
the order Blue, Gold, natural Rust, tuned Rust, NEON and dot product.
The driver tests all arms before timing and checks each timed total.
Direct calls stay within the upstream driver's single-block domain.

## Inspect and challenge the result

In either study subdirectory, inspect `native/selection.json`,
`native/pixels.value_different.leaf.txt` and `native/caller.lean`.
The build demands a 43-instruction limit on the component containing
the pair step. The measurement script matches every object word of
each of six entries at eight final addresses and checks for calls
and stack use. It does not establish instruction semantics.

[The shared theorem](Pixels.lean) proves the exact answer and
failure condition on the generated machine caller model. It counts
the low bit of each XOR and shifts 64 times, handling every input
word in order. Each [Blue](blue/Schedule.lean) and
[Gold](gold/Schedule.lean) adapter names the generated operations
and state components and proves its order of byte additions safe.
The invocation reuses the initial lane lemmas from
[Carry.lean](../boundaries/lanes/Carry.lean) and checks the theorem's
axioms. This is a separate, manually written proof.

[The negative controls](probes.py) include one intentional arithmetic
error. They compile a copy of the Gold source with the temporary
batch length raised from 120 words to 128. Both checked implementations
return zero for two completely different 1,024-byte images. The
[generated models](Overflow.lean) do too. The correct result is 8,192.
The shared proof fails to establish its 120-word bound on this copy.
The study never substitutes it for either submission.
