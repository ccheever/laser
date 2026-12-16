"""Preserve event order and multiplicity, including repeated calls with equal facts."""
import base64
import hashlib
import json
from pathlib import Path
import struct
import sys
import subprocess
import os
import harness as h
sys.path.insert(0,str(Path('../geometry/oracle').resolve()))
import replay

home = Path('../oracle/turns')


def kernel():
    src = Path('../engine/lib.lsrk').read_text()
    start = src.index('@export_abi\nfn ce_post_step')
    return src[start:src.index('\n\n',start)]+'\n'+Path('../engine/revision.lsrk').read_text()


def capture(roster):
    traces = {}
    for path in sorted((h.work/'rows').iterdir()):
        assert path.name in roster,path
        table = {}
        order = bytes(table.setdefault(row, len(table)) for row, in struct.iter_unpack('<I',path.read_bytes()))
        assert order,path
        traces[path.name]=[list(table),base64.b64encode(order).decode('ascii')]
    assert traces.keys()==roster.keys(),roster.keys()-traces.keys()
    tape=h.work/'turns.jsonl'
    tape.write_text(''.join(json.dumps([name,*rows])+'\n' for name,rows in traces.items()))
    return tape


def generate(tape):
    source=(home/'replay.lsrk').read_text()
    cases={}
    n=0
    for line in tape.read_text().splitlines():
        name,rows,encoded=json.loads(line)
        order=base64.b64decode(encoded,validate=True)
        assert set(order)==set(range(len(rows))) and order and name not in cases
        post=sum(rows[key]&1 for key in order)
        cases[name]=dict(post=post,revision=len(order)-post,distinct=len(rows))
        for start in range(0,len(order),2048):
            seq=order[start:start+2048]
            data='b"'+''.join('\\x%02x'%i for i in seq)+'"'
            source+=f'\n@export_abi\nfn test_ce_turns_{n}() -> bool:\n\treturn ce_check_campaign(rows:{replay.encode(rows)},order:{data})\n'
            n+=1
    return source,n,cases


def verify(tape):
    probes,n,cases=generate(tape)
    src=kernel()
    assert src.count('if not opened: return 0')==1
    mutant=src.replace('if not opened: return 0','if opened: return 0')
    evidence=replay.verify(h.work,'campaign',src,probes,n,mutant,'invert session presence')
    if any(entry['post'] for entry in cases.values()):
        assert src.count('if clock: return 2')==1
        path=h.work/'campaign.lsrk'
        try:
            path.write_text(src.replace('if clock: return 2','if clock: return 4')+probes)
            cmd=[os.environ['LASER'],'test',path.name,'--json','--native-timeout-ms','3600000']
            neg=subprocess.run(cmd,cwd=h.work,capture_output=True,text=True)
            result=json.loads(neg.stdout)
            assert neg.returncode==1 and not result['ok'] and result['failed']>0
            assert [(e['path'],e['status']) for e in result['entries']]==[(path.name,'complete')]
            evidence['bypass_clock_failures']=result['failed']
            evidence['commands'].append('bypass raw clock refusal query in ce_post_step')
        finally:
            path.write_text(src+probes)
    evidence.update(cases=cases,sha256=hashlib.sha256(tape.read_bytes()).hexdigest())
    return evidence
