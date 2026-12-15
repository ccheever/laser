"""Batch independent negative tests, sharing only unchanged K definitions.

Clone each edited definition and all of its callers up to the selected
test, giving each variant private names. Every variant must fail on every
arm. A compiler rejection, trap or missing test fails the gate.
"""
from pathlib import Path
import re

declaration = re.compile(r'^(?:pub )?(?:fn|const) (\w+)',re.M)
symbol = re.compile(r'\b(?:mcp_\w+|MCP_\w+|test_mcp_\w+)\b')

def definitions(source):
    items = list(declaration.finditer(source))
    return {item[1]:source[item.start():next_item.start() if next_item else None]
            for item,next_item in zip(items,items[1:]+[None])}

def batch(body,support,tests):
    shared = body+support
    original = definitions(shared)
    parts = [shared]
    names = []
    for line in Path('oracle/mutants.tsv').read_text().splitlines():
        name,index,before,after = line.split('\t')
        private = name in ('cli','paths','log','publish_cap','publish_saturation')
        target = 'test_mcp_'+(name if private else index)
        assert before in body, name
        mutated = definitions(body.replace(before,after,1)+support)
        if not private:
            mutated.update(definitions(tests[int(index)]))
        changed = {key for key in original if original[key]!=mutated[key]}
        assert len(changed)==1, (name,changed)
        clone = {}
        def visit(key):
            if key in clone:
                return clone[key]
            if key not in mutated:
                return key
            text = mutated[key]
            clone[key] = key
            for callee in sorted(set(symbol.findall(text))-{key}):
                visit(callee)
            if key in changed or any(clone.get(s,s)!=s for s in symbol.findall(text)):
                clone[key] = 'test_mut_'+name if key==target else 'mut_'+name+'_'+key
                text = symbol.sub(lambda m:clone.get(m[0],m[0]),text)
                text = text.replace('@export_abi','')
                if key!=target:
                    text = text.removeprefix('pub ')
                parts.append(text)
            return clone[key]
        assert visit(target)=='test_mut_'+name, name
        names.append(name)
    return '\n'.join(parts), names
