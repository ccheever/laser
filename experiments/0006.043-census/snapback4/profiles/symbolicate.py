#!/usr/bin/env python3
"""Resolve EACH sampled address using samply's DWARF symbol server.
The --unstable-presymbolicate sidecar deduplicates by symbol and does not retain
per-address inline locations. Load a copy without its sidecar for exact locations.
Usage: python3 symbolicate.py RAW_DIRECTORY [PORT=39273]
Starts and terminates only its own local samply child. No external HTTP service.
"""
import bisect
import gzip
import json
import pathlib
import re
import shutil
import subprocess
import sys
import urllib.request

def resolve_stubs(profile, results):
    # Mach-O import stubs have no DWARF functions. Name their 12-byte entries
    # using the linker's indirect symbol table rather than classifying hex PCs.
    stubs={}
    for li,lib in enumerate(profile['libs']):
        path=lib['path']
        if '/laser-lanes/_src/snapback4-target/' not in path:
            continue
        text=subprocess.check_output(['otool','-Iv',path],text=True)
        rows=[]
        for line in text.splitlines():
            m=re.match(r'0x([0-9a-f]+)\s+\d+\s+(\S+)',line)
            if m:
                # Only the first table is __TEXT,__stubs (arm64, 12 bytes).
                address=int(m[1],16)-0x100000000
                rows.append((address,m[2]))
            elif rows and line.startswith('Indirect symbols'):
                break
        stubs[li]=rows
    for li,address,info in results:
        if info.get('function') or li not in stubs:
            continue
        rows=stubs[li]
        i=bisect.bisect_right([r[0] for r in rows],address)-1
        if i>=0 and rows[i][0] <= address < rows[i][0]+12:
            info['function']=rows[i][1]+' [Mach-O import stub]'
    return results

raw = pathlib.Path(sys.argv[1])
port = int(sys.argv[2]) if len(sys.argv)>2 else 39273
scratch = raw/'dwarf'
scratch.mkdir(exist_ok=True)
for path in sorted(raw.glob('*.json.gz')):
    if any(x in path.name for x in ['.stacks.', '.addresses.']):
        continue
    output = path.with_name(path.name.replace('.json.gz','.addresses.json.gz'))
    if output.exists():
        profile=json.load(gzip.open(path))
        results=resolve_stubs(profile,json.load(gzip.open(output)))
        with gzip.open(output,'wt') as f:
            json.dump(results,f)
        continue
    profile = json.load(gzip.open(path))
    addresses = set()
    for t in profile['threads']:
        for i, address in enumerate(t['frameTable']['address']):
            fu = t['frameTable']['func'][i]
            resource = t['funcTable']['resource'][fu]
            if resource is not None and resource >= 0:
                li = t['resourceTable']['lib'][resource]
                if li is not None:
                    addresses.add((li,address))
    addresses = sorted(addresses)
    shutil.copyfile(path,scratch/'profile.json.gz')
    server = subprocess.Popen(['samply','load','--no-open','--port',str(port),str(scratch/'profile.json.gz')],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    try:
        while True:
            line=server.stdout.readline()
            if not line:
                raise RuntimeError('samply symbol server did not start')
            match=re.search(r'symbolServer=http%3A%2F%2F127.0.0.1%3A\d+%2F([a-z0-9]+)',line)
            if match:
                url=f'http://127.0.0.1:{port}/{match[1]}/symbolicate/v5'
                break
        maps=[[li['debugName'],li['breakpadId']] for li in profile['libs']]
        results=[]
        for start in range(0,len(addresses),2000):
            batch=addresses[start:start+2000]
            query={'memoryMap':maps,'stacks':[[[li,addr]] for li,addr in batch]}
            request=urllib.request.Request(url,json.dumps(query).encode(),{'Content-Type':'application/json'})
            response=json.load(urllib.request.urlopen(request,timeout=120))
            for (li,addr),stack in zip(batch,response['results'][0]['stacks']):
                results.append([li,addr,stack[0]])
        results=resolve_stubs(profile,results)
        with gzip.open(output,'wt') as f:
            json.dump(results,f)
        print(path.name,len(results),'addresses resolved',flush=True)
    finally:
        server.terminate()
        server.wait(timeout=20)
