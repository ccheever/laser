"""Test one file's transitive callers against the same committed K replay."""
from pathlib import Path as P
import os, re, subprocess, sys, tempfile
from join import join

def declarations(text):
    return {m[1]:m[0] for m in re.finditer(r'^(?:pub )?(?:fn|record|const|sum) (\w+)[^\n]*(?:\n\t[^\n]*)*',text,re.M)}

def focused(src, changed):
    items=declarations(src)
    links={name:set(re.findall(r'\b\w+\b',v)) & items.keys() for name,v in items.items()}
    wanted=set()
    for name in items:
        if not name.startswith('test_aw_'): continue
        seen=set()
        pending={name}
        while pending:
            item=pending.pop()
            seen.add(item)
            pending.update(links[item]-seen)
        if seen & changed: wanted.update(seen)
    if not wanted: return src
    return '\n\n'.join(v for k,v in items.items() if k in wanted)

def run():
    file=P(sys.argv[1])
    baseline=declarations((P(os.environ['AW_ROOT'])/file).read_text())
    actual=declarations(file.read_text())
    changes={k for k in actual if actual[k]!=baseline.get(k)}
    source=join()+'\n'+P(os.environ['AW_SUITE']).read_text()
    with tempfile.TemporaryDirectory() as tmp:
        path=P(tmp)/'replay.lsrk'
        path.write_text(focused(source,changes or actual.keys()))
        if os.getenv('HOSTED_SDK'): os.environ['SDKROOT']=os.environ['HOSTED_SDK']
        # Non-advancing loop mutants must not strand native test executables.
        import resource
        resource.setrlimit(resource.RLIMIT_CPU,(12,15))
        sys.exit(subprocess.call([os.environ['LASER'],'test',path]))
if __name__=='__main__':run()
