"""Run after ./check.sh. Reuse its release dependencies and staged source."""
import csv
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
import sys

work = Path(os.environ['CARGO_TARGET_DIR'])/'contract-session'
src = Path(__file__).resolve().parent/'kept.rs'
cli = work/'sdk/contract/cli'
env = dict(os.environ, TMPDIR=str(work), CARGO_MANIFEST_DIR=str(cli))
env.pop('EXACT_FORMA_RETENTION_VERIFY', None)
def build():
    artifacts = [json.loads(line) for line in (work/'cargo.log').read_text().splitlines()
                 if line.startswith('{')]
    deps = {}
    for a in artifacts:
        if a['reason'] != 'compiler-artifact' or a['profile']['opt_level'] != '3':
            continue
        for lib in a['filenames']:
            if lib.endswith('.rlib'):
                deps[a['target']['name']] = lib
                if a['target']['name'] == 'contract':
                    features = a['features']
                    edition = a['target']['edition']
    opts = ['rustc','-O','-C','codegen-units=1','-C','panic=abort']
    search = (work/'deps.args').read_text().split('--extern')[0].splitlines()
    search += ['-L','dependency='+str(work),'-L','native='+str(work)]
    names = (cli/'Cargo.toml').read_text().split('[dependencies]')[1].split('[dev-dependencies]')[0]
    externs = []
    for name in re.findall(r'^([\w-]+) =', names, re.M):
        key = name.replace('-','_')
        externs += ['--extern',key+'='+deps[key]]
    candidate = work/'libcontract_kept.rlib'
    subprocess.run(opts+['--edition='+edition,'--crate-type=rlib','--crate-name=contract',
                   cli/'src/lib.rs',*search,*externs,'--extern','session_bindings='+str(work/'libsession_bindings.rlib'),
                   *(arg for f in features for arg in ('--cfg','feature="'+f+'"')),'-o',candidate],
                   env=env,cwd=work,check=True)
    for name, lib in [('rust',deps['contract']),('adapter',candidate)]:
        subprocess.run(opts+['--edition=2024','-A','dead_code',src,*search,
                           '--extern','contract='+str(lib),'-o',bins[name]],env=env,cwd=work,check=True)


assert sys.argv[1:] in ([], ['--repeat'])
bins = {name: work/('kept-'+name) for name in ('rust','adapter')}
if not sys.argv[1:]:
    build()
with tempfile.TemporaryDirectory(dir=work) as root:
    traces = []
    for verify in [False,True]:
        results = []
        for name, exe in bins.items():
            run_env = dict(env, EXACT_FORMA_RETENTION_VERIFY='1') if verify else env
            result = subprocess.check_output([exe],env=run_env,cwd=root,text=True)
            (work/f'kept-{name}-{verify}.log').write_text(result)
            results.append(result.splitlines())
        assert len(results[0]) == len(results[1]) == 30
        for expected, actual in zip(*results):
            assert expected == actual, (verify, expected, actual)
        traces.append('\n'.join(results[0]).replace(root, '$APP')+'\n')
        print('30 matching public results, verification',verify,flush=True)
    assert traces[0] == traces[1]
    (work/'kept-trace.txt').write_text(traces[0])
    sample = 'bench-kept-repeat.csv' if sys.argv[1:] else 'bench-kept.csv'
    with (work/sample).open('w') as out:
        writer = csv.writer(out,lineterminator='\n')
        writer.writerow(['pair','order','arm','turns','ns','peak_rss_bytes'])
        for i in range(11):
            for order,name in enumerate(list(bins)[::1 if i%2==0 else -1]):
                result = subprocess.run(['/usr/bin/time','-l',bins[name],'time'],
                                        env=env,cwd=root,text=True,capture_output=True,check=True)
                peak = int(re.search(r'(\d+)\s+maximum resident set size',result.stderr)[1])
                writer.writerow([i+1,order+1,name,200,int(result.stdout),peak])
