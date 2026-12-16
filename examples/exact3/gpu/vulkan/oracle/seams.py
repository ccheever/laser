"""Build the shared K graph as imported modules and execute its public tests."""
from pathlib import Path
import csv,json,os,re,shutil,subprocess,hashlib
root=Path(__file__).resolve().parents[1]
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def inventory():
    rows=list(csv.DictReader((root/'SEAMS.tsv').open(),delimiter='\t'))
    assert len({r['seam'] for r in rows})==len(rows)
    ledgers=[root/'coverage.csv',*root.glob('*/coverage.csv')]
    claims={r['rust_path']:r for p in ledgers for r in csv.DictReader(p.open())}
    counts=[]
    waiting=set()
    for r in rows:
        files=r['rows waiting'].split(',')
        assert len(files)==len(set(files)) and r['state'] in ('adopted','published','open')
        size=sum(int(claims[f]['rust_lines']) for f in files)
        assert size==int(r['lines waiting'])
        counts.append(size)
        waiting.update(files)
    assert counts==sorted(counts,reverse=True)
    assert {p for p,r in claims.items() if r['status']=='partial'}<=waiting
    return [r['seam'] for r in rows if r['state']!='open']

def stage(folder):
    imports=[]
    for name in inventory():
        file=root/'shared'/(name+'.lsrk')
        shutil.copyfile(file,folder/file.name)
        public=re.findall(r'^pub (?:fn|record) (\w+)',file.read_text(),re.M)
        imports.append(f'from "{file.name}" import '+', '.join(public))
    return '\n'.join(imports)+'\n'

def check():
    from seam_sweep import campaign
    names=inventory()
    folder=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'vulkan_seams'
    folder.mkdir(exist_ok=True)
    shutil.copyfile(root/'shared.lsrk',folder/'shared.lsrk')
    shutil.copyfile(root/'oracle/wasm.cjs',folder/'wasm.cjs')
    stage(folder)
    tests=[];imports={};evidence={}
    for n in names:
        src=root/'shared'/(n+'.lsrk')
        test=root/'shared'/(n+'_tests.lsrk')
        for line in test.read_text().splitlines():
            if line.startswith('from '):
                mod,symbols=line.split(' import ')
                imports.setdefault(mod,set()).update(symbols.split(', '))
            else: tests.append(line)
        evidence[n]=dict(source=sha(src),test=sha(test))
    header=[m+' import '+', '.join(sorted(syms)) for m,syms in imports.items()]
    source='\n'.join(header+tests)+'\n'
    (folder/'verify.lsrk').write_text(source)
    commands=[]
    def run(args,name):
        cmd=['$LASER' if a==os.environ['LASER'] else a for a in args]
        r=subprocess.run(args,cwd=folder,text=True,capture_output=True)
        commands.append(dict(command=' '.join(cmd),exit=r.returncode))
        (folder/(name+'.log')).write_text(r.stdout+r.stderr)
        if r.returncode:raise SystemExit((r.stdout+r.stderr)[-1800:])
        return r.stdout
    laser=os.environ['LASER']
    result=json.loads(run([laser,'test','verify.lsrk','--json'],'native'))
    import laser_report
    laser_report.check(result,'verify.lsrk')
    assert result['ok'] and len(result['arms'])==3 and result['passed']==source.count('pub fn test_')
    log=run([laser,'build','verify.lsrk','--target=wasm32','--release','--lean'],'wasm')
    wasm=int(run(['node','wasm.cjs','verify.wasm'],'node'))
    assert wasm==result['passed']
    for name in names:
        if campaign(name) is False:raise SystemExit(name+' mutation survived')
    data=dict(compiler=os.environ['K_PIN'],exact3=os.environ['EXACT3_PIN'],modules=evidence,commands=commands,
              tests=wasm,arms=result['arms'],wasm=wasm,contracts=source.count('pub fn reject_'),
              wasm_lean=list(map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())),
              sweeps_sha256=sha(root/'shared/sweeps.json'))
    (root/'shared/evidence.json').write_text(json.dumps(data,indent=2)+'\n')
    print('Verified',len(names),'shared modules and',wasm,'tests on native O3, ASan/UBSan, Pilot and wasm32',flush=True)
if __name__=='__main__':check()
