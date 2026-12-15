"""Prune functions outside the transitive call graph of selected K tests."""
import re

definition = re.compile(r'^(?:@export_abi\n)?(?:pub )?(?:fn|record|const|sum) (\w+)', re.M)

def items(text):
    matches = list(definition.finditer(text))
    for i,m in enumerate(matches):
        stop = matches[i+1].start() if i+1<len(matches) else len(text)
        yield m[1], text[m.start():stop]

def reachable(code):
    deps = {k: set(re.findall(r'\b\w+\b', re.sub(r'b"(?:\\.|[^"\\])*"','',v))) & code.keys() for k,v in code.items()}
    def closure(names):
        live=set(names)
        todo=list(names)
        while todo:
            key=todo.pop()
            todo.extend(deps[key]-live)
            live.update(deps[key])
        return live

    return closure
