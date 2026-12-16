set -eu
python3 oracle/harvest.py
(
 cd "$S/ref"
 mkdir -p vectors
 rm -f vectors/*.bin vectors/*.data
 cargo run --release --offline --locked --bin harvest > "$S/harvest.log" 2>&1 || { tail -60 "$S/harvest.log"; exit 1; }
)
