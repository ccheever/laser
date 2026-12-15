"""Run kmutate in fresh copies of the group with the checked Pilot interpreter."""
from campaign import read_rows, check
import json, os, sys, runpy, subprocess
from pathlib import Path
from join import src, parts

target = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'sources-mutation'
target.mkdir(exist_ok=True, parents=True)
env = dict(os.environ, CARGO_PROFILE_RELEASE_LTO="false", CARGO_TARGET_DIR=str(target), TMPDIR=str(target))
manifest = src.parents[4] / 'Cargo.toml'
cmd = ['cargo','build','--manifest-path',str(manifest),'--release','--offline','--locked',
       '--message-format=json','-p','laser-pilot','-p','laser-ir','-p','laser-syntax']
build = subprocess.run(cmd,env=env,check=True,text=True,stdout=subprocess.PIPE)
args = []
for record in map(json.loads,build.stdout.splitlines()):
    if record['reason']!='compiler-artifact': continue
    for filename in record['filenames']:
        if filename.endswith('.rlib'):
            args.extend(['--extern',record['target']['name']+'='+filename,
                         '-L','dependency='+str(Path(filename).parent)])
runner = target / 'pilot'
subprocess.run(['rustc','--edition=2024','-O',src/'oracle/pilot.rs','-o',runner,*args],env=env,check=True)
lead = runpy.run_path(str(src.parent/'oracle/join.py'))['library']()
(target/'foundation').write_text(lead)
cmd = 'python3 -B oracle/mutant.py'
env['CL_RUNNER']=str(runner)
stems=sys.argv[1:] or parts
rows=[]
for stem in stems:
    assert stem in parts
    out = target/(stem+'.tsv')
    out.unlink(missing_ok=True)
    env['CL_STEM']=stem
    r=subprocess.run(['kmutate',stem+'.lsrk','--root','.', '--run',cmd,
        '--jobs',env.get('CL_JOBS','1'),'--max',env.get('CL_FAULTS','40'),'--out',out],env=env,cwd=src)
    if not out.exists():sys.exit(f'no results for {stem}')
    block=read_rows(out)
    if r.returncode!=int(any(t['result']=='SURVIVED' for t in block)):
        sys.exit(f'unexpected kmutate status for {stem}: {r.returncode}')
    rows.extend(block)
summary=check(rows,stems,exact=False)
if stems==parts:
    with (target/'kmutate.tsv').open('w') as stream:
        for i,stem in enumerate(parts):
            lines=(target/(stem+'.tsv')).read_text().splitlines(True)
            stream.writelines(lines[1 if i else 0:])
print(summary)
