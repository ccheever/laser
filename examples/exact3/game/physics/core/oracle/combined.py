"""Collect test inputs exercised by the extended checks without crediting skipped cases."""
import json,os,re
from pathlib import Path

def runtime(e):
    def load(path):return json.loads(Path(path).read_text())
    observed=load('oracle/observed.json')
    assert observed['source_sha256']==e['source_sha256']
    e['observed']={k:dict(command=observed[k]['command'],threads=len(observed[k]['calls']),
         totals=observed[k]['totals'],files=observed[k].get('observed_files',[])) for k in ['core','sources','2d','3d','profile','entries']}
    for key in ('grid','products'):
        e['observed'][key]={dim:{k:row[k] for k in ('build','manifest_sha256','trajectories','bytes','tests')}
                           for dim,row in observed[key].items()}
    e['observed']['compile']=observed['compile']
    e['observed']['SWEEP_CASES']=observed['SWEEP_CASES']
    e['observed']['bypasses']=len(observed['bypasses'])
    e['observed']['flipped']=sorted(observed['flipped'])
    e['observed']['flip_failures']=sum(bool(v['exit']) for v in observed['flipped'].values())
    e['observed']['flip_downstream']=len(observed['flipped'])-e['observed']['flip_failures']
    e['observed']['substitution']=observed['substitution']

def collect():
    def load(path):return json.loads(Path(path).read_text())
    e=load('evidence.json')
    full,extra,fixtures=[load('oracle/'+file+'.json') for file in ('extended','supplement','fixtures')]
    assert all(data['source_sha256']==e['source_sha256'] for data in (full,extra,fixtures))
    drawn=load('oracle/drawn.json')
    assert drawn['source_sha256']==e['source_sha256']
    e['drawn_kept']={k:dict(command=drawn[k]['command'],matched=drawn[k]['matched'],
        stock=drawn[k]['stock']['totals'],overlay=drawn[k]['overlay']['totals'],
        failed=[f[0] for f in drawn[k]['overlay']['failures']]) for k in ['2d','3d']}
    runtime(e)
    e['supplement']=extra
    e['fixtures']=fixtures
    for dim in ('2d','3d'):
        row=full[dim]
        checks=[row,*row['additional'].values(),extra[dim],*fixtures[dim].values()]
        names={name.split('::')[-1] for key in ('grid','products')
               for name,status in e['observed'][key][dim]['tests'] if status=='ok'}
        for result in checks:
            if result['matched']:
                for name,state in result['overlay']['tests']:
                    if state=='ok':names.add(name.split('::')[-1])
        cases={}
        for path in sorted((Path(os.environ['RUST_TREE'])/'game/physics/core/tests/shared').glob('*.rs')):
            tests=re.findall(r"#\[test\](?:(?!#\[test\]).)*?fn (\w+)\(",path.read_text(),re.S)
            if tests and set(tests)<=names:cases[path.name]=tests
        e['full_suites'][dim]['cases']=cases
    Path('evidence.json').write_text(json.dumps(e,indent=2)+'\n')
if __name__=='__main__':collect()
