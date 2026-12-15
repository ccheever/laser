# Use the crate's lexer-boundary recorder. The answers below come from
# the unmodified release rlib, never from the instrumented build.
mkdir -p capture
(
  cd capture
  python3 -B "$group/../oracle/harvest.py" setup
  export CS_CAPTURE="$PWD/harvest.bin"
  export RUST_TEST_THREADS=2
  (cd work && cargo test --offline --locked -p contract-syntax) > harvest.log 2>&1 || { tail -60 harvest.log; exit 1; }
  python3 -B "$group/../oracle/harvest.py" collect | tee capture.log
)
