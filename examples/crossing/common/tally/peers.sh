#!/bin/sh
# @ref LLP 0049.017.014#frozen-counter-trial
set -eu
root=$(cd "$1" && pwd)
export PATH="$HOME/.elan/bin:$PATH"
export TMPDIR="$root/tmp"
case "$2" in
init)
    mkdir "$root/kit" "$root/tmp" "$root/o2base" "$root/abase"
    git -C "$3" archive 0d48858c3c92169ee37b38c37bc6d2b3133b0da4 o2 > "$root/o.tar"
    tar xf "$root/o.tar" -C "$root/o2base"
    rev=20cf1121fdc6429f7b47aaf2aee05b415642eb62
    git -C "$4" archive "$rev" crates/laser-o-astra examples/o-astra > "$root/a.tar"
    tar xf "$root/a.tar" -C "$root/abase"
    git -C "$4" show "$rev:Cargo.toml" | sed '/^members = \[/,/^\]/c\
members = ["crates/laser-o-astra"]
' > "$root/abase/Cargo.toml"
    export CARGO_TARGET_DIR="$root/tools"
    (cd "$root/o2base/o2" && cargo +1.99.1 build --offline --release --locked)
    (cd "$root/abase" && cargo +1.99.1 build --offline --release)
    cp "$root/tools/release/o2" "$root/tools/release/laser-o-astra" "$root/kit/"
    exit 0
    ;;
build|audit) ;;
*) exit 1 ;;
esac
cd "$root/o2base/o2"
input() {
    op=$1
    shift
    "$root/kit/o2" "$op" examples/indices.o2 examples/count.o2 examples/tally.o2 \
        examples/partition.o2 examples/feed.o2 examples/halves.o2 "$@"
}
if test "$2" = build; then
    sed 's/add_counts/add_counts4/g' examples/packet4.arm > "$root/four.arm"
    input build --root tally -o "$root/plain.o" --stats
    input asm --arm examples/tally.arm --proof "$root/two.rup" -o "$root/two.o" --stats
    input asm --arm "$root/four.arm" --proof "$root/four.rup" -o "$root/four.o" --stats
else
    input audit --arm examples/tally.arm --image "$root/$3" --replay "$root/two.rup" --stats
    input audit --arm "$root/four.arm" --image "$root/$3" --replay "$root/four.rup" --stats
fi
cd "$root/abase"
astra() {
    source=examples/o-astra/"$1".lsro
    if test "$mode" = build; then
        "$root/kit/laser-o-astra" emit "$source" > "$root/$1.c"
        clang -std=c11 -fno-strict-aliasing -O3 -mcpu=native -c "$root/$1.c" -o "$root/$1.o"
    else
        "$root/kit/laser-o-astra" attest "$source" "$2" "$root/$image"
    fi
}
mode=$2
image=${3-}
astra verified_packet two_pass
astra verified_wide grouped_pass
