#!/bin/sh
# run.sh FOLDER   builds everything there, checks the answers, and races into FOLDER/time.csv
set -e
here=$(cd "$(dirname "$0")" && pwd); to=$1; mkdir -p "$to"; rustc=$(rustup which rustc)
rust() { "$rustc" --edition 2024 --crate-type cdylib --crate-name "$1" -C opt-level=3 -C panic=abort $2 "$here/rust/lib.rs" -o "$to/$1.dylib"; }
python3 -B "$here/../../r/laser.py" build "$here/s/all.lsrr" -o "$to/laser.dylib" &
rust plain & rust plain_again & rust plain_checked "-C overflow-checks=on" &
"$rustc" --edition 2024 -C opt-level=3 "$here/race.rs" -o "$to/race" & wait
"$to/race" check "$to/laser.dylib" "$to/plain.dylib" "$to/plain_checked.dylib"
for what in time count; do
	"$to/race" $what "$to/$what.csv" all laser="$to/laser.dylib" rust="$to/plain.dylib" rust_again="$to/plain_again.dylib" rust_checked="$to/plain_checked.dylib"
done
python3 "$here/report.py" "$to/time.csv"
