#!/usr/bin/env bash
# Additional adversarial run using check.sh's freshly built native archive.
set -euo pipefail
cd "$(dirname "$0")/.."
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:+$LANE_ROOT/rust}}"
export CARGO_NET_OFFLINE=true CARGO_PROFILE_TEST_DEBUG=0 TMPDIR="$CARGO_TARGET_DIR/storage/tmp"
python3 -B - <<'PY'
import json,re,sys
from pathlib import Path
sys.path.insert(0,'oracle')
import check as c,integrate,selected,sweep
if not __debug__: raise RuntimeError("Assertions required")
dest,entries=integrate.install(c.work,'storage',lambda _: c.overlay('discard'),c.tree)
api=dest/'loop/src/hourly/storage_ffi.rs'
text=api.read_text()
for name in entries:
    prefix=f'if std::env::var("LO_STORAGE_ANSWER").as_deref()==Ok("{name}") {{'
    call,=re.findall(r'let answer=(binding::'+name+r'\([^;]*\));',text)
    assert text.count(prefix)==1
    # Keep the real K call. The selected branch now consumes its result
    # locally, then returns the independently computed Rust answer.
    text=text.replace(prefix,prefix+f'\n            let _discarded={call}.unwrap();')
    wrong='!value' if name=='lo_storage_same_volume' else 'value.wrapping_add(1)'
    use=f'let answer={call};'
    text=text.replace(use,use+f'''
        #[cfg(test)]
        let answer=if std::env::var("LO_STORAGE_PERTURB").as_deref()==Ok("{name}") {{
            answer.map(|value| {wrong})
        }} else {{ answer }};
    ''')
api.write_text(text)
args=c.cargo+['--config','profile.test.package.exact-loop.codegen-units=10','--lib',
              '--no-run','--message-format=json']
log=c.run(args,dest)
binary,=[j['executable'] for j in map(json.loads,log.splitlines())
         if j.get('executable') and j['target']['name']=='exact_loop']
contract='hourly::storage_ffi::storage_contract'
cmd=[binary,'--exact',contract]
assert integrate.cases(c.run(cmd,dest))==[contract]
for name in entries:
    output=c.run(cmd,dest,True,LO_STORAGE_ANSWER=name)
    assert contract in output and '1 failed' in output and 'missing K result' in output,output
    output=c.run(cmd,dest,True,LO_STORAGE_PERTURB=name)
    assert contract in output and '1 failed' in output and 'assertion' in output and 'missing K result' not in output,output
    print('Rejected discard and changed return',name,flush=True)
result=dict(inputs=sweep.fingerprint(),script=selected.digest(Path('oracle/discard.sh')),
            command='bash oracle/discard.sh',baseline=contract,discarded=entries,perturbed=entries)
Path('discard.json').write_text(json.dumps(result,indent=2)+'\n')
PY
