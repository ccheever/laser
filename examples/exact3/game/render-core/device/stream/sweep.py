"""Only reseed when the device trial or its K test graph changes."""
from hashlib import sha256
import csv
import io
import json
import os
from pathlib import Path
import subprocess
import sys

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[1]


def inputs():
    gpu=ROOT/'shared/vendor/gpu/device/shared'
    paths=[*(gpu/f for f in ('command.lsrk','shader_key.lsrk','handle.lsrk')),
           HERE/'module.lsrk', HERE/'module_test.lsrk',
           ROOT/'device/preparation.lsrk',ROOT/'oracle/schedule/wasm.js']
    return {p.name:p.read_bytes() for p in paths}


def stage(folder):
    folder.mkdir(parents=True)
    for name, data in inputs().items():
        (folder/name).write_bytes(data)


def receipt(data):
    parts={**inputs(),'sweep.py':Path(__file__).read_bytes(),'sample.tsv':data}
    return dict(compiler=os.environ['K_PIN'], jobs=1, limit=40,
                inputs={k:sha256(v).hexdigest() for k,v in sorted(parts.items())})


def samples(raw):
    # The encoder's local scratch always starts open and has 48 bytes.
    # Keep the defensive error path in case the provider's wire format grows.
    table = io.StringIO()
    out = csv.writer(table, delimiter='\t', lineterminator='\n')
    out.writerow(['file','line','was','became','result','reason'])
    code = (HERE/'module.lsrk').read_text().splitlines()
    rows = list(csv.DictReader(io.StringIO(raw.decode()), delimiter='\t'))
    assert len(rows)==40
    for row in rows:
        i = int(row['line'])
        assert row['file']=='module.lsrk' and row['was'] in code[i-1]
        reason = '-'
        if row['result']=='SURVIVED':
            assert code[i-1].strip()=='if result!=0: return result'
            assert (row['was'],row['became'])==('result!=0','false')
            reason = ('Fresh open stream at offset zero with 48 bytes. The two provider '
                      'commands need 24 or 48 bytes, so gd_open always succeeds.')
        else:
            assert row['result']=='refused'
        out.writerow(['device/stream/module.lsrk',i,row['was'],row['became'],row['result'],reason])
    return table.getvalue().encode()


def verify():
    data=(HERE/'sample.tsv').read_bytes()
    assert json.loads((HERE/'sample.json').read_text())==receipt(data)
    assert samples(data)==(HERE/'kmutate.tsv').read_bytes()
    return data.count(b'\trefused\t')


def collect(work):
    for name,data in inputs().items():
        assert (work/'input'/name).read_bytes()==data
    raw=(work/'sample.tsv').read_bytes()
    (work/'kmutate.tsv').write_bytes(samples(raw))
    (work/'sample.json').write_text(json.dumps(receipt(raw),indent=2)+'\n')


if __name__=='__main__':
    work=Path(sys.argv[1]).resolve()
    stage(work/'input')
    out=work/'sample.tsv'
    fast=('. "$LANE_ROOT/lane-env.sh" && "$LASER" build module_test.lsrk '
          '--target=wasm32 --release --lean -o tests.wasm && node wasm.js')
    run=fast+' && "$LASER" test module_test.lsrk --native-timeout-ms 3600000'
    result = subprocess.run(['kmutate','module.lsrk','--root','.','--fast',fast,'--run',run,
                    '--max','40','--jobs','1','--out',out], cwd=work/'input')
    assert result.returncode in (0,1)
    collect(work)
