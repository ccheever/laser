"""Recheck slow or surviving faults with explicit Wasm test results.

Process startup can exceed the fast stage deadline. The original table
only records elapsed seconds. Reconstruct the selected columns from the
seed and require an observable failure for every uncertain result.
"""
from pathlib import Path
import csv,hashlib,json,os,random,re,runpy,shutil,subprocess,tempfile
import diagnostics

def verify(sweep):
    extra=Path('oracle/diagnostics_limits.lsrk').read_text()
    node=Path('oracle/diagnostics_review.mjs').resolve()
    ledger=Path('oracle/diagnostics_review.json')
    key=hashlib.sha256((sweep['hash']+sweep['table_hash']+Path(__file__).read_text()+extra+node.read_text()).encode()).hexdigest()
    if ledger.is_file():
        old=json.loads(ledger.read_text())
        if old['hash']==key and old['complete']:return old
    src=Path('diagnostics.lsrk').read_text()
    mutations=runpy.run_path(shutil.which('kmutate'))['faults'](src)
    rng=random.Random(173)
    chosen=[]
    for cls in (1,2,3):
        group=[m for m in mutations if m[0]==cls]
        rng.shuffle(group)
        chosen.extend(group)
    chosen=sorted(chosen[:40],key=lambda f:src.count('\n',0,f[1]))
    rows=list(csv.DictReader(Path('oracle/mutations/diagnostics.tsv').open(),delimiter='\t'))
    assert len(rows)==len(chosen)==40
    variants={'base':src}
    results={}
    for j,(row,(_,a,b,r)) in enumerate(zip(rows,chosen)):
        assert (int(row['line']),row['was'],row['became'])==(1+src.count('\n',0,a),src[a:b].strip(),r.strip() or '(removed)')
        if row['result']=='refused' and int(row['seconds'])<24: continue
        label='change'+str(j)
        variants[label]=src[:a]+r+src[b:]
        results[label]=dict(row=j+1,line=int(row['line']),column=a-src.rfind('\n',0,a),original=row['result'])
    checks=diagnostics.cases()+'\n'+extra
    tests=checks.replace('pub fn test_', '@export_abi\npub fn test_')
    commands=[]
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
        w=Path(tmp)
        common=diagnostics.stage(w)
        assert common.endswith(src)
        combined=common[:-len(src)]
        for label,variant in variants.items():
            renamed=re.sub(r'cli_fs_(?!leaf)',lambda _: 'cli_fs_'+label+'_',variant+'\n'+tests)
            combined+='\n'+renamed
        (w/'follow.lsrk').write_text(combined)
        cmd=[os.environ['LASER'],'build','follow.lsrk','--release','--lean','--target=wasm32']
        commands.append(' '.join(['$LASER']+cmd[1:]))
        subprocess.run(cmd,cwd=w,check=True,stdout=subprocess.PIPE)
        commands.append('node oracle/diagnostics_review.mjs '+' '.join(variants))
        lines=subprocess.check_output(['node',node,*variants],cwd=w,text=True).splitlines()
    assert len(lines)==len(variants)
    for label,line in zip(variants,lines):
        item=json.loads(line)
        assert item['id']==label
        if label=='base':
            assert not item['refusal']
        else:
            results[label].update(item)
    missed=[label for label,result in results.items() if not result['refusal']]
    print('Unrefused diagnostic changes',missed)
    equivalent=[]
    for label in missed:
        row=rows[results[label]['row']-1]
        if row['source'].strip()=='if n<0: return n' and row['was']=='<' and row['became']=='<=':
            equivalent.append(label)
            results[label]['proof']='base_digits starts size at one and returns either a positive byte count or -1. Zero is unreachable.'
    data=dict(commands=commands,hash=key,results=results,equivalent=equivalent,complete=missed==equivalent,
              refused=len(rows)-len(missed))
    ledger.write_text(json.dumps(data,indent=2)+'\n')
    return data

if __name__=='__main__':
    print(verify(json.loads(Path('oracle/mutations/diagnostics.json').read_text())))
