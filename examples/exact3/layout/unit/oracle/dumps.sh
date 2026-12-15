set -eu
d="$OUT_DIR"
export CARGO_TARGET_DIR="$d/workspace-target"
cd "$d/workspace"
for pkg in exact-layout{,-unit,-block,-flex,-grid,-columns,-shapes} seeded_float_sum; do
    args=(-p "$pkg" --lib)
    if [[ $pkg == seeded_float_sum ]]; then args=(-p exact-layout-unit --example "$pkg"); fi
    RUSTC_BOOTSTRAP="${pkg//-/_}" cargo rustc --offline --locked --release "${args[@]}" -- -Awarnings -Zunpretty=thir-flat >"$d/$pkg.dump"
done
