# Run in a finished check directory, with TMPDIR set to that directory.
(
  cd work
  export CARGO_ENCODED_RUSTFLAGS=$'-L\x1f'"dependency=$TMPDIR"$'\x1f--extern\x1f'"format_ffi=$TMPDIR/libformat_ffi.rlib"
  export CARGO_ENCODED_RUSTDOCFLAGS="$CARGO_ENCODED_RUSTFLAGS"
  cargo test --offline --locked --no-fail-fast -p contract-lower
) >lower.log 2>&1 || { tail -60 lower.log; exit 1; }
python3 - <<'PY'
from pathlib import Path
import json,os,re,subprocess
log=Path('lower.log').read_text()
results=re.findall(r'test result: ok. (\d+) passed; 0 failed; (\d+) ignored;',log)
assert results and 'Running tests/served_lowering.rs' in log
def command(*args):
    return subprocess.check_output(args,text=True).strip()
report=dict(command='cargo test --offline --locked --no-fail-fast -p contract-lower',
    compiler=re.search(r'git=(\w+)',command(os.environ['LASER'],'--version'))[1],
    rustc=command('rustc','--version'),exact3=os.environ['EXACT3_PIN'],
    passed=sum(int(n) for n,_ in results),ignored=sum(int(n) for _,n in results))
Path('lower.json').write_text(json.dumps(report,indent=2)+'\n')
print(report)
PY
