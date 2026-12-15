source /home/ccheever/k-port/lanes/js-value/lane-env.sh
set -eu
export RUSTUP_TOOLCHAIN=1.100.1
d=$LANE_ROOT/scratch
export TMPDIR="$d"
(cd "$LANE_ROOT/rust"; cargo build -p exact-js-value --release --offline --locked --message-format=json) > "$d/art"
libs=()
while read -r file; do
    libs+=("-Ldependency=$(dirname "$file")")
    case $(basename "$file") in
        libexact_js_value*|libserde_json-*|libexact_plan-*|libexact_num-*)
            name=$(basename "$file")
            name=${name%.rlib}
            name=${name#lib}
            libs+=("--extern=${name%%-*}=$file");;
    esac
done < <(python3 -c 'import json,sys
for a in map(json.loads,sys.stdin):
 if a.get("profile",{}).get("opt_level")=="3":
  for f in a["filenames"]:
   if f.endswith(".rlib"): print(f)' < "$d/art")
if [[ $1 != harvest ]]; then
    rustc -Cpanic=abort --edition 2024 -O --crate-name k --crate-type rlib "$d/value.rs" -Lnative="$d" -lstatic=jv --out-dir "$d"
    libs+=("--extern=k=$d/libk.rlib")
fi
rustc -Cpanic=abort --edition 2024 -O "${libs[@]}" "oracle/$1.rs" -o "$d/run_$1"
