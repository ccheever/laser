# Larger corpus cases require a larger stack for their fixed fixture arrays.
if [[ $(ulimit -s) != unlimited && $(ulimit -s) -lt 16384 ]]; then ulimit -s 16384; fi
for batch in cases[0-9]*.lsrk; do
  report="${batch%.lsrk}.json"
  cat norm.lsrk "$batch" >replay.lsrk
  "$LASER" test replay.lsrk --pilot-fuel 500000000 --json >"$report" 2>&1 || { head -c 1200 "$report"; exit 1; }
  python3 -c 'import json,sys;r=json.load(open(sys.argv[1]));assert r["ok"] and r["passed"]>0;print(sys.argv[1],r["passed"],r["elapsed_ms"])' "$report"
done
