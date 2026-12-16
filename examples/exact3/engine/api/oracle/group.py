"""Amortize compilation across independent mutations.

Copy the changed function and its transitive callers under distinct names.
Unchanged functions and immutable input bytes are shared. Each copy is
reachable only by its own tests. Fall back to isolated runs if the driver
traps or the three arms disagree about which test failed.
"""
import re
import subprocess
import os

# Every joined function here has a single-line signature and an indented
# body. An edit outside those bodies must never be silently skipped.
definition=re.compile(r'^(?:pub )?fn (\w+)\([^\n]*\n(?:[ \t][^\n]*\n|\n)*',re.M)
calls=re.compile(r'\b(\w+)(?=\()')
def bundle(source, changes):
    # Intern each replay chunk once even when all edits affect ea_vector.
    def intern(m):
        return f'const EA_BATCH_{m[1]}: Slice[u8]={m[2]}\n{m[0].replace(m[2],"EA_BATCH_"+m[1])}'
    source=re.sub(r'pub fn test_ea_small_(\d+)\(\) -> bool:\n\tfacets no_gc, fuel\n\treturn ea_replay\((b"[^"]+")\)',intern,source)
    functions={m[1]:m[0] for m in definition.finditer(source)}
    refs={k:set(calls.findall(v))-{k} for k,v in functions.items()}
    text=[source]
    for number,(label,old,new) in changes:
        assert source.count(old)==1,label
        root,=[k for k,v in functions.items() if old in v]
        affected={root}
        while True:
            more={k for k,v in refs.items() if v & affected}-affected
            if not more: break
            affected.update(more)
        assert any(k.startswith('test_ea_') for k in affected),label
        def renamed(m):
            k=m[1]
            if k not in affected: return k
            if k.startswith('test_ea_'): return f'test_ea_fault{number}_'+k[8:]
            return f'ea_fault{number}_'+k
        for k,v in functions.items():
            if k in affected: text.append(calls.sub(renamed,v.replace(old,new)))
    return '\n'.join(text)

def run(path, code):
    path.write_text(code)
    return subprocess.run([os.environ['LASER'],'test',path,'--target=native64','--native-timeout-ms','3600000'],
                          stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)

def check(path,source,changes):
    run_all=run(path,bundle(source,changes))
    # Count only a concrete false result from all three arms in that
    # variant. A compiler failure or another variant failing cannot count.
    hits={}
    for line in run_all.stdout.splitlines():
        m=re.match(r'  FAIL (test_ea_fault(\d+)_\w+): pilot=Ok\(0\)',line)
        if m and all(f'arm{i}=\x60{m[1]} 0 0\x60' in line for i in (1,2)):
            hits[int(m[2])]=line
    if not run_all.returncode or not hits:
        print(run_all.stdout[:450],flush=True)
    for i,(name,old,new) in changes:
        if i in hits and run_all.returncode:
            print(name,hits[i],flush=True)
        else:
            # Also covers expected traps. Require an actual test failure.
            result=run(path,source.replace(old,new))
            print(name,result.stdout[:350],flush=True)
            if not (result.returncode and 'FAIL test_ea_' in result.stdout):
                yield name
