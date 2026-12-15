source /home/ccheever/k-port/lanes/js-value/lane-env.sh
set -eu
export RUSTUP_TOOLCHAIN=1.100.1
d=$LANE_ROOT/scratch
export TMPDIR="$d"
libs=()
while read -r file; do
    libs+=("-Ldependency=$(dirname "$file")")
    case $(basename "$file") in
        libexact_js_value-*|libserde_json-*|libexact_plan-*|libexact_num-*)
            name=$(basename "$file")
            name=${name#lib}
            libs+=("--extern=${name%%-*}=$file");;
    esac
done < <(find "$CARGO_TARGET_DIR/release" -name '*.rlib')
rustc --edition 2024 -O --crate-name k --crate-type rlib "$d/$1.rs" -Lnative="$d" -lstatic=jv --out-dir "$d"
rustc --edition 2024 -O "${libs[@]}" --extern=k="$d/libk.rlib" "oracle/$1.rs" -o "$d/run_$1"
"$d/run_$1"
