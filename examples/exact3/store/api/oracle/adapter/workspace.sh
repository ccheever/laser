# Build only the packages used in this integration. Leave their source and
# tests intact except the crate under test, replaced below.
root="$S/integrate-$id"
mkdir -p "$root/store"
for pkg in "$@"; do
    mkdir -p "$root/store/$pkg"
    cp -Rp "$LANE_ROOT/rust/store/$pkg/." "$root/store/$pkg/"
done
cd "$root"
cat >Cargo.toml <<'TOML'
[workspace]
members = ["store/*"]
resolver = "2"
[workspace.package]
edition = "2021"
version = "0.1.0"
license = "MIT"
TOML
export RUSTFLAGS="-L native=$S"
