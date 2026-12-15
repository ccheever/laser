source /Users/ccheever/k-port/lanes/route/lane-env.sh
set -eu
export S="$LANE_ROOT/scratch" R="$LANE_ROOT/rust"
export TMPDIR="$S" SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk
cd "$LANE_ROOT/laser/examples/exact3/route"
route_oracle() {
    local deps="$CARGO_TARGET_DIR/release" paths=() d
    while read -r d; do paths+=("-Ldependency=$d"); done < <(find "$deps" -type d \( -name out -o -name deps \))
    (cd "$R" && rustc --edition=2021 -O -C lto=thin "${paths[@]}" \
      --extern exact_route="$(find "$deps" -name 'libexact_route-*.rlib' | head -1)" \
      --extern serde_json="$(find "$deps" -name 'libserde_json-*.rlib' | sort | head -1)" "$@")
}
export PYTHONDONTWRITEBYTECODE=1
