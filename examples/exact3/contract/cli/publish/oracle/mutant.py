"""Replay fixed answers in kmutate's copy without Cargo or regeneration."""
from check import root,work,source,replay,laser
from pathlib import Path
import subprocess,tempfile,resource,sys,re

def focused(code,module):
    # Select only tests whose transitive call graph reaches this file.
    # Keep records, sums and constants together, prune unused functions.
    code='\n'.join(line for line in code.splitlines() if line.strip() and not line.startswith('//'))
    funcs={m[1]:m[0] for m in re.finditer(
        r'(?m)^(?:@export_abi\n)?(?:pub )?fn (\w+)[^\n]*(?:\n\t[^\n]*)*',code)}
    def closure(names):
        todo=list(names)
        seen=set()
        while todo:
            name=todo.pop()
            if name in seen: continue
            seen.add(name)
            todo.extend(set(re.findall(r'\b\w+\b',funcs[name])) & funcs.keys() - seen)
        return seen
    owned=set(re.findall(r'(?m)^(?:pub )?fn (\w+)',(root/(module+'.lsrk')).read_text()))
    cases=[n for n in funcs if n.startswith('test_cli_publish_') and closure([n]) & owned]
    assert cases, module
    keep=closure(cases)
    return re.sub(r'(?m)^(?:@export_abi\n)?(?:pub )?fn (\w+)[^\n]*(?:\n\t[^\n]*)*',
                  lambda m: m[0] if m[1] in keep else '',code)

if __name__=='__main__':
    # A comparison fault can remove the only exit of a native loop.
    resource.setrlimit(resource.RLIMIT_CPU,(45,46))
    with tempfile.TemporaryDirectory(dir=work) as d:
        p=Path(d)/'mutated.lsrk'
        code=source(root)+'\n'+replay()
        p.write_text(focused(code,sys.argv[1]) if sys.argv[1:] else code)
        raise SystemExit(subprocess.call([laser,'test',p]))
