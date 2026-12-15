"""Run all tests transitively calling the chosen implementation.

Join from this copy, then drop unrelated declarations before compiling.
Use declaration digests to identify the changed function. Always include
committed vectors. The baseline covers the entire file.
"""
from join import joined,root
from paint import generate
from ranges import replay
from pathlib import Path
import hashlib, json, os, re, subprocess, sys

def digests(path):
    source=path.read_text()
    starts=list(re.finditer(r'^(?:pub )?(?:fn|record|const|enum|struct) (\w+)',source,re.M))
    return {m[1]:hashlib.sha256(source[m.start():starts[i+1].start() if i+1<len(starts) else len(source)].encode()).hexdigest()
            for i,m in enumerate(starts)}


def program(name):
    rows=json.loads((root/'oracle/paint.json').read_text())
    shifts=list(map(json.loads,(root/'oracle/shifts.jsonl').read_text().splitlines()))
    source=joined(True)+'\n'.join(generate(rows))+'\n'+'\n'.join(replay(shifts))+'\n'
    decl=r'^(?:@\w+\n)*(?:pub )?(?:fn|record|const|enum|struct) (\w+)'
    matches=list(re.finditer(decl,source,re.M))
    sections={m[1]:source[m.start():matches[i+1].start() if i+1<len(matches) else len(source)] for i,m in enumerate(matches)}
    refs={n:set(re.findall(r'\b\w+\b',body))&sections.keys() for n,body in sections.items()}
    hashes=digests(root/(name+'.lsrk'))
    base=json.loads(os.getenv('WEB_EDITS_DIGESTS','{}'))
    touched={n for n in hashes if hashes[n]!=base.get(n)} or set(hashes)
    changed=touched.copy()
    while True:
        more=touched|{n for n in sections if refs[n]&touched}
        if more==touched: break
        touched=more
    chosen={n for n in touched if n.startswith('test_web_edits_')}
    if not chosen:
        # Unreferenced helpers still compile, and all committed tests run.
        chosen={n for n in sections if n.startswith('test_web_edits_')}
    if not any(re.search(r'_\d+$',n) for n in chosen):
        chosen.add(next(n for n in sections if n.startswith('test_web_edits_eligible_')))
    chosen.update(changed)
    while True:
        more=set.union(chosen,*(refs[n] for n in chosen))
        if more==chosen: break
        chosen=more
    return ''.join(body for n,body in sections.items() if n in chosen)

if __name__=='__main__':
    # A mutant can delete the zero-progress decoder guard. Pilot has
    # fuel, but neither native test process has a fuel counter. Bound
    # each process by CPU time, so a busy machine can still make progress.
    if os.getenv('KMUTATE_ROOT'):
        import resource
        soft,hard=resource.getrlimit(resource.RLIMIT_CPU)
        bound=min([60]+[n for n in (soft,hard) if n!=resource.RLIM_INFINITY])
        resource.setrlimit(resource.RLIMIT_CPU,(bound,hard))
    src=Path(os.environ['TMPDIR'])/'focused.lsrk'
    src.write_text(program(sys.argv[1]))
    p=subprocess.run([os.environ['LASER'],'test',src,'--json'],cwd=src.parent,stdout=subprocess.PIPE)
    print(p.stdout[:1000])
    r=json.loads(p.stdout)
    assert p.returncode==0 and r['ok'] and r['passed'] and len(r['arms'])==3
