"""Run the committed cases that exercise a given K file, including transitive callers."""
from pathlib import Path
from native import native_env, complete
import re, os, subprocess, tempfile, sys, json
from harvest import replay, limited

from join import join

def focused(program, targets):
    # Keep complete declarations in their original order, including annotations.
    fields = re.split(r'(?m)(?=^(?:@|(?:pub )?(?:fn|record|sum|const) ))', program)
    units={}
    prefix=''
    for chunk in fields:
        m=re.match(r'(?:pub )?(?:fn|record|sum|const) (\w+)',chunk)
        if not m:
            prefix+=chunk
            continue
        assert m[1] not in units,m[1]
        units[m[1]]=prefix+chunk
        prefix=''
    deps={name:set(re.findall(r'\b\w+\b',body))&units.keys() for name,body in units.items()}
    def closure(start):
        found=set(start)
        todo=list(start)
        while todo:
            more=deps[todo.pop()]-found
            found.update(more)
            todo.extend(more)
        return found
    targets=targets|{n+"_limited" for n in targets}
    cases=[n for n in units if n.startswith("test_") and closure([n]) & targets]
    assert cases,targets
    keep=closure(cases)
    return ''.join(body for name,body in units.items() if name in keep)

if __name__=='__main__':
    # A seeded broken loop can otherwise spend hours walking one tick
    # at a time. Limit CPU (not elapsed time) of each test subprocess.
    import resource
    resource.setrlimit(resource.RLIMIT_CPU,(12,16))
    raw=join(join(['order','hosted']).split())
    vectors=limited(raw)+join(['oracle/vectors.lsrk','oracle/schemas.lsrk'])+replay(Path('oracle/state.txt').read_text().splitlines())
    targets=set(re.findall(r'(?m)^(?:pub )?fn (\w+)',join(sys.argv[1:])))
    with tempfile.TemporaryDirectory() as d:
        test=Path(d)/'focus.lsrk'
        test.write_text(focused(raw+vectors,targets))
        with native_env() as env:
            result=subprocess.run([os.environ['LASER'],'test',test,'--json'],text=True,stdout=subprocess.PIPE,env=env)
        print(result.stdout[:800])
        result.check_returncode()
        verdict=json.loads(result.stdout)
        complete(verdict,test)
        assert verdict['ok'] and verdict['passed']==test.read_text().count('pub fn test_')>0
