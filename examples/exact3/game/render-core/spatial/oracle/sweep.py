"""Replay the committed Rust answers in each isolated kmutate copy."""
import collections
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

group = Path.cwd()
root = Path(os.environ.get('RC_SPATIAL_PARENT',group.parent))
sys.path.insert(0,str(root/'oracle'))
from group import source
from providers import pose_math


def text():
    parts = [(root/'types.lsrk').read_text(), pose_math(True),
             (root/'storage/endpoints.lsrk').read_text()]
    parts.extend((group/name).read_text() for name in Path('sources.order').read_text().split())
    return re.sub(r'^from .*','', '\n'.join(parts), flags=re.M)


def replay():
    tables = collections.defaultdict(list)
    for line in Path('oracle/vectors.txt').read_text().splitlines():
        name,*values = line.split()
        tables[name].append(b''.join(int(i).to_bytes(4,'little') for i in values))
    tests = [text(), Path('oracle/replay.lsrk').read_text()]
    for name,rows in tables.items():
        tests.append(f'''
pub fn rc_replay_{name}(v: Slice[u8]) -> bool:
	facets no_gc, fuel
	var at: u32=0
	while at<v.len:
		let n=v.read_u32_le(at)
		if n<4 or n>v.len-at: return false
		if not rc_case_{name}(v.tail(at+4).take(n-4)): return false
		at+=n
	return true''')
        for i in range(0,len(rows),96):
            blob = ''.join('\\x%02x'%x for x in b''.join(rows[i:i+96]))
            tests.append(f'''
pub fn test_rc_{name}_{i}() -> bool:
	facets no_gc, fuel
	return rc_replay_{name}(b"{blob}")''')
    Path('tests.lsrk').write_text('\n'.join(tests)+'\n')
    subprocess.run([os.environ['LASER'],'build','tests.lsrk','--release','--lean',
                    '--target=wasm32','-o','tests.wasm'],check=True,stdout=subprocess.DEVNULL)
    subprocess.run(['node',root/'oracle/schedule/wasm.js'],check=True)


def sweep():
    assert text()==source(group)
    files = Path('sources.order').read_text().split()
    inputs = [text().encode(),os.environ['K_PIN'].encode()]
    for p in [Path(__file__),Path('oracle/vectors.txt'),Path('oracle/replay.lsrk'),
              root/'oracle/schedule/wasm.js',root/'oracle/providers.py',root/'oracle/group.py']:
        inputs.append(p.read_bytes())
    key = hashlib.sha256(b'\0'.join(inputs)).hexdigest()
    work = Path(tempfile.mkdtemp(dir=os.environ['CARGO_TARGET_DIR'],prefix='spatial_sweep.'))
    os.environ.update(TMPDIR=str(work),RC_SPATIAL_PARENT=str(root))
    print('Sweep logs in',work,flush=True)
    record = Path('oracle/sweeps.json')
    results = json.loads(record.read_text()) if record.exists() else {}
    for name in files:
        if len(sys.argv)>2 and name not in sys.argv[2:]:
            continue
        report = Path('oracle/sweeps')/(name+'.tsv')
        report.parent.mkdir(exist_ok=True)
        if report.exists() and results.get(name)==[key,hashlib.sha256(report.read_bytes()).hexdigest()]:
            print(name, 'matched cached hashes',flush=True)
            continue
        cmd = 'source "$LANE_ROOT/lane-env.sh" && ' if os.environ.get('LANE_ROOT') else ''
        cmd += 'python3 oracle/sweep.py replay'
        tmp = work/report.name
        result = subprocess.run(['kmutate',name,'--root','.', '--run',cmd,
                                 '--max','40','--jobs',os.environ.get('SPATIAL_JOBS','2'),
                                 '--out',str(tmp)],text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        (work/(name+'.log')).write_text(result.stdout)
        print(name,result.returncode,result.stdout[-650:],flush=True)
        if not tmp.exists() or result.returncode not in (0,1):
            raise SystemExit(result.stdout)
        report.write_bytes(tmp.read_bytes())
        results[name]=[key,hashlib.sha256(report.read_bytes()).hexdigest()]
        record.write_text(json.dumps(results,indent=2,sort_keys=True)+'\n')


if __name__=='__main__':
    if sys.argv[1]=='replay': replay()
    else: sweep()
