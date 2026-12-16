import hashlib, json, struct
from pathlib import Path
from traces import literal

def observed():
    source=[]
    def line(s): source.append('\t'+s)
    count=0
    # Additional gates exercise the private order of refusal and mismatch checks.
    gates = set(Path('oracle/gates.jsonl').read_text().splitlines())
    gates.update(['[true,true,true,false,false,false,true,true,71]',
        '[false,true,false,true,false,false,true,true,72]',
        '[true,true,false,false,false,false,true,false,75]',
        '[false,true,true,false,true,true,false,false,1]'])
    source.append('pub fn test_lo_queue_gates() -> bool:')
    for row in sorted(gates):
        p,c,u,s,f,interrupt,w,index,answer=json.loads(row)
        args=', '.join(f'{k}: {str(v).lower()}' for k,v in zip(['passed','checks','unchecked','skipped','failures'],[p,c,u,s,f]))
        line(f'if lo_queue_verify({args}, interruption: b"{"interrupted:" if interrupt else ""}", worktree: b"{int(w)}", index: b"{int(index)}", tree: b"1")!={answer}: return false')
    line('return true')
    rows=Path('oracle/runs.jsonl').read_text().splitlines()
    kinds=['check-failed','interrupted','merge-conflict','message','ownership','table-schema']
    scenarios=set()
    for row in rows:
        op,tip,branch,msg,owner,override,deny,passed,landed,gate,cleanup,errors,summary,skipped,authorized,budget=json.loads(row)
        assert passed== (len(errors)==0) and landed==(passed and op==1)
        mask=0
        for command,kind in errors:
            mask|=1<<kinds.index(kind)
        scenarios.add((op,tip,branch,msg,owner,override,deny,passed,landed,gate,cleanup,mask,
                       errors[0][0] if errors else '',summary or '', '\0'.join(skipped)))
    for i,scenario in enumerate(sorted(scenarios,key=str)):
        op,tip,branch,msg,owner,override,deny,passed,landed,gate,cleanup,mask,cmd,summary,skipped=scenario
        fields=['.',branch,msg,owner,override,'cache','deny' if deny else None]
        data=b''
        words=[j if s is not None else 0xffffffff for j,s in enumerate(fields)]+[tip]
        for field in fields:
            value=(field or '').encode()
            words.extend([len(data),len(value)])
            data+=value
        inp=literal(struct.pack('<22Q',*words)+data)
        source.append(f'pub fn test_lo_queue_observed_{i}() -> bool:')
        line('var state: FixedArray[u64,35]=fixed_new()')
        line('var dst: FixedArray[u8,1024]=fixed_new()')
        line(f'if not lo_queue_options(input: {inp}, operation: {op}, edit s: state.as_mut_slice()): return false')
        line(f'if state[17]!={int(tip)} or state[30]!={int(bool(override and override.strip()))}: return false')
        line(f'state[28]={int(landed)}')
        line(f'state[26]={int(gate)}')
        line(f'state[29]={int(cleanup)}')
        line(f'state[34]={int(bool(mask))}')
        line('let end=lo_queue_verdict(edit s: state.as_mut_slice(), edit bytes: dst.as_mut_slice())')
        line(f'if end!=0 or dst[8]!={int(passed)} or dst[80]!={0 if summary else 255}: return false')
        if cmd:
            line(f'let command=lo_queue_render(code: {80+op}, a: {literal(branch.encode())}, b: {literal(owner.encode())}, c: b"", d: b"", edit dst: dst.as_mut_slice())')
            line(f'if command!={len(cmd.encode())} or not dst.as_slice().eq_at(0,{literal(cmd.encode())}): return false')
        if summary:
            line(f'let n=lo_queue_summary(mask: {mask}, edit dst: dst.as_mut_slice())')
            line(f'if n!={len(summary.encode())} or not dst.as_slice().eq_at(0,{literal(summary.encode())}): return false')
        if skipped:
            line('let m=lo_queue_render(code: 84, a: b"", b: b"", c: b"", d: b"", edit dst: dst.as_mut_slice())')
            line(f'if m!={len(skipped.encode())} or not dst.as_slice().eq_at(0,{literal(skipped.encode())}): return false')
        line('return true')
    source.append('pub fn test_lo_queue_directory() -> bool:')
    line('var scratch: FixedArray[u8,16]=fixed_new()')
    line('var dst: FixedArray[u8,64]=fixed_new()')
    directory=b'/git'
    line('let short=lo_queue_directory(common: b"/git", edit scratch: scratch.as_mut_slice().take_mut(11), edit dst: dst.as_mut_slice())')
    line('if short!=0x800000000000000c: return false')
    line('let size=lo_queue_directory(common: b"/git", edit scratch: scratch.as_mut_slice(), edit dst: dst.as_mut_slice())')
    digest=hashlib.sha256(struct.pack('<Q',len(directory))+directory).hexdigest()[:16]
    line(f'return size==34 and dst.as_slice().eq_at(0,b"queue/{digest}/integration")')
    return '\n'.join(source)+'\n',len(scenarios),len(gates)
