"""Publish counts beside the full per-test call and comparison logs."""
import json,sys,hashlib
from pathlib import Path

def record(status):
    p=Path('evidence.json')
    info=json.loads(p.read_text())
    path=Path('oracle/integration.json')
    paired=json.loads(path.read_text())
    row=dict(command='python3 -Bu oracle/integrate.py',exit=status,
             detail=str(path),sha256=hashlib.sha256(path.read_bytes()).hexdigest())
    row.update({k:paired[k] for k in ('rung3','only_stock','only_adapted')})
    row['runs']=[{k:v for k,v in r.items() if k!='failures'} for r in paired['runs']]
    hits=paired.get('calls',{})
    row['trace_command']='it --exact <case> (FP_TRACE enabled)'
    row['traced']=len(hits)
    row['entered_k']=sum(bool(s) for s in hits.values())
    info['rungs']['3']=[row]
    p.write_text(json.dumps(info,indent=2)+'\n')
    print('K calls in',row['entered_k'],'of',len(hits),'cases. Added failures:',row['only_adapted'])
    print('Integrated rung passed:',row['rung3'])

if __name__=='__main__': record(int(sys.argv[1]))
