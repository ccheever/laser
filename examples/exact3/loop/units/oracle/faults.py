from pathlib import Path
import csv


def refusals(run, laser, path, source, vectors):
    changes = {
        'gate': ('setting==2','setting==1'),
        'platform': ('if platform==0','if platform!=0'),
        'measured': ('if measured: return value','if measured: return budget'),
        'wall': ('wall>120000','wall>=120000'),
        'cpu': ('cpu>5000','cpu>=5000'),
        'multiple': ('cpu>price*%10','cpu>=price*%10'),
        'saturation': ('price>1844674407370955161','price>1844674407370955162'),
        'unit_name': ('end-prefix.len','end-prefix.len+1'),
        'nested_unit': ('if path[i]==47: return 0xffffffff','if path[i]==48: return 0xffffffff'),
        'control': ('b"scripts/queue"','b"scripts/Queue"'),
        'timing_input': ('b"loop/tables/recorded.jsonl"','b"loop/tables/recorded.jsonL"'),
        'scope': ('root: b"gpu"','root: b"GPU"'),
        'parent': ('path.len-start!=2','path.len-start!=3'),
        'literal': ('b"_./:=,+@%^-"','b"_./:=,+@%_"'),
        'space': ('c==12','c==11'),
        'operand': ('if state==4: return 1','if state==4: return 5'),
        'malformed': ('if not lo_units_literal(word:): return 5','if not lo_units_literal(word:): return 4'),
        'command': ('if state==3 and','if state==3 or'),
    }
    rejected = []
    for label, (old,new) in changes.items():
        assert source.count(old)==1, label
        (path/'fault.lsrk').write_text(source.replace(old,new))
        run([laser,'build','fault.lsrk','--dev','--lean','--target=wasm32','-o','fault.wasm'],cwd=path)
        out = run(['node','oracle/wasm.js',path/'fault.wasm',vectors],reject=True)
        assert 'AssertionError' in out, (label, out[-400:])
        rejected.append(label)
    return dict(command='laser build fault.lsrk --dev --lean --target=wasm32 -o fault.wasm && node oracle/wasm.js fault.wasm oracle/vectors.jsonl',
                refused=rejected)


def ledger(paths, mode='fault', prefix=''):
    with open('oracle/'+prefix+'kmutate.tsv') as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    with open('mutation-survivors.tsv') as f:
        reasons=list(csv.DictReader(f,delimiter='\t'))
    files={str(p):p.read_text().splitlines() for p in paths}
    assert set(r['file'] for r in rows)==set(files)
    pending=[]
    for r in rows:
        assert files[r['file']][int(r['line'])-1].strip().startswith(r['source'])
        if r['result'] not in ('refused','SURVIVED'):
            assert 'time' in r['result'].lower(),r
            pending.append(r)
    def key(r):
        return r['file'],r['line'],r['was'],r['became']
    survivors=[key(r) for r in rows if r['result']=='SURVIVED']
    assert survivors==[key(r) for r in reasons if r['file'] in files and r['reason'].strip()]
    command = f"kmutate $FILE --root . --run 'bash check.sh {mode}'"
    if mode=='message':
        command = "cd .. && kmutate units/diagnostic.lsrk --root . --run 'bash units/check.sh message'"
    if mode=='command':
        command = "cd .. && kmutate units/$FILE --root . --run 'bash units/check.sh command'"
    if mode=='margin':
        command = "cd .. && kmutate units/margin.lsrk --root . --run 'bash units/check.sh margin'"
    if mode=='review':
        command = "cd .. && kmutate units/review.lsrk --root . --run 'bash units/check.sh review'"
    if mode=='covered':
        command = "cd .. && kmutate units/covered.lsrk --root . --run 'bash units/check.sh covered'"
    if mode=='workspaces':
        command = "cd .. && kmutate units/workspaces.lsrk --root . --run 'bash units/check.sh workspaces'"
    if mode=='definition':
        command = "cd .. && kmutate units/$FILE --root . --run 'bash units/check.sh definition'"
    if mode=='limits':
        command = "cd .. && kmutate units/limits.lsrk --root . --run 'bash units/check.sh limits'"
    if mode=='report':
        command = "cd .. && kmutate units/report.lsrk --root . --run 'bash units/check.sh report'"
    if mode=='decode':
        command = "cd .. && kmutate units/decode.lsrk --root . --run 'bash units/check.sh decode'"
    if mode in ('membership','projection','declared','selection'):
        command = f"cd .. && kmutate units/$FILE --root . --run 'bash units/check.sh {mode}'"
    if mode=='settings':
        command = "cd .. && kmutate units/$FILE --root . --run 'bash units/check.sh settings'"
    jobs=1 if mode in ('decode','flags','lookup','wide','command','margin','scope','review','route','covered','chain','index','endpoints','timing','workspaces','warning_order','copies') else 2
    timeout=120 if mode in ('report','decode','declared','selection','limits','projection','definition','settings','membership') else 40
    report=dict(command=command+f" --max 500 --jobs {jobs} --timeout {timeout}",
                seeded=len(rows),refused=len(rows)-len(survivors)-len(pending),
                explained=len(survivors),timeout=len(pending))
    if pending:
        import retry
        report['retry']=retry.verify(pending,prefix)
    return report
