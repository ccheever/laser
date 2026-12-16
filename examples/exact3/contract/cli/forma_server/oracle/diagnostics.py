"""Exercise just the CLI path, output and IR decisions in a mutation copy."""
import csv, hashlib, json, os, subprocess, shutil, sys, tempfile
from pathlib import Path
from fast import wasm
from vectors import lit

def cases():
    tests=Path('oracle/diagnostics_cases.lsrk').read_text()
    probe=['pub fn test_cli_fs_summary_oracle() -> bool:', '\tfacets fuel','\tvar dst: FixedArray[u8,160]=fixed_new()']
    args='edit dst: dst.as_mut_slice()'
    for line in Path('oracle/summary.txt').read_text().splitlines():
        raw,t,a,u,out=line.split()
        answer=bytes.fromhex(out)
        inputs=f'kinds: {lit(bytes.fromhex(raw))},total: {t},axes: {a},tuples: {u},'
        probe.append(f'\tif cli_fs_counted({inputs}{args})!={len(answer)}: return false')
        probe.append(f'\tif not dst.as_slice().eq_at(0,{lit(answer)}): return false')
        probe.append(f'\tfor i in 0..<{len(answer)}:')
        probe.append(f'\t\tif cli_fs_counted({inputs}{args}.take_mut(i))!= -1: return false')
    probe.append(f'\tif cli_fs_counted(kinds: b"",total: 0,axes: 0,tuples: 0,{args})!= -2: return false')
    probe.append(f'\tif cli_fs_counted({inputs.replace("total: 14","total: 0")}{args})!= -2: return false')
    return tests+'\n'+'\n'.join(probe+['\treturn true',''])

def sweep(pin):
    digest=hashlib.sha256(pin.encode())
    for src in ['diagnostics.lsrk','oracle/diagnostics_cases.lsrk','oracle/summary.txt','oracle/diagnostics.py','oracle/fast.py',
                'oracle/vectors.py','oracle/extended.py','oracle/wasm.mjs','vendor/forma_emit/writer.lsrk','vendor/base/text.lsrk','vendor/base/number.lsrk','vendor/base/fields.lsrk','presentation.lsrk']:
        digest.update(src.encode()+b'\0'+Path(src).read_bytes())
    folder=Path('oracle/mutations')
    dest=folder/'diagnostics.tsv'
    result=folder/'diagnostics.json'
    if result.exists():
        rec=json.loads(result.read_text())
        if rec['hash']==digest.hexdigest():
            assert rec['table_hash']==hashlib.sha256(dest.read_bytes()).hexdigest()
            return rec
    cmd=['kmutate','diagnostics.lsrk','--root','.','--max','40','--seed','173','--jobs','2',
        '--fast','python3 -B oracle/diagnostics.py fast','--run','python3 -B oracle/diagnostics.py test','--out',str(dest)]
    p=subprocess.run(cmd,capture_output=True,text=True)
    print(p.stdout,p.stderr,flush=True)
    assert p.returncode in (0,1)
    rows=list(csv.DictReader(dest.open(),delimiter='\t'))
    assert len(rows)==40 and all(r['result'] in ('refused','SURVIVED') for r in rows)
    rec=dict(command=' '.join(cmd),exit=p.returncode,output=p.stdout,seeded=len(rows),refused=sum(r['result']=='refused' for r in rows),
             compiler=pin,hash=digest.hexdigest(),table_hash=hashlib.sha256(dest.read_bytes()).hexdigest())
    result.write_text(json.dumps(rec,indent=2)+'\n')
    return rec

def stage(w):
    for name in ('text','number','fields'):
        shutil.copy('vendor/base/'+name+'.lsrk',w)
    writer=Path('vendor/forma_emit/writer.lsrk').read_text()
    return ('from "text.lsrk" import base_validate\nfrom "number.lsrk" import base_digits\n'
            +writer[:writer.index('fn cli_fe_quote')]
            +writer[writer.index('fn cli_fe_valid'):writer.index('fn cli_fe_write')]
            +Path('presentation.lsrk').read_text()+Path('diagnostics.lsrk').read_text())

if __name__=='__main__':
    if sys.argv[1]=='sweep':
        sweep(os.environ['K_PIN'])
    else:
        with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
            w=Path(tmp)
            src=stage(w)
            def run(rung,*cmd):
                return subprocess.check_output(cmd,cwd=w,text=True,timeout=240 if rung==1 else 25)
            if sys.argv[1]=='fast':
                wasm(w,src,cases(),run)
            else:
                (w/'cli_cases.lsrk').write_text(src+'\n'+cases())
                subprocess.run([os.environ['LASER'],'test','cli_cases.lsrk','--native-timeout-ms','3600000','--json'],cwd=w,check=True)
