"""Run a deterministic sample of kmutate edits on every implementation."""
import json, os, re, subprocess, sys, shlex
from pathlib import Path

work=Path(os.environ['TMPDIR'])/'audit'
work.mkdir(exist_ok=True)
groups=dict(
    bytes='persist_commit persist_init tab_emit window_hash',
    route_moves='stores_live',
    route_instances='route_instances instance_depths',
    route_fragments='fragment_href fragment_link',
    route_window='window_hash window_enabled window_emit route_split_emit',
    web_keep='keep_indices web_keep_emit keep_wire keep_digest',
    web_persist='persist_init persist_commit persist_slots persist_emit',
    settings_shape='settings_shape',
    web_settings='settings_read persist_emit',
    route_kept='kept_wire route_kept_emit',
    route_scroll='scroll_selector route_scroll_emit',
    route_scroll_facts='scroll_frames scroll_client',
    route_split='route_split_emit split_site split_style',
    tab_keys='tab_emit tab_install tab_select tab_guards',
)

def audit(names):
    assert {f.stem for f in Path('.').glob('*.lsrk')}==set(groups)
    failed=[]
    for name in names or groups:
        command='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B '+shlex.quote(str(Path('oracle/faults.py').resolve()))+' '+groups[name]
        args=['kmutate',name+'.lsrk','--root','.', '--seed','7','--jobs','1','--max','3','--out',str(work/(name+'.tsv')),'--run',command]
        p=subprocess.run(args,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        print(name,p.returncode,p.stdout[-800:],flush=True)
        if p.returncode or '3 seeded, 3 refused, 0 timed out' not in p.stdout:
            failed.append(name)
    if failed:
        raise RuntimeError('unresolved mutations in '+', '.join(failed))
    if not names: report()

def report():
    table=['file\tline\twas\tbecame\tresult']
    for name in groups:
        rows=(work/(name+'.tsv')).read_text().splitlines()[1:]
        assert len(rows)==3
        for row in rows:
            file,line,kind,old,new,result,seconds,source=row.split('\t',7)
            assert result=='refused',(file,line,result)
            table.append('\t'.join([file,line,old,new,result]))
    Path('mutation-results.tsv').write_text('\n'.join(table)+'\n')
    return dict(command='./check.sh audit',seed=7,files=len(groups),refused=len(table)-1,details='mutation-results.tsv')

if __name__=='__main__':
    audit(sys.argv[1:])
