import sys,json,os
from pathlib import Path
for line in sys.stdin:
    msg=json.loads(line)
    if msg['reason']!='compiler-artifact': continue
    for name in ('audio','core','data','math'):
        if msg['target']['name']=='exact_game_'+name:
            for file in msg['filenames']:
                if file.endswith('.rlib'):
                    (Path(os.environ['S'])/(sys.argv[1]+'-'+name+'.path')).write_text(file)
