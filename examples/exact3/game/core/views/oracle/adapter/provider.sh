python3 "$VIEWS/oracle/adapter/join.py"
"$LASER" build combined.lsrk --lean --release --target=native64 --emit-abi combined --static-lib libcombined.a > combined.log
python3 "$VIEWS/../tree/oracle/adapter/overlay.py"
