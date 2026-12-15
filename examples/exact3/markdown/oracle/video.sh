set -euo pipefail
source /Users/ccheever/k-port/lanes/markdown/lane-env.sh
export D="$LANE_ROOT/scratch" TMPDIR="$LANE_ROOT/scratch"
cat offsets.lsrk video*.lsrk > "$D/video.lsrk"
"$LASER" test "$D/video.lsrk"
"$LASER" build "$D/video.lsrk" --target=native64 --release --lean --emit-abi "$D/v"
clang -O3 -ffp-contract=off -c "$D/v/video.c" -o "$D/video.o"
for lang in k rust; do
 rustc --edition 2021 -O oracle/video.rs --cfg "$lang" --extern exact_markdown="$(ls "$CARGO_TARGET_DIR"/release/deps/libexact_markdown*.rlib | head -1)" -C link-arg="$D/video.o" -o "$D/$lang-video"
done
for lang in rust k; do
 echo "video-suffix 4096 x 256 ($lang)"
 /usr/bin/time -l "$D/$lang-video" 2>&1 | grep -E 'matched|maximum resident'
done
