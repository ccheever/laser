"""Standalone owner. The six existing modules keep their pinned sweeps."""
import os, shutil, subprocess, sys, json, re, hashlib, csv, tempfile
from pathlib import Path
from fast import wasm

def stage(w):
    shutil.copy('receipts.lsrk',w)
    src=Path('history.lsrk').read_text()
    # An owner build can import types only. Share the original queue
    # implementation unchanged as a private helper in this build.
    core=Path('revisions.lsrk').read_text().split('pub fn cli_fs_issued',1)[1].split('@export_abi',1)[0]
    src=src.replace('owner CliFsHistory:', 'fn cli_fs_issued'+core+'owner CliFsHistory:')
    (w/'history.lsrk').write_text(src)
    return src

def cases():
    from vectors import lit
    checks=['pub fn test_cli_fs_oracle_history() -> bool:', '\tfacets fuel',
        '\tvar h: CliFsHistory=CliFsHistory()', '\tvar dst: FixedArray[u8,64]=fixed_new()',
        '\tif not h.start(name: b"42-a"): return false']
    for i,line in enumerate(Path('oracle/history.txt').read_text().splitlines()):
        slot,name=line.split()
        checks+=['\tif h.issue(slot: '+slot+',edit dst: dst.as_mut_slice())!='+str(len(name))+': return false',
            '\tif not dst.as_slice().eq_at(0,'+lit(name.encode())+'): return false']
        if slot!='0':
            checks.append('\tif h.select(id: '+lit(name.encode())+',consume: false)!='+slot+': return false')
    return Path('oracle/history_cases.lsrk').read_text()+'\n'+'\n'.join(checks+['\treturn true',''])

def generated(w,rust,run,report,count):
    source=(rust/'src/forma_serve.rs').read_text()
    ops=(rust/'src/forma_ops.rs').read_text()
    a=source.index('#[derive(Clone)]\nstruct Issued')
    b=source.index('/// The design',a)
    issue=source[source.index('        self.next += 1;'):source.index('        out["files"] = files_json(&files);',source.index('        self.next += 1;'))]
    writer=source[source.index('    fn writer(&self'):source.index('    /// The file a read names')]
    opt=ops[ops.index('pub(crate) fn optional('):ops.index('pub(crate) fn required(')]
    (w/'history_reference.rs').write_text(source[a:b]+opt+
        source[source.index('const ISSUED_LIMIT:'):].split(';',1)[0]+';\n'+
        '''struct Planned{files:Vec<(String,String,Vec<Op>)>}
struct Reference {
    issued:HashMap<String,Issued>,order:VecDeque<String>,session:String,next:u64,client:Option<String>
}
impl Reference {
    fn issue(&mut self, planned:&Planned, after:Vec<(String,String)>)->String{
'''+issue+'        id\n    }\n'+writer+'}\n')
    for f in ['oracle/adapter/history.rs','oracle/adapter/line.rs','oracle/generate.rs']:
        shutil.copy(f,w)
    [lib]=[f for line in (w/'link.rsp').read_text().splitlines() if line.startswith('-Ldependency=') and '/exact-forma/' in line
           for f in Path(line.split('=',1)[1]).glob('libexact_forma-*.rlib')]
    run(2,'rustc','--edition=2021','-O','@link.rsp','--extern','exact_forma='+str(lib),'generate.rs','-L','.','-lstatic=server','-lstatic=history','-o','generate')
    out=run(2,'./generate',str(count))
    lines=out.splitlines()
    assert '\n'.join(lines[:12])+'\n'==Path('oracle/history.txt').read_text()
    counts={s.split()[0]:int(s.split()[1]) for s in lines[12:]}
    print(counts,flush=True)
    assert len(counts)>=8 and all(x==count for x in counts.values())
    report['generated']=counts

def build(w,run):
    src=stage(w)
    run(1,os.environ['LASER'],'build','history.lsrk','--owner','CliFsHistory','--release','--lean','--emit-abi','history_abi','--static-lib','libhistory.a','--json')
    return src

def compare(w,run,report,src):
    tests=cases()
    (w/'history_tests.lsrk').write_text(src+'\n'+tests)
    run(2,os.environ['LASER'],'test','history_tests.lsrk','--json','--native-timeout-ms','3600000')
    replay=w/'history_wasm'
    replay.mkdir(exist_ok=True)
    shutil.copy('receipts.lsrk',replay)
    report['history_wasm']=wasm(replay,src,tests,lambda rung,*cmd:run(rung,*cmd,cwd=replay))

def sweep(pin):
    key=hashlib.sha256(pin.encode())
    for f in ['history.lsrk','receipts.lsrk','revisions.lsrk','oracle/history_cases.lsrk','oracle/history.txt',
              'oracle/history.py','oracle/fast.py','oracle/wasm.mjs','oracle/vectors.py','oracle/extended.py']:
        key.update(f.encode()+b'\0'+Path(f).read_bytes())
    base=Path('oracle/mutations/history')
    path=base.with_suffix('.json')
    dest=base.with_suffix('.tsv')
    if path.exists() and json.loads(path.read_text())['hash']==key.hexdigest():
        record=json.loads(path.read_text())
        assert record['table_hash']==hashlib.sha256(dest.read_bytes()).hexdigest()
        return record
    cmd=['kmutate','history.lsrk','--root','.','--seed','173','--max','40','--jobs','2',
         '--fast','python3 -B oracle/history.py fast','--run','python3 -B oracle/history.py test','--out',str(dest)]
    p=subprocess.run(cmd,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    print(p.stdout,flush=True)
    assert p.returncode in (0,1)
    rows=list(csv.DictReader(dest.open(),delimiter='\t'))
    assert len(rows)==40 and all(x['result'] in ('refused','SURVIVED') for x in rows)
    record=dict(hash=key.hexdigest(),compiler=pin,table_hash=hashlib.sha256(dest.read_bytes()).hexdigest(),
        command=' '.join(cmd),exit=p.returncode,output=p.stdout,seeded=len(rows),refused=sum(x['result']=='refused' for x in rows))
    path.write_text(json.dumps(record,indent=2)+'\n')
    return record

if __name__=='__main__':
    if sys.argv[1]=='sweep':
        sweep(os.environ['K_PIN'])
    else:
        with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
            w=Path(tmp)
            def run(rung,*cmd,cwd=w):
                return subprocess.check_output(cmd,cwd=cwd,text=True,timeout=240 if rung==1 or cmd[1]=="test" else 20)
            src=stage(w)
            if sys.argv[1]=='fast':
                wasm(w,src,cases(),run)
            else:
                (w/'history_tests.lsrk').write_text(src+'\n'+cases())
                print(run(2,os.environ['LASER'],'test','history_tests.lsrk','--json','--native-timeout-ms','3600000'))
