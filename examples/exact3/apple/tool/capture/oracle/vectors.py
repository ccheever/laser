import json
from pathlib import Path

def boolean(f,i):
    return 'true' if f&(1<<i) else 'false'

def expression(row):
    op,f,p,t,s=row.split('\t')
    op,f,p=map(int,(op,f,p))
    def render(op=op,flags=f,part=p,text=t):
        return f'at_capture_compare(op: {op}, flags: {flags}, part: {part}, text: b{text}, expected: b{s})'
    if op==90:
        msg=json.loads(s)
        n={'':0,'a UIKit field selects the shown-input session':1,
           'assertion failed: companion && !canvas':2,'assertion failed: shown':3}[msg]
        return f'at_capture_field_failure({f})=={n}'
    if op==91:
        args=', '.join(n+': '+boolean(f,i) for i,n in enumerate(['canvas','resident','companion','commands','guards']))
        return f'at_capture_dialogs({args})=={p}'
    if op in (92,93):
        seen='0'
        if op==92:
            for pair in json.loads(t).split(','):
                name,arity=pair.split(':')
                seen=f'at_capture_command(seen: {seen}, name: b"{name}", argc: {arity})'
        else: seen=str(f)
        reason=f'at_capture_refusal(seen: {seen}, canvas: {boolean(p,0)}, origin: {boolean(p,1)})'
        return f'{seen}=={f} and '+render(2,reason,op-92,'""')
    if op==94: return f'at_captured_inputs_for_plan(facts: {f}, events: b"")=={p}'
    if op==8:
        arg=f'at_capture_events(nodes: b"", events: b"", fields: {boolean(f,0)}, all_events: {boolean(f,1)}, other_native: {boolean(f,2)})'
        return render(flags=arg)
    if op==9:
        arg=f'at_capture_search({f})'
        return f'({arg}&2)=={2*p} and '+render(flags=arg)
    return render()

def replay(data):
    tests=[Path('oracle/replay.lsrk').read_text()]
    for i,line in enumerate(data.splitlines()):
        tests.append(f'pub fn test_at_{i}() -> bool:\n\treturn {expression(line)}\n')
    return '\n'.join(tests)
