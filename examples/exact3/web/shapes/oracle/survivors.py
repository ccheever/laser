"""Recheck a seeded surviving edit against additional boundary tests.

Only a compiled, executed test mismatch counts here. A syntax error, a
timeout or an unrecognized edit never counts as a rejection.
"""
import json,os,re,shutil,subprocess
from pathlib import Path

def probes(source):
    # Exercise the production arithmetic without allocating four GiB.
    # Keep the exact statement under mutation, including its comparison.
    left=source.index('\tvar budget:')
    right=source.index('\tvar tmp:',left)
    budget='fn web_shapes_budget_probe(size: u32) -> u32:\n\tfacets fuel\n'+source[left:right]+'\treturn budget\n'
    # In a private copy, inject a smaller draft after the budget decision.
    start=source.index('fn web_shapes_kept(')
    pressure=source[start:right]+'\tbudget=400\n'+source[right:]
    return budget+'\n'+pressure.replace('fn web_shapes_kept(', 'fn web_shapes_pressure_probe(',1)

def additional(unclassified):
    dest=Path(os.environ['CARGO_TARGET_DIR'])/'shapes-survivors'
    dest.mkdir(exist_ok=True)
    for f in [Path('../types.lsrk'),*Path('vendor/base').glob('*.lsrk')]:
        shutil.copy(f,dest)
    files=[Path('writer.lsrk')]+sorted(p for p in Path('.').glob('*.lsrk') if p.name!='writer.lsrk')
    originals={str(p):p.read_text() for p in files}
    tests=Path('oracle/survivors.lsrk').read_text()
    def execute(unit):
        target=dest/'probes.lsrk'
        target.write_text('\n'.join(unit.values())+'\n'+probes(unit['kept.lsrk'])+'\n'+tests)
        result=subprocess.run([os.environ['LASER'],'test',target,'--json','--pilot-fuel','200000000'],
             text=True,stdout=subprocess.PIPE,env=dict(os.environ,TMPDIR=str(dest)),check=False)
        output=json.loads(result.stdout)
        assert output['fuel_exhausted']==0 and output['passed']+output['failed']>0
        assert output['ok']==(result.returncode==0)
        return output
    control=execute(originals)
    assert control['ok']
    caught=[]
    for key in sorted(unclassified):
        name,line,was,became=key
        lines=originals[name].splitlines(keepends=True)
        i=int(line)-1
        raw=lines[i]
        # kmutate's TSV has no column. If the spelling occurs more than
        # once, every possible placement must fail an executed test.
        positions=list(re.finditer(re.escape(was),raw))
        if not positions: continue
        for m in positions:
            lines[i]=raw[:m.start()]+became+raw[m.end():]
            result=execute({**originals,name:''.join(lines)})
            if result['failed']==0: break
        else:
            caught.append(key)
    return control,caught

if __name__=='__main__':
    from audit import read
    root=Path(os.environ['CARGO_TARGET_DIR'])/'shape-audit'
    def keys(rows):
        return {tuple(r[f] for f in ['file','line','was','became']) for r in rows}
    faults=keys(row for path in root.glob('*.tsv') for row in read(path) if row['result']=='SURVIVED')
    unknown=faults-keys(read(Path('mutation-survivors.tsv')))
    baseline,caught=additional(unknown)
    print('control',baseline,'caught',caught,'open',sorted(unknown-set(caught)))
