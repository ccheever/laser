export CARGO_PROFILE_RELEASE_LTO=false
(cd "$RUST_TREE" && cargo build --offline --locked --release --message-format=json -p contract-syntax) > artifacts.jsonl
python3 "$dir/oracle/artifacts.py" > cargo.args
deps=()
while IFS= read -r -d '' arg; do deps+=("$arg"); done < cargo.args
python3 "$dir/../oracle/harvest.py" setup
if [[ ${1:-} == bench ]]; then return; fi
export CS_CAPTURE="$PWD/harvest.bin"
(cd work && cargo test --offline --locked -p contract-syntax) > harvest.log 2>&1 || { tail -50 harvest.log; exit 1; }
unset CS_CAPTURE
python3 "$dir/../oracle/harvest.py" collect | tee harvest.txt
