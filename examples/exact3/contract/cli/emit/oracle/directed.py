"""One fault per trial. Require an actual test failure, including on the private boundaries."""
import json, os, subprocess
from pathlib import Path
from audit import stage

# Match each site exactly once. A moved or deleted site needs a new seed.
faults = [
    ('driver', 'id: fields[at+1]', 'id: fields[at+2]'),
    ('driver', 'if not cli_diagnostic_push(edit rows:, batch:, row:): return -3', 'if i>0 and not cli_diagnostic_push(edit rows:, batch:, row:): return -3'),
    ('driver', 'dst[pos+4]=unit.text', 'dst[pos+4]=unit.digest'),
    ('driver', 'dst[pos]=pkg.name', 'dst[pos]=pkg.version'),
    ('driver', 'request[3]=31', 'request[3]=25'),
    ('driver', 'if op==27: return as_i64(cli_design_text(designs:, cx:, key:))', 'if op==27: return as_i64(cli_design_text(designs:, cx:, key: raw))'),
    ('driver', 'if kind==1:\n\t\tstatus=cli_emit_resume', 'if false:\n\t\tstatus=cli_emit_resume'),
    ('driver', 'request[4]=as_u64(turn.plan)', 'request[4]=as_u64(turn.source)'),
    ('driver', 'request[5]=as_u64(turn.errors)', 'request[5]=1'),
    ('rust', 'item: b"ContractJson"', 'item: b"ContractJsoN"'),
    ('rust', 'item: b"dispatch_source"', 'item: b"dispatch_sourcE"'),
    ('rust', 'item: b"Sources"', 'item: b"SourceS"'),
    ('rust', 'if t.kind==6 and cli_emit_equals(p:, id: t.name', 'if false and cli_emit_equals(p:, id: t.name'),
    ('rust', 'if not cli_emit_check_type(p:, edit w:, edit dst:, id: r.ty)', 'if false'),
    ('rust', 'if not cli_emit_app(p:, id: r.name, ts: false): continue', 'if false: continue'),
    ('rust', 'if j>0:', 'if j>1:'),
    ('texts', 'while shift>0 and', 'while shift>4 and'),
    ('texts', 'if c==9: escaped=116', 'if c==9: escaped=114'),
    ('texts', 'if c==39: return false', 'if c==40: return false'),
    ('texts', 'if shift==0: break', 'if true: break'),
    ('typescript', 'if seen: return false', 'if seen: return true'),
    ('typescript', 'if kind==4: width=8', 'if kind==4: width=4'),
    ('typescript', 's.len>=6 and', 's.len>6 and'),
    ('typescript', 'if not known and not ids.push(id)', 'if not ids.push(id)'),
    ('index', 'if node.letter>letter: break', 'if false: break'),
    ('index', 'if node.item!=CLI_EMIT_NONE: return as_i64(node.item)', 'if false: return as_i64(node.item)'),

    ('editor', ' and w.status!=-4: return w.status', ': return w.status'),
    ('editor', '(found.len-1)/2<noted.len:', '(found.len-1)/2<=noted.len:'),
    ('editor', 'alias:, present: true', 'alias: CLI_EMIT_NONE, present: true'),
    ('editor', 'let node=cli_ts_checked_node(row:)', 'let node=cli_ts_plan_node(row:)'),
    ('editor', 'found[count*2+2]=t.name', 'found[count*2+2]=id'),
    ('editor', 'if node.kind==6:', 'if node.kind==5:'),
    ('editor', 'if not cli_ts_note(edit nodes:, id:, node:): return -2', 'if id>0 and not cli_ts_note(edit nodes:, id:, node:): return -2'),
    ('summary', 'if t.anonymous:', 'if false:'),
    ('summary', 'if not cli_ts_note(edit nodes:, id: i, node: cli_ts_plan_node(row:))',
     'if t.kind==2 and not cli_ts_note(edit nodes:, id: i, node: cli_ts_checked_node(row:)): return false\n\t\tif t.kind!=2 and not cli_ts_note(edit nodes:, id: i, node: cli_ts_plan_node(row:))'),
    ('summary', 'let t=cli_ts_lookup(nodes:, id: frame.id)', 'let t=cli_ts_lookup(nodes:, id: 0)'),
    ('rust', 'opts.emit_sources==1 and opts.emit_value==0', 'false'),
    ('rust', 'opts.emit_sources==1 and sources.len>0', 'false'),
    ('rust', 'if opts.emit_json==1:\n\t\tlet _=cli_emit_put(edit w:, edit dst:, s: CLI_EMIT_JSON)', 'if opts.emit_json==0:\n\t\tlet _=cli_emit_put(edit w:, edit dst:, s: CLI_EMIT_JSON)'),
    ('rust', 'item: b"ContractValue"', 'item: b"ContractValuE"'),
    ('reach', 'if previous>=0: return cli_emit_collide', 'if false: return cli_emit_collide'),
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
    changed=os.environ.get('EMIT_MUTATE_FILES','').split()
    trials=[r for r in faults if not changed or r[0]+'.lsrk' in changed]
    for f,old,new in [('', '', ''),*trials]:
        trial=code.copy()
        if f:
            file=f+'.lsrk'
            assert trial[file].count(old)==1, (file,old)
            trial[file]=trial[file].replace(old,new)
        (d/'trial.lsrk').write_text('\n'.join(trial.values()))
        p=subprocess.run(command,cwd=d,text=True,stdout=subprocess.PIPE)
        arm=json.loads(p.stdout)
        assert arm['entry_errors']==0 and [(e['path'],e['status']) for e in arm['entries']]==[('trial.lsrk','complete')], (f,old,arm['entries'][0].get('error'))
        print(f or 'control',repr(old),arm['passed'],arm['failed'],flush=True)
        if not f:
            assert p.returncode==0 and arm['ok'] and arm['passed'] and not arm['fuel_exhausted']
            total=arm['passed']
        else:
            assert not arm['fuel_exhausted'], (f,old)
            results.append(dict(file=file,was=old,became=new,failed_tests=arm['failed']))
    assert all(r['failed_tests']>0 for r in results), [r for r in results if not r['failed_tests']]
    prefix='EMIT_MUTATE_FILES="'+ ' '.join(changed)+'" ' if changed else ''
    return dict(command=prefix+'python3 -B oracle/directed.py',control=total,refused=len(results),trials=results)

if __name__=='__main__':
    work=Path(os.environ['CARGO_TARGET_DIR']).resolve().parent/'emit'
    (work/'directed.json').write_text(json.dumps(directed(work),indent=2)+'\n')
