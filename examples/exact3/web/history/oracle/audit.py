"""Run a deterministic sample of kmutate edits on every implementation."""
import json, os, re, subprocess, sys, shlex
from pathlib import Path

work=Path(os.environ['TMPDIR'])/'audit'
work.mkdir(exist_ok=True)
groups=dict(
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

def equivalent(row):
    return any(line.split('\t')[:4]==row and len(line.split('\t')[4])>25
               for line in Path('mutation-survivors.tsv').read_text().splitlines()[1:])

def results(name):
    rows=(work/(name+'.tsv')).read_text().splitlines()[1:]
    assert len(rows)==3
    for row in rows:
        file,line,kind,old,new,result,seconds,source=row.split('\t',7)
        identity=[file,line,old,new]
        if result=='SURVIVED' and equivalent(identity): result='equivalent'
        assert result in ('refused','equivalent'),(file,line,result)
        yield identity+[result]

def audit(names):
    assert {f.stem for f in Path('.').glob('*.lsrk')}==set(groups)
    failed=[]
    for name in names or groups:
        command='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B '+shlex.quote(str(Path('oracle/faults.py').resolve()))+' '+groups[name]
        args=['kmutate',name+'.lsrk','--root','.', '--seed','7','--jobs','1','--max','3','--out',str(work/(name+'.tsv')),'--run',command]
        p=subprocess.run(args,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        print(name,p.returncode,p.stdout[-800:],flush=True)
        try:
            assert '3 seeded,' in p.stdout and '0 timed out' in p.stdout
            rows=list(results(name))
            assert p.returncode==int(any(r[-1]=='equivalent' for r in rows))
        except (AssertionError,OSError,ValueError):
            failed.append(name)
    if failed:
        raise RuntimeError('unresolved mutations in '+', '.join(failed))
    if not names: report()

def report():
    table=['file\tline\twas\tbecame\tresult']
    refused=0
    for name in groups:
        for row in results(name):
            refused+=row[-1]=='refused'
            table.append('\t'.join(row))
    Path('mutation-results.tsv').write_text('\n'.join(table)+'\n')
    return dict(command='./check.sh audit',seed=7,files=len(groups),refused=refused,equivalent=len(table)-1-refused,details='mutation-results.tsv')

if __name__=='__main__':
    audit(sys.argv[1:])
