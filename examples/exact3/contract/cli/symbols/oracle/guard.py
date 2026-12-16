"""Run refusal cases in a second build, then recheck each original survivor."""
import csv,hashlib,json,os,shutil,subprocess
from pathlib import Path

def guards(work,src,report):
    stage=work/'guard'
    if stage.exists(): shutil.rmtree(stage)
    shutil.copytree(work/'faults',stage)
    with (stage/'deps.txt').open('a') as f:
        f.write('\n'+Path('oracle/private.lsrk').read_text())
    with (stage/'exports').open('a') as f:
        f.write('\ntest_cli_symbol_private\n')
    with (stage/'wasm.js').open('a') as f:
        f.write('\n'+Path('oracle/limits.js').read_text())
    for p in ('symbols.lsrk','symbols.wasm'):
        (stage/p).unlink(missing_ok=True)
    results=Path('oracle/mutations')
    h=hashlib.sha256(os.environ['K_PIN'].encode())
    for p in sorted([*stage.iterdir(),*results.glob('*.tsv'),Path('oracle/guard.py')]):
        if p.is_file(): h.update(p.name.encode()+b'\0'+hashlib.sha256(p.read_bytes()).digest())
    strong=h.hexdigest()
    cmd=['python3','fault.py']
    subprocess.run(cmd,cwd=stage,check=True)
    saved=Path('oracle/refusals.json')
    if saved.exists() and json.loads(saved.read_text())['sha256']==strong:
        trial=json.loads(saved.read_text())
    else:
        trial=dict(sha256=strong,results=[])
        for file in sorted(results.glob('*.tsv')):
            for item in csv.DictReader(file.open(),delimiter='\t'):
                if item['result']!='SURVIVED': continue
                original=Path(item['file']).read_text()
                lines=original.splitlines(keepends=True)
                i=int(item['line'])-1
                assert lines[i].strip()==item['source']
                before,after=item['was'],item['became']
                assert before in lines[i]
                lines[i]=lines[i].replace(before,after,1)
                (stage/item['file']).write_text(''.join(lines))
                proc=subprocess.run(cmd,cwd=stage,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=90)
                (stage/item['file']).write_text(original)
                result='SURVIVED' if proc.returncode==0 else 'refused'
                row=[item['file'],i+1,before,after,result]
                print(row,flush=True)
                trial['results'].append(row)
        saved.write_text(json.dumps(trial,indent=2)+'\n')
    survived=[r[:4] for r in trial['results'] if r[-1]=='SURVIVED']
    report['rungs']['2'].append(dict(command='python3 fault.py with private.lsrk and limits.js',sha256=strong,
                                    retried=len(trial['results']),remaining=survived))
    return survived
