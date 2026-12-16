set -eu
python3 "$FMT_GROUP/oracle/suite.py"
"$LASER" build suite.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_fmt_suite --wasm-ld-arg=-zstack-size=4194304 >suite.log
node "$FMT_GROUP/oracle/wasm.js"
