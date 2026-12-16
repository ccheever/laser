"""Supply consistent synthetic measurements for standalone CLI checks."""
import json
import os
from pathlib import Path
import sys

script=Path(sys.argv[1])
assert script.resolve().is_relative_to(Path(os.environ['LC_COPY']).resolve())
print('ready' if script.name=='browser-v2.mjs' else '[13,11]',flush=True)
for line in sys.stdin.buffer:
    documents=json.loads(line)['documents']
    with open(os.environ['LC_TRANSCRIPT'],'ab') as out:
        out.write(script.name.encode()+b' '+line)
    print(json.dumps([[[i,0,20,30,20,30] for i in range(html.count(' data-box="'))]
                      for html in documents]),flush=True)
