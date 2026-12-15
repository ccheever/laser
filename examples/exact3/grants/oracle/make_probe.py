"""Link the mutation runner to the pinned compiler's checked interpreter."""
import json,os,subprocess,sys
from pathlib import Path
src=Path(sys.argv[1])
out=Path(sys.argv[2])
messages=subprocess.check_output(['cargo','build','--locked','--offline','--release','-p','laser-pilot','--message-format=json'],cwd=src,text=True)
cmd=['rustc','--crate-name','pilot_grants','--edition=2024','-O','-Clto=thin',str(Path('oracle/pilot.inc').resolve()),'-o',str(out)]
for line in messages.splitlines():
    msg=json.loads(line)
    for file in msg.get('filenames',[]):
        if file.endswith('.rlib'):
            cmd+=['-L','dependency='+str(Path(file).parent),'--extern',msg['target']['name']+'='+file]
subprocess.run(cmd,check=True)
