"""Recheck only the survivors, against additional boundary vectors."""
import csv,json,os,shutil,subprocess,sys,tempfile
from pathlib import Path
from assembly import assemble
from stage import stage_process
from change import script
from edges import digest

def inputs(key):
    return digest([Path('oracle/environment_retest.py'),Path('oracle',key+'_edges.js'),Path('oracle/changed',key+'.tsv'),Path('mutation-survivors.tsv')])

def retest(key,work,mutate):
    source=Path(key+'.lsrk')
    js=script(key)+Path('oracle',key+'_edges.js').read_text()
    def run(path):
        return subprocess.run(['node','-',path],input=js,text=True,capture_output=True,timeout=60)
    if not mutate:
        base=run(work/'art.wasm')
        assert base.returncode==0,base.stderr[:600]
        saved=json.loads(Path('oracle/changed',key+'-edges.json').read_text())
        assert saved['inputs']==inputs(key)
        return {tuple(row) for row in saved['refused']}
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        folder=Path(tmp)
        stage_process(folder)
        for path in Path('vendor/base').glob('*.lsrk'): shutil.copy(path,folder)
        def build(text):
            (folder/'artifacts.lsrk').write_text(assemble(source,text))
            wasm=folder/'probe.wasm'
            subprocess.run([os.environ['LASER'],'build','artifacts.lsrk','--target=wasm32','--lean','--dev','-o',wasm],cwd=folder,check=True,stdout=subprocess.DEVNULL)
            return run(wasm)
        control=build(source.read_text())
        assert control.returncode==0,control.stderr[:500]
        assert key=='environment'
        refused=[]
        with open('mutation-survivors.tsv') as stream:
            equivalent={(int(r['line']),r['was'],r['became']) for r in csv.DictReader(stream,delimiter='\t') if r['file']==source.name}
        with open('oracle/changed/'+key+'.tsv') as stream:
            for r in csv.DictReader(stream,delimiter='\t'):
                if r['result']!='SURVIVED': continue
                i=int(r['line'])-1
                lines=source.read_text().splitlines(keepends=True)
                old=lines[i]
                if (i+1,r['was'],r['became']) in equivalent: continue
                assert old.strip()==r['source'] and r['was'] in old,r
                # The raw report has no column. Refuse every possible
                # occurrence before crediting the single sampled change.
                for at in range(len(old)):
                    if not old.startswith(r['was'],at): continue
                    lines[i]=old[:at]+r['became']+old[at+len(r['was']):]
                    test=build(''.join(lines))
                    assert test.returncode==1 and ('AssertionError' in test.stderr or 'RuntimeError: unreachable' in test.stderr),(r,test.stderr[:400])
                refused.append([i+1,r['was'],r['became']])
        (work/(key+'-edges.json')).write_text(json.dumps(dict(inputs=inputs(key),refused=refused),indent=2)+'\n')
        print(refused)
if __name__=='__main__': retest(sys.argv[1],Path(os.environ['CARGO_TARGET_DIR'])/'artifacts',True)
