n=${#deps[@]}
motion=${deps[n-1]}
paths=("${deps[@]:0:n-4}")
link=(-L "$here" --extern "steps_ffi=$here/libsteps_ffi.rlib")
if [[ ${1:-} == bench ]]; then
    rustc --edition 2021 --crate-name adapted --crate-type rlib -O -C panic=abort work/contract/syntax/src/lib.rs "${paths[@]}" --extern "$motion" "${link[@]}" -o libadapted.rlib
    rustc --edition 2024 -O -C panic=abort "$dir/oracle/compare.rs" "${deps[@]}" "${link[@]}" --extern "adapted=$here/libadapted.rlib" -o compare
    return
fi
python3 "$dir/oracle/adapter/binding.py"
rustc --edition 2024 --crate-name measured --crate-type rlib measured.rs -O -L "$here" -l static=steps -o libmeasured.rlib
link=(-L "$here" --extern "steps_ffi=$here/libmeasured.rlib")
rustc --edition 2021 --crate-name adapted --crate-type rlib -C opt-level=2 --cfg steps_trace -C panic=abort work/contract/syntax/src/lib.rs "${paths[@]}" --extern "$motion" "${link[@]}" -o libadapted.rlib
rustc --edition 2024 -O -C panic=abort "$dir/oracle/compare.rs" "${deps[@]}" "${link[@]}" --extern "adapted=$here/libadapted.rlib" -o compare
rustc --edition 2021 --crate-name observed --crate-type rlib -C opt-level=1 --cfg steps_trace -C panic=abort observed/lib.rs "${paths[@]}" --extern "$motion" -o libobserved.rlib
rustc --edition 2024 -O -C panic=abort "$dir/oracle/probe_driver.rs" "${paths[@]}" "${link[@]}" --extern "observed=$here/libobserved.rlib" --extern "adapted=$here/libadapted.rlib" -o probe
