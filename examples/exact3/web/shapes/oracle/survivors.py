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

def site_budget(source):
    left=source.index('\tvar budget:')
    right=source.index('\tvar sites:',left)
    return ('fn web_shapes_site_budget_probe(n: u32, publish: bool) -> i64:\n\tfacets fuel\n'
            +source[left:right]+'\treturn as_i64(budget)\n')


def check_progress(body):
    # Instrument the actual edited search. Reject a non-decreasing range
    # before a wrong update can hang the native test. Do not replace the
    # midpoint, comparator or either update with reference arithmetic.
    body=body.replace('\twhile lo<hi:', '\tvar previous: u32=4294967295\n\twhile lo<hi:')
    body=body.replace('\t\tlet mid=', '''
		if lo>=hi or hi-lo>=previous: return -4
		previous=hi-lo
		let mid=''')
    body=body.replace('\t\tlet other=', '\t\tif mid<lo or mid>=hi: return -4\n\t\tlet other=')
    return body


def site_progress(body):
    body=body.replace('\twhile lo<hi:', '\tvar remaining: u32=4294967295\n\twhile lo<hi:')
    body=body.replace('\t\tlet mid=', '\t\tif lo>=hi or hi-lo>=remaining: return false\n\t\tremaining=hi-lo\n\t\tlet mid=')
    body=body.replace('\t\tlet old=', '\t\tif mid<lo or mid>=hi: return false\n\t\tlet old=')
    body=body.replace('\twhile i>lo:', '\tvar prior=sites.len\n\twhile i>lo:')
    body=body.replace('\t\tsites[i]=', '\t\tif i>=prior: return false\n\t\tprior=i\n\t\tsites[i]=')
    return body


def additional(unclassified):
    dest=Path(os.environ['CARGO_TARGET_DIR'])/'shapes-survivors'
    dest.mkdir(exist_ok=True)
    from modules import stage
    stage(dest)
    files=[Path('writer.lsrk')]+sorted(p for p in Path('.').glob('*.lsrk') if p.name!='writer.lsrk')
    originals={str(p):p.read_text() for p in files}
    tests=Path('oracle/survivors.lsrk').read_text()
    def execute(unit):
        unit={**unit,'cache.lsrk':check_progress(unit['cache.lsrk']),
              'sites.lsrk':site_progress(unit['sites.lsrk'])}
        target=dest/'probes.lsrk'
        target.write_text('\n'.join(unit.values())+'\n'+site_budget(unit['shapes.lsrk'])+probes(unit['kept.lsrk'])+'\n'+tests)
        result=subprocess.run([os.environ['LASER'],'test',target,'--json','--native-timeout-ms','3600000','--pilot-fuel','200000000'],
             text=True,stdout=subprocess.PIPE,env=dict(os.environ,TMPDIR=str(dest)),check=False)
        from test_report import checked
        output=checked(json.loads(result.stdout),target)
        assert output['passed']+output['failed']>0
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
    faults=keys(row for path in root.glob('*.tsv') for row in read(path) if row['result'] in ('SURVIVED','timeout'))
    unknown=faults-keys(read(Path('mutation-survivors.tsv')))
    baseline,caught=additional(unknown)
    print('control',baseline,'caught',caught,'open',sorted(unknown-set(caught)))
