"""Run all tests transitively calling the chosen implementation.

Join from this copy, then drop unrelated declarations before compiling.
Include every test for a touched file, even if the mutation disconnected
an individual helper from its callers.
"""
from join import joined,root
from paint import generate
from ranges import replay
from pathlib import Path
import json, os, re, subprocess, sys

def program(name):
    rows=json.loads((root/'oracle/paint.json').read_text())
    shifts=list(map(json.loads,(root/'oracle/shifts.jsonl').read_text().splitlines()))
    source=joined(True)+'\n'.join(generate(rows))+'\n'+'\n'.join(replay(shifts))+'\n'
    decl=r'^(?:@\w+\n)*(?:pub )?(?:fn|record|const|enum|struct) (\w+)'
    matches=list(re.finditer(decl,source,re.M))
    sections={m[1]:source[m.start():matches[i+1].start() if i+1<len(matches) else len(source)] for i,m in enumerate(matches)}
    refs={n:set(re.findall(r'\b\w+\b',body))&sections.keys() for n,body in sections.items()}
    touched=set(re.findall(decl,(root/(name+'.lsrk')).read_text(),re.M))
    while True:
        more=touched|{n for n in sections if refs[n]&touched}
        if more==touched: break
        touched=more
    chosen={n for n in touched if n.startswith('test_web_edits_')}
    assert chosen
    while True:
        more=set.union(chosen,*(refs[n] for n in chosen))
        if more==chosen: break
        chosen=more
    return ''.join(body for n,body in sections.items() if n in chosen)

if __name__=='__main__':
    src=Path(os.environ['TMPDIR'])/'focused.lsrk'
    src.write_text(program(sys.argv[1]))
    p=subprocess.run([os.environ['LASER'],'test',src,'--json'],cwd=src.parent,stdout=subprocess.PIPE)
    print(p.stdout[:1000])
    r=json.loads(p.stdout)
    assert p.returncode==0 and r['ok'] and r['passed'] and len(r['arms'])==3
