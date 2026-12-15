set -euo pipefail
cat vendor/base/text.lsrk offsets.lsrk video*.lsrk > "$D/video.lsrk"
"$LASER" test "$D/video.lsrk"
"$LASER" build "$D/video.lsrk" --target=native64 --release --lean --emit-abi "$D/v"
clang -O3 -ffp-contract=off -c "$D/v/video.c" -o "$D/video.o"
for lang in k rust; do
 rustc --edition 2021 -O oracle/video.rs --cfg "$lang" --extern exact_markdown="$(cat "$D/rlib")" -C link-arg="$D/video.o" -o "$D/$lang-video"
done
for lang in rust k; do
 echo "video-suffix 4096 x 256 ($lang)"
 python3 - "$D/$lang-video" <<'PYTHON'
import resource, subprocess, sys
subprocess.run([sys.argv[1]],check=True)
rss=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
print(rss if sys.platform=="darwin" else rss*1024,"maximum resident bytes")
PYTHON
done
