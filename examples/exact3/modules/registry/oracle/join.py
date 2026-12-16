"""Link complete declarations from the frozen K dependencies into one translation unit."""
from pathlib import Path
import re

def join():
    own = sorted(Path('.').glob('*.lsrk'))
    paths = sorted(Path('vendor').rglob('*.lsrk')) + own
    head = re.compile(r'(?m)^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum) +(\w+)')
    items, sources = {}, {}
    for path in paths:
        text = re.sub(r'(?m)^from .* import .*','',path.read_text()).expandtabs(2)
        starts = list(head.finditer(text))
        for i,m in enumerate(starts):
            name = m[1]
            assert name not in items, (name,path,sources.get(name))
            items[name] = text[m.start():starts[i+1].start() if i+1<len(starts) else len(text)]
            sources[name] = path
    todo = {k for k,v in sources.items() if v in own}
    used = set()
    while todo:
        k = todo.pop()
        used.add(k)
        text = re.sub(r'b"(?:[^"\\]|\\.)*"|//[^\n]*','',items[k])
        todo.update((set(re.findall(r'\b\w+\b',text)) & items.keys()) - used)
    return '\n'.join(v for k,v in items.items() if k in used), sorted(set(sources[k] for k in used))

if __name__ == '__main__':
    print(join()[0])

def select(body):
    """Keep each local mutation trial small, including its transitive K dependencies."""
    head = re.compile(r'(?m)^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum) +(\w+)')
    starts=list(head.finditer(body))
    items={m[1]:body[m.start():starts[i+1].start() if i+1<len(starts) else len(body)]
           for i,m in enumerate(starts)}
    assert len(items)==len(starts)
    todo={x for x in items if x.startswith('test_')}
    used=set()
    while todo:
        name=todo.pop()
        used.add(name)
        todo.update((set(re.findall(r'\b\w+\b',items[name])) & items.keys()) - used)
    return '\n'.join(v for k,v in items.items() if k in used)
