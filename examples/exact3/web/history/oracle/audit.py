"""Run the same seeded kmutate sample from each implementation file."""
import os,subprocess,sys,shlex
from pathlib import Path
work=Path(os.environ['TMPDIR'])/'audit'
work.mkdir(exist_ok=True)
groups=dict(bytes="persist_commit persist_init tab_emit window_hash",route_moves='stores_live',route_instances='route_instances instance_depths',
    route_fragments="fragment_href fragment_link",route_window='window_hash window_enabled window_emit route_split_emit',web_keep='keep_indices web_keep_emit keep_wire keep_digest',
    web_persist='persist_init persist_commit persist_slots persist_emit',web_settings='settings_read persist_emit',
    route_kept='kept_wire route_kept_emit',route_scroll='scroll_selector route_scroll_emit',
    route_split='route_split_emit split_site split_style',tab_keys='tab_emit tab_install tab_select')
def audit(names):
    for name in names or groups:
        command='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B '+shlex.quote(str(Path('oracle/faults.py').resolve()))+' '+groups[name]
        args=['kmutate',name+'.lsrk','--root','.', '--seed','7','--jobs','1','--max','3','--out',str(work/(name+'.tsv')),'--run',command]
        p=subprocess.run(args,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        print(name,p.returncode,p.stdout[-800:],flush=True)
if __name__=='__main__': audit(sys.argv[1:])
