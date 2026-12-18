"""Inspect the supplied linked target and compiler outputs. Never emit code."""
import json, re, subprocess, difflib, sys
from pathlib import Path
def disasm(path):
    text=subprocess.check_output(['llvm-objdump','-d','--disassemble-symbols=_gold_fit,_gold_hit',path],text=True)
    symbols={}
    current=None
    for line in text.splitlines():
        name=re.match(r'^([0-9a-f]+) <_gold_(fit|hit)>:',line)
        if name:
            current=[]
            symbols[name[2]]=(int(name[1],16),current)
        elif current is not None:
            code=re.match(r'^\s*([0-9a-f]+):\s+([0-9a-f]{8})\s+(.+)$',line)
            if code: current.append((int(code[2],16),code[3]))
    return symbols

def words(code):
    return [v for v,_ in code]
target=disasm(sys.argv[1])
out=Path(sys.argv[2])
local=disasm(out/'testk')
for f,n in [('fit',512),('hit',540)]:
    addr,raw=target[f]
    assert len(raw)*4==n and addr%32==0
    p,k=local[f]
    ops=json.loads((out/(f+'.json')).read_text())['code']
    graph=[int(op['word'],16) for op in ops]
    match=difflib.SequenceMatcher(None,words(raw),graph,autojunk=False)
    print(f'{f}: target {addr:#x}, {n} bytes. native K {p:#x}, {len(k)*4} bytes, mod32={p%32}.')
    print('  same linked words?',words(raw)==words(k),'stack or non-leaf instructions:',[s for _,s in k if re.search(r"\b(?:sp|bl|blr)\b",s)])
    print(f'  first target and native words {raw[0][0]:08x}, {k[0][0]:08x}. Private graph {len(graph)*4} bytes before instrumentation.')
    print('  identical graph runs >= 2 instructions (target byte, graph byte, count):',[(4*a,4*b,m) for a,b,m in match.get_matching_blocks() if m>=2])
    assert p%32==0 and words(raw)!=words(k)
    assert not any(re.search(r"\b(?:sp|bl|blr)\b",s) for _,s in k)
    if f=='fit':
        assert graph[82:94]==words(raw)[56:68]
