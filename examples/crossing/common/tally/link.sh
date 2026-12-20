#!/bin/sh
# @ref LLP 0049.017.014#frozen-counter-trial
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$1" && pwd)
mode=${2-main}
export TMPDIR="$root/tmp"
cd "$root"
rust() {
    rustc +1.99.1 --edition=2024 -Copt-level=3 -Ccodegen-units=1 -Ctarget-cpu=native -Cpanic=abort "$@"
}
export LASER_LEAN_CHECK="$root/kit/laser-lean-check"
export LASER_CACHE_DIR="$root/cache"
for which in main calls; do
    src="$here"
    if test "$which" = calls; then src="$here/calls"; fi
    "$root/kit/laser" build "$src/tally.lsrk" --release --lean --json \
       --emit-abi "$root/$which-out" --static-lib "$root/$which.a" > "$root/$which.json"
    clang -Wall -O3 -I"$root/$which-out" "$here/check.c" "$root/$which.a" -o "$which-check"
    "$root/$which-check"
done
llvm-objcopy --redefine-sym _laser_tally=_laser_outlined calls.a outlined.a
rust --crate-type lib --emit=obj "$here/controls.rs" -o rust.o
clang -mcpu=native -c "$here/expert.s" -o expert.o
printf '.text\n.globl _shift_tally\n.no_dead_strip _shift_tally\n_shift_tally:\n.rept 167\n nop\n.endr\n' |
    clang -c -x assembler - -o pad.o
echo _shift_tally > order
export ENTRIES="$root/entries.rs"
set --
for obj in plain two four verified_packet verified_wide rust expert; do
    set -- "$@" -Clink-arg="$root/$obj.o"
done
names=tuned,ordinary,required_calls,expert,expert_calls,laser_tally,laser_outlined
case "$mode" in
    matched)
        rust --crate-type lib --emit=obj "$here/matched.rs" -o matched.o
        set -- "$@" -Clink-arg="$root/matched.o"
        names="$names,matched,assumed"
        ;;
    main) ;;
    *) exit 1 ;;
esac
echo "lineup!($names);" > "$ENTRIES"
set -- "$@" -Clink-arg="$root/main.a" -Clink-arg="$root/outlined.a"
rust "$here/bench.rs" "$@" -o A
rust "$here/bench.rs" "$@" -Clink-arg="$root/pad.o" -Clink-arg="-Wl,-order_file,$root/order" -o B
for layout in A B; do
    "$root/$layout"
    sh "$here/peers.sh" "$root" audit "$layout"
done
