python3 -B "$group_src/oracle/harvest.py"
export CS_CAPTURE="$PWD/inputs"
(cd work && cargo test --offline --locked -p contract-syntax) > harvest.log 2>&1 || { tail -60 harvest.log; exit 1; }
LC_ALL=C sort -u inputs > unique
wc -l inputs unique
