set -eu
d=$JV_OUT
export TMPDIR="$d"
(cd "$RUST_TREE"; cargo build -p exact-js-value --release --offline --locked --message-format=json) > "$d/art"
libs=()
while read -r file; do
    libs+=("-Ldependency=$(dirname "$file")")
    case $(basename "$file") in
        libexact_js_value*|libserde_json-*|libexact_plan-*|libexact_num-*)
            name=$(basename "$file")
            name=${name%.rlib}
            name=${name#lib}
            if [[ $1 == adapter && $name == exact_js_value* ]]; then reference=$file; continue; fi
            libs+=("--extern=${name%%-*}=$file");;
    esac
done < <(python3 -c 'import json,sys
for a in map(json.loads,sys.stdin):
 if a.get("profile",{}).get("opt_level")=="3":
  for f in a["filenames"]:
   if f.endswith(".rlib"): print(f)' < "$d/art")
if [[ $1 == provider ]]; then
    rustc -Cpanic=abort --edition 2024 -O --crate-name k --crate-type rlib "$d/shared/provider.rs" -Lnative="$d/shared" -lstatic=provider --out-dir "$d/shared"
    rustc -Cpanic=abort --edition 2024 -O "${libs[@]}" --extern=k="$d/shared/libk.rlib" oracle/provider.rs -o "$d/run_provider"
    exit
fi
if [[ $1 == grammar ]]; then
    rustc -Cpanic=abort --edition 2024 -O "${libs[@]}" --extern=adapted="$d/libadapter.rlib" oracle/grammar.rs -o "$d/run_grammar"
    exit
fi
if [[ $1 == adapter ]]; then
    python3 oracle/adapter/gate.py prepare
    rustc -Cpanic=abort --edition 2024 -O "${libs[@]}" --extern=exact_js_value="$reference" oracle/probe.rs -o "$d/run_probe"
    for variant in instrumented return-rust; do
        target=adapter
        if [[ $variant == return-rust ]]; then target=rust; fi
        rustc -Cpanic=abort --edition 2021 -O --crate-name exact_js_value --crate-type rlib -Cmetadata="jv_$target" "${libs[@]}" -Lnative="$d/adapter-build" -lstatic=jv "$d/$variant/lib.rs" -o "$d/lib$target.rlib"
        rustc -Cpanic=abort --edition 2024 -O --cfg jv_observe "${libs[@]}" --extern=exact_js_value="$d/lib$target.rlib" oracle/probe.rs -o "$d/probe-$target"
    done
    python3 oracle/adapter/gate.py run
    rustc -Cpanic=abort --edition 2024 -O "${libs[@]}" --extern=exact_js_value="$d/libadapter.rlib" oracle/harvest.rs -o "$d/run_adapter"
    "$d/run_adapter" "$d/adapter-vectors"
    cmp "$d/vectors" "$d/adapter-vectors"
    exit
fi
if [[ $1 != harvest ]]; then
    rustc -Cpanic=abort --edition 2024 -O --crate-name k --crate-type rlib "$d/value.rs" -Lnative="$d" -lstatic=jv --out-dir "$d"
    libs+=("--extern=k=$d/libk.rlib")
fi
rustc -Cpanic=abort --edition 2024 -O "${libs[@]}" "oracle/$1.rs" -o "$d/run_$1"
