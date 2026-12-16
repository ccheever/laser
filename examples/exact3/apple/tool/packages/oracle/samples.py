"""Target only the relevant Rust vectors before paying for the native replay."""
from pathlib import Path
import csv,hashlib,json,os

kinds={
    "package_job":"job",
    "providers":"providers",
    "registry":"registry",
    "staging":"stage",
    "compiler_job":"reuse",
    "sdk_store":"sdk_store",
    "requested":"requested",
    "reuse":"driver flags host sdk_directory",
    "directory":"walk directory",
    "layout":"views adapter resolve",
    "interfaces":"interfaces",
    "routes":"route_source url_schemes",
    "schema":"views adapter",
    "sdk":"graph manifest sdk_store",
    "provider":"resolve",
}
def fast(source,tests,names,work,laser,run):
    module=os.environ["AT_SWEEP_FILE"]
    selected=kinds.get(module," ".join(names)).split()
    subset=[t for t,k in zip(tests,names) if k in selected]
    assert subset
    for name in {
        "providers":["provider_bounds"],"package_job":["job_bounds"],
        "staging":["image_bounds"],"sdk_store":["sdk_bounds"],"compiler_job":["command_bounds"],
        "requested":["requested_bounds"],
        "directory":["loans","live_bounds"],"interfaces":["loans","live_bounds"],
        "schema":["loans","live_bounds"],"sdk":["loans","live_bounds","sdk_bounds"],
        "provider":["live_bounds","provider_bounds"],"reuse":["loans"],"routes":["refusals"],
    }.get(module,[]):
        subset.append(Path("oracle",name+".lsrk").read_text())
    replay="\n".join(subset)
    (work/"quick.lsrk").write_text(source+"\n"+replay.replace("pub fn test_","@export_abi\npub fn test_"))
    run([laser,"build","quick.lsrk","--target=wasm32","--release","--lean","-o","quick.wasm"])
    print(run(["node",Path("oracle/wasm.js").resolve(),"quick.wasm",str(replay.count("pub fn test_"))]))

def hashes():
    files=[Path(p) for p in Path('order').read_text().splitlines()]
    files+=list(map(Path,['../types.lsrk','../oracle/projections.py','oracle/graph.py','order','check.sh','oracle/sweep.sh','oracle/wasm.js']))
    files+=[Path('oracle',n+'.py') for n in ('check','samples','interfaces','directory','decisions','reference')]
    files+=list(Path('oracle').glob('*.lsrk'))
    files+=[Path('oracle',n+'.tsv') for n in ('vectors','images','stage','driver','paths','ownership')]
    return {str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(set(files))}

def record():
    out=Path('oracle/audit-samples')
    rows={}
    latest=Path('oracle/seam-samples')
    previous=json.loads((out/'previous.json').read_text())
    for name in kinds:
        file=latest/(name+'.tsv')
        if name in previous['files'] and name not in ('provider','directory'):
            file=out/(name+'.tsv')
            assert previous['inputs'][name+'.lsrk']==hashlib.sha256(Path(name+'.lsrk').read_bytes()).hexdigest()
            assert previous['files'][name]['sample_sha256']==hashlib.sha256(file.read_bytes()).hexdigest()
        with file.open() as f:
            sample=list(csv.DictReader(f,delimiter='\t'))
        assert 0<len(sample)<=40 and all(r['file']==name+'.lsrk' for r in sample)
        rows[name]=dict(sample_sha256=hashlib.sha256(file.read_bytes()).hexdigest(),
                        refused=sum(r['result']=='refused' for r in sample),count=len(sample))
    return dict(compiler=os.environ['K_PIN'],inputs=hashes(),files=rows,
                provenance=hashlib.sha256((out/'inputs.json').read_bytes()).hexdigest())

def verify():
    prior=json.loads(Path("oracle/audit-samples.json").read_text())
    assert prior==record(),'Sweep inputs or results changed. Run oracle/sweep.sh on the affected files.'
    old=json.loads(Path('oracle/steer-mutations.json').read_text())
    for p in Path('order').read_text().splitlines():
        if p.startswith(('vendor/','../')) or Path(p).stem in kinds: continue
        assert hashlib.sha256(Path(p).read_bytes()).hexdigest()==old[p]['sha256'],p
    return prior['files']

if __name__=='__main__':
    Path('oracle/audit-samples.json').write_text(json.dumps(record(),indent=2)+'\n')
