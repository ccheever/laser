"""Run at most two Wasm vector replays per file concurrently."""
from collections import defaultdict
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

assets = Path(__file__).resolve().parents[1]
root = assets.parent
sys.path.insert(0, str(root/'oracle'))
from providers import gpu_rows

cases = {
    'ranges': (),
    'catalog': (),
    'dispatch': (),
    'cache': ('cache', 'cache_loan'),
    'views': ('users','drawn','assets_users_retry','assets_visits'),
    'world': ('assets_world','assets_world_limits','assets_world_reject','assets_world_space'),
    'geometry': ('layout','shape','asset_guard'),
    'sampler': ('sampler',),
    'layers': ('layer','pixels','asset_limits','assets_windows'),
    'queue': ('queue','assets_queue','assets_upload'),
}


def fixture(name):
    if name=='dispatch':
        from adopt import registered,body
        prefix=(root/'types.lsrk').read_text()+'\n'+registered()+'\n'
        for path in [assets/'catalog.lsrk',root/'shared/contracts/writer.lsrk',root/'shared/contracts/passes.lsrk']:
            prefix+=body(path.read_text())+'\n'
        return prefix,(assets/'oracle/dispatch_test.lsrk').read_text()
    if name=='catalog':
        from adopt import registered
        prefix=(root/'types.lsrk').read_text()+'\n'+registered()+'\n'
        return prefix, (assets/'oracle/catalog_test.lsrk').read_text()
    if name=='ranges':
        from adopt import extra
        prefix=(root/'types.lsrk').read_text()+'\n'+extra(['reach'])+'\n'
        return prefix, (assets/'oracle/ranges_test.lsrk').read_text()
    tables = defaultdict(list)
    for line in (assets/'oracle/vectors.txt').read_text().splitlines():
        key, *words = line.split()
        if key in cases[name]:
            tables[key].append(b''.join(int(i).to_bytes(4,'little') for i in words))
    replay = (assets/'oracle/replay.lsrk').read_text()
    tests = [m[0] for m in re.finditer(r'^(?:pub )?fn (?:rc_case_|test_rc_)(\w+)\(.*?\n(?:\t.*\n)+',replay,re.M)
             if m[1] in cases[name]]
    assert len(tests)==len(cases[name])
    for key,rows in tables.items():
        for offset in range(0,len(rows),96):
            literal=''.join('\\x%02x'%b for b in b''.join(rows[offset:offset+96]))
            tests.append(f'''
pub fn test_rc_{key}_{offset}() -> bool:
\tfacets no_gc, fuel
\tlet v=b"{literal}"
\tvar at: u32=0
\twhile at<v.len:
\t\tlet n=v.read_u32_le(at)
\t\tif n<4 or n>v.len-at: return false
\t\tif not rc_case_{key}(v.tail(at+4).take(n-4)): return false
\t\tat+=n
\treturn true
''')
    prefix = ''
    if name in ('queue','layers','sampler'):
        prefix += gpu_rows()
    if name in ('queue','layers'):
        prefix += (root/'types.lsrk').read_text()
    if name=='world':
        prefix += (assets/'views.lsrk').read_text()+'\n'
    if name=='cache':
        prefix += (assets/'geometry.lsrk').read_text()
    if name=='queue':
        prefix += re.sub('^from .*','',(assets/'layers.lsrk').read_text(),flags=re.M)
    return prefix, '\n'.join(tests)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def run(name, sweep):
    prefix, suffix = fixture(name)
    filename = name+'.lsrk'
    setup='if [ -n "$CHECK_ENV" ]; then . "$CHECK_ENV"; fi; '
    if not sweep:
        # Check the exact archived setup as well as the test command.
        # Historical setup text is metadata and is never executed.
        archived=json.loads((assets/'oracle/sweeps'/(name+'.json')).read_text())
        original=archived['command'].split('cat prefix',1)[0]
        assert original==setup or digest(original.encode())=='e85ac04352dd45d27fbca8c692cd364e7f7d4b76a73b3d5e05a6ecd8b5b777c6'
        setup=original
    command = (setup+
               'cat prefix > tests.lsrk && sed "/^from /d" '+filename+' >> tests.lsrk && '
               'cat suffix >> tests.lsrk && "$LASER" build tests.lsrk --target=wasm32 --lean -o tests.wasm && node wasm.js')
    stamp = dict(compiler=os.environ['LASER_PIN'], prefix=digest(prefix.encode()), tests=digest(suffix.encode()),
                 source=digest((assets/filename).read_bytes()), command=command,
                 runner=digest((root/'oracle/schedule/wasm.js').read_bytes()))
    folder = assets/'oracle/sweeps'
    report = folder/(name+'.tsv')
    receipt = folder/(name+'.json')
    full = command + ' && "$LASER" test tests.lsrk --json --native-timeout-ms 3600000'
    if sweep or 'full' in json.loads(receipt.read_text()):
        stamp.update(full=full)
    if sweep:
        folder.mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
            stage = Path(tmp)
            (stage/'prefix').write_text(prefix)
            (stage/'suffix').write_text(suffix)
            shutil.copyfile(assets/filename,stage/filename)
            shutil.copyfile(root/'oracle/schedule/wasm.js',stage/'wasm.js')
            proc = subprocess.run(['kmutate',filename,'--root','.', '--max','40','--jobs','2',
                            '--fast',command,'--run',full,'--out',str(report)],cwd=stage)
            assert proc.returncode in (0,1)
            if proc.returncode:
                assert report.exists() and 'SURVIVED' in report.read_text(), name
        stamp['result']=digest(report.read_bytes())
        receipt.write_text(json.dumps(stamp,indent=2)+'\n')
    else:
        stamp['result']=digest(report.read_bytes())
        assert stamp==json.loads(receipt.read_text()), name
    print(name, 'faults',len(report.read_text().splitlines())-1,flush=True)


if __name__ == '__main__':
    for name in sys.argv[1:] or cases:
        run(name, len(sys.argv)>1)
