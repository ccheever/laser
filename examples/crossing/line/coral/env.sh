export PATH="/opt/homebrew/opt/llvm@22/bin:/opt/homebrew/opt/lld@22/bin:$PATH"
laser=${LASER:-"$PWD/../freeze/laser"}
export LASER_LEAN_CHECK=${LASER_LEAN_CHECK:-"$PWD/../freeze/laser-lean-check"}
export LASER_CACHE_DIR="$PWD/cache" TMPDIR="$PWD/tmp" CLANG_MODULE_CACHE_PATH="$PWD/tmp/modules"
export XDG_CACHE_HOME="$PWD/cache"
target=${TARGET_IMAGE:-"$PWD/../match/target/first0"}
mkdir -p "$LASER_CACHE_DIR" "$TMPDIR"
