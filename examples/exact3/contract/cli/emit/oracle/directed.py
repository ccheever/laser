"""One fault per trial. Require an actual test failure, including on the private boundaries."""
import json, os, subprocess
from pathlib import Path
from audit import stage

# Match each site exactly once. A moved or deleted site needs a new seed.
faults = [
    ('editor', ' and w.status!=-4: return w.status', ': return w.status'),
    ('editor', 'if found.len<=noted.len:', 'if found.len<=noted.len+1:'),
    ('rust', 'opts.emit_sources==1 and opts.emit_value==0', 'false'),
    ('rust', 'opts.emit_sources==1 and sources.len>0', 'false'),
    ('rust', 'if opts.emit_json==1:\n\t\tlet _=cli_emit_put(edit w:, edit dst:, s: CLI_EMIT_JSON)', 'if opts.emit_json==0:\n\t\tlet _=cli_emit_put(edit w:, edit dst:, s: CLI_EMIT_JSON)'),
    ('rust', 'item: b"ContractValue"', 'item: b"ContractValuE"'),
    ('reach', 'if order==0: return cli_emit_collide', 'if order!=0: return cli_emit_collide'),
    ('reach', 'if depth>=typeCount:', 'if depth>typeCount:'),
    ('module_rust', 'if checks:', 'if not checks:'),
    ('module_rust', 'if m.live==1:', 'if m.live==0:'),
    ('substitute', 'return result.tag==8', 'return result.tag!=8'),
    ('substitute', 'return owner.tag==6', 'return owner.tag!=6'),
    ('summary', 'let parens=t.kind==5', 'let parens=t.kind==4'),
    ('summary', 'or cli_emit_extra_name(p:, id: r.name)', 'or false'),
    ('typescript', 'if op==41 and j==1:', 'if op==42 and j==1:'),
    ('typescript', 'if delegated.len==0:', 'if delegated.len!=0:'),
    ('typescript', 'if not role: return false', 'if role: return false'),
    ('tools', 'if duplicate: continue', 'if not duplicate: continue'),
    ('tools', 'if tape.len<s.len:\n\t\tw.status=-1', 'if tape.len<s.len:\n\t\tw.status=-2'),
    ('requests', 'if order==0: return n', 'if order!=0: return n'),
    ('requests', 'if not accepted: return 10', 'if accepted: return 10'),
    ('common', 'if bytes!=end:', 'if bytes>end:'),
    ('common', 'p.read_u32_le(100)>1', 'p.read_u32_le(100)>2'),
]

def directed(work):
    d,files=stage(work,'directed')
    code={name:(d/name).read_text() for name in ['header',*files,'tests']}
    command=[os.environ['LASER'],'test','trial.lsrk','--json','--pilot-fuel','20000000']
    results=[]
    for f,old,new in [('', '', ''),*faults]:
        trial=code.copy()
        if f:
            file=f+'.lsrk'
            assert trial[file].count(old)==1, (file,old)
            trial[file]=trial[file].replace(old,new)
        (d/'trial.lsrk').write_text('\n'.join(trial.values()))
        p=subprocess.run(command,cwd=d,text=True,stdout=subprocess.PIPE)
        arm=json.loads(p.stdout)
        print(f or 'control',repr(old),arm['passed'],arm['failed'],flush=True)
        if not f:
            assert p.returncode==0 and arm['ok'] and arm['passed'] and not arm['fuel_exhausted']
            total=arm['passed']
        else:
            assert not arm['fuel_exhausted'], (f,old)
            results.append(dict(file=file,was=old,became=new,failed_tests=arm['failed']))
    assert all(r['failed_tests']>0 for r in results), [r for r in results if not r['failed_tests']]
    return dict(command='python3 -B oracle/directed.py',control=total,refused=len(results),trials=results)

if __name__=='__main__':
    work=Path(os.environ['CARGO_TARGET_DIR']).resolve().parent/'emit'
    (work/'directed.json').write_text(json.dumps(directed(work),indent=2)+'\n')
