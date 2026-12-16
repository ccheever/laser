"""The keys group owns the codec. Link its exact validators into sibling tests."""
from pathlib import Path
import re
from providers import functions

ROOT = Path(__file__).resolve().parents[1]


def codec():
    data = (ROOT/'vendor/game/data/text.lsrk').read_text()
    base = (ROOT/'vendor/base/text.lsrk').read_text()
    keys = ROOT/'keys'
    builder = (keys/'builder.lsrk').read_text()
    prepared = (keys/'prepared.lsrk').read_text()
    return '\n'.join([
        'from "types.lsrk" import RcPreparedKeys',
        re.search(r'^const GD_NONE:.*$', data, re.M)[0],
        re.search(r'^const RC_KEYS_FULL:.*$', builder, re.M)[0],
        functions(base,['base_scalar','base_validate','base_compare']),
        functions(data,['gd_utf8','gd_copy']),
        functions(builder,['rc_keys_copy']),
        functions((keys/'keys.lsrk').read_text(),['rc_key_offset','rc_key_less','rc_bundle_end']),
        functions((keys/'keyed.lsrk').read_text(),['rc_key_commit']),
        prepared.split('\n',1)[1],
    ])


def modules():
    return {**{name:(ROOT/'shared'/name).read_bytes() for name in
               ('registered.lsrk','slots.lsrk')},'key_codec.lsrk':codec().encode()}


def inputs():
    contracts = ROOT/'shared/contracts'
    return {**modules(),
            **{name:(contracts/name).read_bytes() for name in
               ('types.lsrk','key_sessions.lsrk','key_sessions_test.lsrk')},
            'wasm.js':(ROOT/'oracle/schedule/wasm.js').read_bytes()}


def receipt(rows):
    from hashlib import sha256
    import os
    sources = {**inputs(),'key_contract.py':Path(__file__).read_bytes(),
               'key_sessions.tsv':rows}
    return dict(compiler=os.environ['K_PIN'], jobs=1, limit=40,
                inputs={k:sha256(v).hexdigest() for k,v in sorted(sources.items())})


def verify():
    import json
    lib = ROOT/'shared/contracts'
    lines = (lib/'samples.tsv').read_bytes().splitlines(keepends=True)
    rows = lines[0]+b''.join(s for s in lines[1:] if s.startswith(b'key_sessions.lsrk\t'))
    assert rows.count(b'\n')>1
    assert receipt(rows)==json.loads((lib/'key_sessions.json').read_text()), 'rerun key_contract.py'


if __name__=='__main__':
    import json
    import subprocess
    import sys
    work=Path(sys.argv[1]).resolve()
    stage=work/'input'
    stage.mkdir(parents=True)
    for name,source in inputs().items():
        (stage/name).write_bytes(source)
    out=work/'key_sessions.tsv'
    fast=('. "$LANE_ROOT/lane-env.sh" && "$LASER" build key_sessions_test.lsrk '
          '--target=wasm32 --lean --release -o tests.wasm && node wasm.js')
    run=fast+' && "$LASER" test key_sessions_test.lsrk --native-timeout-ms 3600000'
    subprocess.run(['kmutate','key_sessions.lsrk','--root','.','--fast',fast,
                    '--run',run,'--max','40','--jobs','1','--out',out],cwd=stage,check=True)
    for name,source in inputs().items():
        assert (stage/name).read_bytes()==source
    sample = bytearray()
    for line in out.read_bytes().splitlines():
        fields = line.split(b'\t')
        sample.extend(b'\t'.join(fields[i] for i in (0,1,3,4,5))+b'\n')
    (work/'samples.tsv').write_bytes(sample)
    (work/'key_sessions.json').write_text(json.dumps(receipt(sample),indent=2)+'\n')
