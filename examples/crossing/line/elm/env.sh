# Source while in elm/
export LASER="$PWD/../freeze/laser"
export LASER_LEAN_CHECK="$PWD/../freeze/laser-lean-check"
export LASER_CACHE_DIR="$PWD/cache" TMPDIR="$PWD/tmp"
export PATH=/opt/homebrew/opt/llvm@22/bin:/opt/homebrew/opt/lld@22/bin:$PATH
mkdir -p "$LASER_CACHE_DIR" "$TMPDIR"
