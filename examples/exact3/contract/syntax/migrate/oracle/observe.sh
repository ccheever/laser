n=${#deps[@]}
paths=("${deps[@]:0:n-4}" --extern "${deps[n-1]}")
python3 "$dir/oracle/install.py" observe
rustc --edition 2021 -C panic=abort --crate-name observed --crate-type rlib observed/lib.rs "${paths[@]}" -o libobserved.rlib
rustc --edition 2021 -C panic=abort inputs.rs "${paths[@]}" --extern observed=libobserved.rlib -o inputs
./inputs >observed.txt
