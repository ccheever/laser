"""Retest exact surviving edits on the added boundary tests, on all three arms."""
import csv, json, re, subprocess, sys
from pathlib import Path
from audit import stage, work, laser, lit
from guards import guards


def confirm(module):
    rows=json.loads((work/(module+'-audit.json')).read_text())['survivors']
    allowed={tuple(row[:4]) for row in list(csv.reader(Path('mutation-survivors.tsv').open(),delimiter='\t'))[1:]}
    todo=[r for r in rows if tuple(r[k] for k in ('file','line','was','became')) not in allowed]
    out=work/(module+'-confirmation.json')
    if not todo:
        out.write_text('[]')
        return
    d=stage(module,'confirm_')
    pre=(d/'pre').read_text()
    impl=(d/(module+'.lsrk')).read_text()
    source=pre+impl+'\n'
    tests=guards(module,lit)
    if module=='walk': tests+=Path('oracle/row_tests.lsrk').read_text()
    assert tests,module
    units=list(re.finditer(r'(?m)^(?:pub )?fn (\w+).*\n(?:[ \t].*\n|\n)*',source))
    chunks=[source,tests]
    observations=[]
    for idx,r in enumerate(todo):
        lines=impl.splitlines(True)
        line=int(r['line'])-1
        text=lines[line]
        assert text.strip()==r['source'] and r['was'] in text,r
        # Some rows contain the same token twice. Exercise both positions.
        for which,match in enumerate(re.finditer(re.escape(r['was']),text)):
            if r['was'] in ('<','>') and text[match.end():].startswith('='): continue
            if r['was'] in ('or','and') and text[match.start()-1].isalpha(): continue
            at=len(pre)+sum(map(len,lines[:line]))+match.start()
            unit=next(u for u in units if u.start()<=at<u.end())
            changed={unit[1]}
            while True:
                pattern=r'\b('+'|'.join(sorted(changed))+r')\b'
                callers={u[1] for u in units if re.search(pattern,u[0])}
                if callers<=changed: break
                changed|=callers
            suffix=f'confirm{idx}x{which}'
            def rename(body):
                return re.sub(pattern,lambda m:m[0]+'_'+suffix,body)
            for u in units:
                if u[1] not in changed: continue
                body=u[0]
                if u==unit:
                    pos=at-u.start()
                    body=body[:pos]+r['became']+body[pos+len(r['was']):]
                chunks.append(rename(body))
            for test in re.split('(?=pub fn test_cli_)',tests):
                if re.search(pattern,test):
                    chunks.append(rename(test).replace('test_cli_profiles_', 'test_cli_'+suffix+'_'))
            observations.append(dict(row=idx,offset=match.start(),key=suffix))
    (d/'repeat.lsrk').write_text('\n'.join(chunks))
    answer=subprocess.run([laser,'test','repeat.lsrk'],cwd=d,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    text=answer.stdout
    (work/(module+'-confirmation.log')).write_text(text)
    failed=re.findall(r'FAIL (test_cli_\w+): pilot=Ok\(0\) arm1=`\1 0 0` arm2=`\1 0 0`',text)
    bounds=re.findall(r'FAIL (test_cli_\w+): pilot=Err\("Trap\(Bounds .*out of bounds .*"\) arm1=`\1 1 0` arm2=`\1 1 0`',text)
    failed+=bounds
    assert answer.returncode and '3-arm parity test repeat.lsrk:' in text and len(failed)==text.count('FAIL test_cli_') and all(t.startswith('test_cli_confirm') for t in failed),text[:600]
    for obs in observations:
        obs['witness']=next((t for t in failed if t.startswith('test_cli_'+obs['key']+'_')),None)
        if obs['witness'] in bounds: obs['mutant_trap']='Bounds'
        print(module,todo[obs['row']]['line'],obs['witness'],flush=True)
    for i,r in enumerate(todo):
        r['checks']=[o for o in observations if o['row']==i]
    out.write_text(json.dumps(todo,indent=2))
    assert all(r['checks'] and all(o['witness'] for o in r['checks']) for r in todo)


if __name__=='__main__':
    for module in sys.argv[1:] or Path('order').read_text().split():
        confirm(module)
