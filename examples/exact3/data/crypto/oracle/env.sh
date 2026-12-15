# Sourced by every stage of both crates' checks. POSIX sh. The caller sets
# `shared` to this directory and CHECK_CRATE to `crypto` or `trust`.
#
# Tools and trees come from the environment: LASER, LASER_LEAN_CHECK, the Rust
# tree in RUST_TREE (default EXACT3_BASE), build output under CARGO_TARGET_DIR
# and LASER_CACHE_DIR (default: target/exact3-check in this checkout).
set -eu
: "${LASER:?set LASER to the K compiler}" "${LASER_LEAN_CHECK:?set LASER_LEAN_CHECK}"
shared=$(cd "$shared" && pwd -P)
checkout=$(cd "$shared/../../../../.." && pwd -P)
std="$checkout/std"
RUST_TREE=${RUST_TREE:-${EXACT3_BASE:?set RUST_TREE or EXACT3_BASE to the Rust reference}}
RUST_TREE=$(cd "$RUST_TREE" && pwd -P)
CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$checkout/target/exact3-check}
mkdir -p "$CARGO_TARGET_DIR"
CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd -P)
LASER_CACHE_DIR=${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}
mkdir -p "$LASER_CACHE_DIR"
LASER_CACHE_DIR=$(cd "$LASER_CACHE_DIR" && pwd -P)
s="$CARGO_TARGET_DIR/exact3-${CHECK_CRATE:?}"
# A physical path: a dependent's test compares a temporary path with its
# canonical form.
mkdir -p "$s/tmp"
TMPDIR="$s/tmp"
CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-4}
export RUST_TREE CARGO_TARGET_DIR LASER_CACHE_DIR TMPDIR CARGO_BUILD_JOBS

# limit SECONDS COMMAND...: runs the command in its own process group and ends
# the group when the time is up (exit 124).
limit() {
  perl -e '
    my $t = shift;
    my $p = fork;
    if (!$p) { setpgrp(0, 0); exec @ARGV; die "exec: $!\n"; }
    $SIG{ALRM} = sub { kill "TERM", -$p; sleep 3; kill "KILL", -$p; print STDERR "time limit of ${t}s reached\n"; exit 124; };
    alarm $t;
    waitpid $p, 0;
    exit(($? & 127) ? 128 + ($? & 127) : $? >> 8);
  ' "$@"
}

# The K compiler's test arms compile with `clang`, link with lld and run a
# sanitized program. Where the first `clang` on PATH cannot (an SDK newer than
# the linker, a sanitizer runtime older than the system), the check uses the
# system compiler with the newest installed SDK the linker reads. Decided
# once; the stages inherit it.
runs() {
  printf 'int main(void){return 0;}\n' |
    clang -x c - -fsanitize=address,undefined -fuse-ld=lld -o "$s/tmp/runs" >/dev/null 2>&1 &&
    limit 30 "$s/tmp/runs" >/dev/null 2>&1
}
if [ -z "${EXACT3_TOOLCHAIN:-}" ]; then
  EXACT3_TOOLCHAIN=default
  if ! runs && command -v xcrun >/dev/null 2>&1; then
    mkdir -p "$s/tools"
    ln -sf "$(xcrun -f clang)" "$s/tools/clang"
    PATH="$s/tools:$PATH"
    for sdk in $(ls -d /Library/Developer/CommandLineTools/SDKs/MacOSX[0-9]*.sdk 2>/dev/null | sort -r); do
      SDKROOT=$sdk
      export SDKROOT PATH
      if runs; then
        EXACT3_TOOLCHAIN="system clang, $sdk"
        break
      fi
    done
  fi
  export EXACT3_TOOLCHAIN
fi

# The cargo package of this check that holds a harness: `harvest` links the
# unmodified crates, `kcheck` links them beside the K library.
oracle_cargo() {
  _sub=$1
  shift
  cargo "$_sub" --manifest-path "$s/ref/Cargo.toml" --release --offline --locked "$@"
}

# Builds the kcheck package against the K library named by K_LIB_DIR and
# K_LIB_NAME and prints the path of its executable as cargo reports it.
kcheck_bin() {
  oracle_cargo build -p exact3-k-kcheck --message-format=json | python3 -c '
import json, sys
for line in sys.stdin:
    message = json.loads(line)
    if message.get("executable"):
        print(message["executable"])'
}
