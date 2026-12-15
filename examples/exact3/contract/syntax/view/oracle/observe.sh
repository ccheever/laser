python3 "$view/oracle/observe.py"
rustc --edition 2021 --crate-name observed --crate-type rlib -C opt-level=2 -C panic=abort observed/lib.rs "${deps[@]}" --extern "$motion" -o libobserved.rlib
rustc --edition 2024 -C panic=abort "$view/oracle/compare.rs" "${deps[@]}" -L "$here" --extern "contract_syntax=$here/libobserved.rlib" -o observed_driver
CS_VIEW_EXITS=1 ./observed_driver cases.bin > observed.out 2> exits.txt
cmp expected.out observed.out
