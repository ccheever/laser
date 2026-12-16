"""Repeat the separate kmutate audit from either of the two crate roots."""
import csv
import os
from pathlib import Path
import shlex
import subprocess

def read(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))

def rows(crate,outputs):
    report=crate/'mutation-survivors.tsv'
    allowed=read(report) if report.exists() else []
    fields=['file','line','class','was','became','result']
    data=[]
    unexpected=[]
    for file in sorted(crate.glob('*.lsrk')):
        attempts=read(outputs/(file.stem+'.tsv'))
        if not attempts or any(r['file']!=file.name for r in attempts):
            raise RuntimeError(f'missing mutation run for {file.name}')
        total=0
        for r in attempts:
            data.append('\t'.join(r[k] for k in fields))
            if r['result']=='refused':
                total+=1
                continue
            match=next((a for a in allowed if a['reason'] and all(a[k]==r[k] for k in ('file','line','was','became'))),None)
            if r['result']=='SURVIVED' and match:
                allowed.remove(match)
            else:
                unexpected.append(r)
        print(file.name,total,'refused of',len(attempts),flush=True)
    # An explanation may name a fault this seeded sample did not draw (one
    # an auditor seeded, or one in a vendored file). It is listed, not failed.
    if allowed:
        print('explanations not drawn in this sample:',[(a['file'],a['line'],a['was'],a['became']) for a in allowed],flush=True)
    if unexpected:
        raise SystemExit(f'unexpected results {unexpected}')
    return '\n'.join(['\t'.join(fields),*data])+'\n'

def main():
    root=Path.cwd()
    runner=Path(__file__).resolve().parent/'mutation-pilot'
    target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
    outputs=target/'k'/root.name/'kmutate'
    outputs.mkdir(parents=True,exist_ok=True)
    subprocess.run(['cargo','build','--offline','--locked','--release','--manifest-path',runner/'Cargo.toml'],
                   check=True,env=dict(os.environ,CARGO_TARGET_DIR=str(target)))
    for file in sorted(root.glob('*.lsrk')):
        (outputs/(file.stem+'.tsv')).unlink(missing_ok=True)
        cmd=['kmutate',file,'--root',root,'--seed','1','--max','40','--out',outputs/(file.stem+'.tsv'),
             '--run',shlex.quote(str(target/'release/mutation-pilot'))]
        result=subprocess.run(cmd)
        if result.returncode not in (0,1):
            raise SystemExit(result.returncode)
    report=rows(root,outputs)
    if report!=(root/'oracle/kmutate.tsv').read_text():
        raise SystemExit('mutation results changed')

if __name__=='__main__':
    main()
