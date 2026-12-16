"""Run a deterministic sample of kmutate edits on every implementation."""
import hashlib, json, re
from collections import Counter
import os, subprocess, sys
from pathlib import Path

work=Path(os.environ['TMPDIR'])/'audit'
work.mkdir(exist_ok=True)
groups=dict(
    wide="history_part",
    script_parts="script_part",
    bytes='persist_commit persist_init tab_emit window_hash route_instances',
    route_moves='stores_live',
    route_instance_plan='instance_plan instance_edit',
    route_instances='route_instances instance_depths',
    route_fragments='fragment_href fragment_link',
    route_window='window_hash window_enabled window_emit route_split_emit',
    web_keep='keep_indices web_keep_emit keep_wire keep_digest',
    web_persist='persist_init persist_commit persist_slots persist_emit',
    settings_shape='settings_shape',
    web_settings='settings_read persist_emit',
    route_kept_type='kept_type',
    route_kept_paths='kept_paths kept_frame',
    route_kept_keys='kept_keys kept_scope',
    route_kept_session='kept_session kept_select kept_note',
    route_kept='kept_wire route_kept_emit',
    route_scroll='scroll_selector route_scroll_emit',
    route_scroll_tree='scroll_kinds scroll_tree scroll_enabled scroll_mount scroll_scope',
    route_scroll_facts='scroll_frames scroll_client',
    route_split_cold='split_stack split_columns split_modal',
    route_split_policy='split_policy split_property split_witness',
    route_split='route_split_emit split_site split_style',
    tab_keys='tab_emit tab_install tab_select tab_guards',
)

def sample_size(name):
    return 12 if name in ('web_settings','route_split','route_instances') else 6

def equivalent(row):
    return any(line.split('\t')[:4]==row and len(line.split('\t')[4])>25
               for line in Path('mutation-survivors.tsv').read_text().splitlines()[1:])

def results(name):
    rows=(work/(name+'.tsv')).read_text().splitlines()[1:]
    assert len(rows)==sample_size(name)
    for row in rows:
        file,line,kind,old,new,result,seconds,source=row.split('\t',7)
        identity=[file,line,old,new]
        if result=='SURVIVED' and equivalent(identity): result='equivalent'
        assert result in ('refused','equivalent'),(file,line,result)
        yield identity+[result]

def products():
    wasm=os.environ.get('HISTORY_TEST_WASM')=='1'
    return Path('mutation-wasm.tsv' if wasm else 'mutation-results.tsv'),Path('mutation-wasm.json' if wasm else 'mutation-results.json')

def fingerprint(name,root=Path('.')):
    # A sampled edit is tested by every entry that reaches the edited block
    # (faults.py --reach), so every committed vector and test is an input.
    h=hashlib.sha256()
    def add(s):
        h.update(s.encode())
        h.update(b'\0')
    # The joined closure may take any group or vendored K file, and a
    # result holds for one compiler only (WORKAROUNDS, 2026-12-15 item 6).
    add('8 reach '+str(sample_size(name)))
    add(os.environ['K_PIN'])
    add((root/(name+'.lsrk')).read_text())
    for p in ('oracle/vectors.tsv','oracle/refusals.tsv','oracle/checked.tsv','oracle/edges.tsv','oracle/extra.lsrk','oracle/plan_model.py','oracle/faults.py'):
        add((root/p).read_text())
    shared=sorted(root.glob('*.lsrk'))+sorted((root/'vendor').rglob('*.lsrk'))+[root/'../types.lsrk']
    for p in shared:
        add(p.relative_to(root).as_posix() if p.is_relative_to(root) else p.name)
        add(p.read_text())
    return h.hexdigest()

def record(name,rows,pin,root=Path('.')):
    assert len(rows)==sample_size(name)
    return dict(pin=pin,inputs=fingerprint(name,root),results=hashlib.sha256(('\n'.join(rows)+'\n').encode()).hexdigest())

def audit(names):
    assert {f.stem for f in Path('.').glob('*.lsrk')}==set(groups)
    target,manifest=products()
    previous=json.loads(manifest.read_text()) if manifest.exists() else {}
    table=target.read_text().splitlines()[1:] if target.exists() else []
    rows={}
    updates={}
    failed=[]
    for name in names or groups:
        cached=[line for line in table if line.startswith(name+'.lsrk\t')]
        entry=previous.get(name)
        if not names and entry and len(cached)==sample_size(name) and entry==record(name,cached,entry['pin']):
            for line in cached:
                fields=line.split('\t')
                assert fields[-1]=='refused' or fields[-1]=='equivalent' and equivalent(fields[:4])
            print('retaining',name,entry['pin'],flush=True)
            rows[name]=cached
            updates[name]=entry
            continue
        command='if [ -n "$BASH_ENV" ]; then . "$BASH_ENV"; fi; python3 -B "$HISTORY_GROUP/oracle/faults.py" --reach '+name+'.lsrk'
        count=sample_size(name)
        args=['kmutate',name+'.lsrk','--root','.', '--seed','7','--jobs','2','--max',str(count),'--out',str(work/(name+'.tsv')),'--run',command]
        p=subprocess.run(args,env=dict(os.environ,HISTORY_GROUP=str(Path.cwd())),text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        print(name,p.returncode,p.stdout[-800:],flush=True)
        try:
            assert f'{count} seeded,' in p.stdout and '0 timed out' in p.stdout
            sampled=list(results(name))
            assert p.returncode==int(any(r[-1]=='equivalent' for r in sampled))
            rows[name]=['\t'.join(r) for r in sampled]
            updates[name]=record(name,rows[name],os.environ['K_PIN'])
        except (AssertionError,OSError,ValueError):
            failed.append(name)
    if failed:
        raise RuntimeError('unresolved mutations in '+', '.join(failed))
    if not names:
        target.write_text('file\tline\twas\tbecame\tresult\n'+''.join(line+'\n' for name in groups for line in rows[name]))
        manifest.write_text(json.dumps(updates,indent=2)+'\n')
        return report()

def report():
    target,manifest=products()
    pins=json.loads(manifest.read_text())
    table=target.read_text().splitlines()[1:]
    for name in groups:
        lines=[line for line in table if line.startswith(name+'.lsrk\t')]
        assert pins[name]==record(name,lines,pins[name]['pin'])
    refused=sum(line.endswith('\trefused') for line in table)
    return dict(command='./check.sh wasm-audit' if target.name=='mutation-wasm.tsv' else './check.sh audit',
        seed=7,files=len(groups),refused=refused,equivalent=len(table)-refused,details=str(target),
        provenance=str(manifest),files_per_pin=dict(Counter(e['pin'] for e in pins.values())))

if __name__=='__main__':
    audit(sys.argv[1:])
