import json, os, subprocess, tempfile
from pathlib import Path

def verify(work, laser, source, replay, log):
    seeds = [
        ('route.key==group.key','route.key!=group.key'),
        ('if held: picked=0', 'if held: picked=first'),
        ('if row.back!=0:', 'if row.back==0:'),
        ('tab.direct==0 or', 'tab.direct==1 or'),
        ('picked==0 and cp_tabs_named', 'picked!=0 and cp_tabs_named'),
        ('if group.visited: continue', 'if not group.visited: continue'),
    ]
    for before, after in seeds:
        assert source.count(before)==1, before
        (work/'fault.lsrk').write_text(source.replace(before,after)+replay)
        args=[laser,'test','fault.lsrk','--json','--pilot-fuel','200000000']
        result=subprocess.run(args,cwd=work,capture_output=True,text=True)
        summary=json.loads(result.stdout)
        entry=summary['entries'][0]
        assert result.returncode==1 and entry['status']=='complete' and summary['failed']>0, (before,summary)
        row=dict(command='$LASER test fault.lsrk --json --pilot-fuel 200000000',mutation=[before,after],
                 exit=result.returncode,refused=summary['failed'])
        log.append(row)
        print(row,flush=True)
