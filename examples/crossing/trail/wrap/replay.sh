#!/bin/bash
# @ref LLP 0049.017.011#following-the-outer-call
set -euo pipefail
export kit=$(cd "$1" && pwd)
export objects=$(cd "$2" && pwd)
export base="$objects/settle"
export LASER_LEAN_CHECK="$kit/laser-lean-check" ELAN_TOOLCHAIN=leanprover/lean4:v4.36.0
cd "$(dirname "$0")/.."
root="$objects/outer"
mkdir "$root" "$root/shared"
# Reuse the same generator as the frozen trial without changing its sources.
sed '/^__attribute__((noinline))/,$d' time.c > "$root/prepare.h"
rustc +1.99.1 --crate-type=staticlib --edition=2021 -Clto=fat -Copt-level=3 \
    -Ctarget-cpu=native -Ccodegen-units=1 -Cpanic=abort wrap/paired.rs -o "$root/libpaired.a"
ln -s "$base" "$root/input"
ln -s "$objects/open/core" "$root/core"
imports="$PWD/compose/imports.py"
cp ../entry/Outer.lean wrap/{Dispatch,CallAt,Window,Resume,Failure}.lean "$root/shared"
(
    cd "$root/shared"
    export LEAN_PATH=.:../core:../input/shared
    check() {
        lean -j2 -M2400 -DwarningAsError=true -o "$1.olean" "$1.lean"
        python3 -B "$imports" "$@"
    }
    check Outer ../core/Calls
    check Dispatch Outer ../input/shared/Use
    check CallAt Dispatch
    check Window CallAt
    check Resume Window
    check Failure Resume
    shasum -a 256 *.olean > ../shared.sum
    mv ./*.lean ..
)
for route in x6 x7; do
    echo "Binding $route"
    export route
    mkdir "$root/$route"
    bash wrap/build.sh "$root/$route"
    (cd "$root/core";shasum -a 256 -c ../compiled > "$root/$route/reused")
    (cd "$base/shared";shasum -a 256 -c ../shared.sum >> "$root/$route/reused")
    (cd "$root/shared";shasum -a 256 -c ../shared.sum >> "$root/$route/reused")
    echo "Checked shared artifacts after $route"
done
