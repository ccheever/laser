"""Exercise public imports as independent consumers with read-only source trees."""
from pathlib import Path
from hashlib import sha256
import csv,json,os,re,shutil,subprocess,sys,tempfile
from record import completed

root=Path('shared')
scratch=Path(os.environ['S'])/'shared-check'
scratch.mkdir(parents=True,exist_ok=True)
laser=os.environ['LASER']
pin=os.getenv('K_PIN') or os.environ['LASER_PIN']

def graph(entry):
    found={}
    def visit(p):
        if p.name in found:
            assert found[p.name]==p
            return
        found[p.name]=p
        for name in re.findall(r'^from "([^"]+)" import ',p.read_text(),re.M):
            visit(root/name)
    visit(entry)
    return found

def execute(wd,*args):
    return subprocess.check_output(args,cwd=wd,text=True).strip()

def sweep(wd,src,client):
    target=scratch/(src.stem+'.tsv')
    stage='if [ -n "${PC_ENV:-}" ]; then . "$PC_ENV"; fi; python3 shared_trial.py '+client
    args=['kmutate',src.name,'--root','.','--fast',stage,'--run',stage+' --full',
          '--max','40','--jobs','2','--seed','1','--timeout','120','--out']
    result=subprocess.run(args+[str(target)],cwd=wd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    print(result.stdout[:1200],flush=True)
    assert result.returncode in (0,1) and 'unchanged copy passed' in result.stdout
    rows=list(csv.DictReader(target.open(),delimiter='\t'))
    return dict(command=args+['$S/shared-check/'+target.name],rows=rows,
                possible=int(re.search(r'(\d+) possible faults',result.stdout)[1]))

def check(key,refresh):
    source=root/(key+'.lsrk')
    client='check_'+key+'.lsrk'
    sources=graph(root/client)
    assert source.name in sources
    for tool in ['shared_trial.py','shared.mjs']:sources[tool]=Path('oracle')/tool
    receipt=root/(key+'.json')
    inputs=dict(laser=pin,files={name:sha256(p.read_bytes()).hexdigest() for name,p in sources.items()})
    prior=json.loads(receipt.read_text()) if receipt.exists() else {}
    with tempfile.TemporaryDirectory(dir=scratch) as tmp:
        wd=Path(tmp)
        for name,p in sources.items():shutil.copyfile(p,wd/name)
        cases=re.findall(r'^pub fn (test_\w+)\(\)',sources[client].read_text(),re.M)
        assert cases and all(sources[client].read_text().count(name+'()')>=2 for name in cases)
        data=json.loads(execute(wd,laser,'test',client,'--json','--native-timeout-ms','3600000'))
        completed(data,client,len(cases))
        proof=dict(inputs=inputs,tests=cases,arms=data['arms'])
        for target in ['native64','wasm32']:
            result=json.loads(execute(wd,laser,'verify',client,'--target='+target,'--lean','--json'))
            assert result['ok'] and result['lean_certify_ok']
            proof[target]=dict(approved=result['lean_approved_sites'],total=result['lean_total_sites'])
        execute(wd,laser,'build',client,'--target=wasm32','--release','--lean','-o','suite.wasm')
        execute(wd,'node','shared.mjs','suite.wasm')
        print(key,len(cases),'passed',proof['native64'],proof['wasm32'],flush=True)
        if prior.get('inputs')==inputs:
            trial=prior['sweep']
        else:
            assert refresh,('refresh shared receipt for',key)
            trial=sweep(wd,source,client)
        proof['sweep']=trial
        if refresh:receipt.write_text(json.dumps(proof,indent=2)+'\n')
        else:assert prior==proof,key
        assert len(trial['rows'])==min(40,trial['possible'])
        for row in trial['rows']:
            assert row['file']==source.name
            assert row['result']=='refused' or (row['result']=='SURVIVED' and row.get('equivalence')),row

if __name__=='__main__':
    keys=[p.stem for p in sorted(root.glob('*.lsrk')) if not p.name.startswith('check_')]
    args=sys.argv[1:]
    refresh='--refresh' in args
    for key in [n for n in args if not n.startswith('--')] or keys:
        check(key,refresh)
