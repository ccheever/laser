"""Compile the transitive slice of the replay that reaches a changed definition."""
import re
from pathlib import Path as P

def definitions(text):
    return {m[1]:m[0] for m in re.finditer(r'(?m)^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|owner) (\w+)\b[^\n]*\n(?:(?:\t[^\n]*|//[^\n]*)?\n)*',text)}

def slice_for(text,changed):
    d=definitions(text)
    edges={k:set(re.findall(r'\b\w+\b',s))&d.keys() for k,s in d.items()}
    def closure(keys):
        keep=set(keys)
        while True:
            new=set().union(*(edges.get(k,set()) for k in keep))-keep
            if not new:return keep
            keep.update(new)
    tests=[k for k in d if k.startswith('test_ce_') and closure([k])&changed]
    if not tests:return ''
    keep=closure(tests)
    return '\n'.join(s for k,s in d.items() if k in keep)

def mutant(text,root,file):
    original=definitions((root/'input'/file).read_text())
    current=definitions(P(file).read_text())
    changed={k for k,v in original.items() if current.get(k)!=v}
    if not changed:
        # Unmodified control must pass all tests touching this file.
        changed=set(original)
    return slice_for(text,changed)
