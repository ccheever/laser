set -eu
python3 "$AR_DIR/oracle/harvest.py"
cp "$AR_DIR/oracle/record.rs" .
mkdir trace
CARGO_PKG_NAME=exact-game-core rustc "${flags[@]}" -Lnative="$out" -lstatic=archive --test record.rs -o record
./record --test-threads=1 > record.log 2>&1 || { cut -c1-240 record.log | tail -50; exit 1; }
tail -3 record.log
