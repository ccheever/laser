"""Share unchanged declarations between independent, deliberately failing tests."""
from pathlib import Path
import re
from replay import cases, joined

# Clone only the path from the chosen test to the changed function. Never
# change an expectation. Every copy still calls the ordinary providers.
def program():
    source=joined()
    data=source+'\n'+cases()
    defs={m[1]:m[0] for m in re.finditer(r'^(?:pub )?fn (\w+)\(.*(?:\n[\t ].*)*',data,re.M)}
    output=[source]
    names=[]
    for line in Path('oracle/mutations.tsv').read_text().splitlines():
        name,test,target,old,new=line.split('\t')
        names.append(name)
        suffix='_fault_'+name
        assert defs[target].count(old)==1,line
        visited={}
        def clone(key):
            if key in visited: return visited[key]
            body=defs[key]
            if key==target:
                body=body.replace(old,new)
            changed=key==target
            for callee in set(re.findall(r'\b(aa_\w+)\(',body))-{key}:
                if callee in defs and clone(callee):
                    changed=True
                    body=body.replace(callee+'(',callee+suffix+'(')
            if changed:
                output.append(body.replace(key+'(',key+suffix+'('))
            visited[key]=changed
            return changed
        assert clone('test_aa_'+test),line
    # Helpers which the changed function calls outside the mutated path.
    for key,body in defs.items():
        if key.startswith('aa_') and body not in source: output.append(body)
    return '\n'.join(output)+'\n',names

if __name__=='__main__':
    import os
    data,names=program()
    print(len(names))
    Path(os.environ['TMPDIR'],'faults.lsrk').write_text(data)
