"""Exact filenames and bytes from the unmodified Rust publication matrix."""
import hashlib
import json
import os
import platform
import re
import shutil
import subprocess
from pathlib import Path

def inventory(site):
    return {str(f.relative_to(site)):hashlib.sha256(f.read_bytes()).hexdigest()
            for f in sorted(site.rglob('*')) if f.is_file()}

def control(w,rust,stage,clean):
    path=w/'stock-site'
    if path.exists():shutil.rmtree(path)
    cmd=['cargo','test','--offline','--locked','-p','exact-static-web','--test','route_requests','--','--exact','publish_route_requests']
    if platform.system()=='Darwin':
        cmd=['sandbox-exec','-p','(version 1)(allow default)(deny network*)']+cmd
    stage['commands'].append('EXACT_ROUTE_REQUESTS_OUT=$TMPDIR/stock-site '+' '.join(cmd))
    result=subprocess.run(cmd,cwd=rust,env=dict(os.environ,EXACT_ROUTE_REQUESTS_OUT=str(path)),
                          stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    out=clean(result.stdout)
    failures=re.findall(r'(?m)^.*? (?:raw|brotli): \d+ exceeds \d+$',out)
    stage['stock_request']={'exit':result.returncode,'ceilings':len(failures)}
    if result.returncode:
        dest=Path('oracle/failures/stock.txt')
        dest.parent.mkdir(exist_ok=True)
        dest.write_text(out)
    stock=inventory(path)
    assert stock and stock==json.loads(Path('oracle/publication.json').read_text())
    linked=inventory(w/'linked-site')
    diff=sorted(k for k in stock.keys()|linked.keys() if stock.get(k)!=linked.get(k))
    stage['publication']=dict(stock=len(stock),linked=len(linked),differences=diff)
    if diff:raise ValueError(f'{len(diff)} publication differences')

