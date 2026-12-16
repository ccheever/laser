"""Mutate one unit against only its committed vectors and actual providers."""
from pathlib import Path
import hashlib
import os
import json
import shutil
import subprocess

def sweep(folder,env,pin,unit,preamble,tests):
    work=folder.parent/('mut-'+unit)
    work.mkdir(exist_ok=True)
    source=Path(unit+'.lsrk')
    shutil.copyfile(source,work/source)
    (work/'providers').write_text(preamble)
    (work/'tests').write_text(tests)
    if 'from "types.lsrk"' in preamble+source.read_text():
        shutil.copyfile('../types.lsrk',work/'types.lsrk')
    cmd='if [ -f "${LANE_ROOT:-}/lane-env.sh" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
    cmd+=f'cat {source} providers tests > survey.lsrk && "$LASER" test survey.lsrk --pilot-fuel 100000000 --json'
    digest=hashlib.sha256((pin+cmd).encode())
    for path in [Path(__file__),*sorted(work.iterdir())]:
        digest.update(path.read_bytes())
    key=digest.hexdigest()
    tsv=Path('oracle/'+unit+'.tsv')
    cache=tsv.with_suffix('.json')
    if cache.exists() and tsv.exists():
        last=json.loads(cache.read_text())
        if last['inputs']==key and last['results']==hashlib.sha256(tsv.read_bytes()).hexdigest():
            return last
    flags=['kmutate',source.name,'--root','.','--max','40','--jobs','2','--run',cmd,'--out',str(tsv.resolve())]
    p=subprocess.run(flags,cwd=work,env=env,text=True,capture_output=True)
    print(p.stdout[-500:],p.stderr[-500:],flush=True)
    if not tsv.exists() or 'seeded,' not in p.stdout: raise RuntimeError(p.stdout[-500:]+p.stderr[-500:])
    data=dict(inputs=key,results=hashlib.sha256(tsv.read_bytes()).hexdigest(),pin=pin,
              exit=p.returncode,summary=p.stdout.splitlines()[-1:])
    cache.write_text(json.dumps(data,indent=2)+'\n')
    return data

def survey(folder,env,pin,unit):
    import replay
    kinds={'images':'paths emit edges select plan','scene_headers':'scene','assets':'asset',
           'api':'api','vectors':'recipe swift','writer':'swift recipe','recipes':'recipe'}
    rows=[x for x in open('oracle/vectors.txt') if x.split()[0] in kinds[unit].split()]
    provs={'images':['../selection/properties.lsrk'],'scene_headers':[],'assets':[],
           'api':['vendor/base/text.lsrk','writer.lsrk'],
           'recipes':['../catalogue_inputs/recipe.lsrk','writer.lsrk'],
           'vectors':['vendor/base/text.lsrk','writer.lsrk'],
           'writer':['vendor/base/text.lsrk','../catalogue_inputs/recipe.lsrk','recipes.lsrk','vectors.lsrk']}
    sources='\n'.join(Path(p).read_text() for p in provs[unit])
    tests='\n'.join(replay.tests(rows))
    if unit=='assets': tests+='\n'+Path('oracle/edge.lsrk').read_text()
    return sweep(folder,env,pin,unit,'\n'+sources+'\n',tests)

if __name__=='__main__':
    import check,sys
    for unit in sys.argv[1:]:
        print(survey(check.folder,check.native,os.environ['K_PIN'],unit),flush=True)
