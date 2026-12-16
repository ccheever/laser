"""Record an independent runtime trace for every unignored upstream case."""
import json,os,re,subprocess
from pathlib import Path

def cases(root,tree,folder,module):
    log=(folder/'library.log').read_text()
    binary=re.search(r'Running unittests .*? \((.+)\)',log)[1]
    tests=re.findall(r'^test ('+re.escape(module)+r'::\w+) \.\.\. ok$',log,re.M)
    assert tests,module
    record={}
    for case in tests:
        trace=folder/'case.trace'
        trace.unlink(missing_ok=True)
        p=subprocess.run([binary,case,'--exact','--test-threads=1'],cwd=tree/'apple/tool',
                    env=dict(os.environ,ORIGIN_TRACE=str(trace)),stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        assert p.returncode==0 and '1 passed;' in p.stdout,p.stdout
        record[case]=sorted(set(trace.read_text().splitlines())) if trace.exists() else []
    path=root/(module.split('::')[1]+'-calls.json')
    if path.exists():
        previous=json.loads(path.read_text())
        assert set(record)==set(previous)
        for name,hits in previous.items():
            assert not hits or record[name],name
    path.write_text(json.dumps(record,indent=2)+'\n')
    matched=sum(bool(v) for v in record.values())
    summary=dict(module=module,passed=len(record),observed=matched,
                 absent=[name for name,calls in record.items() if not calls])
    print(summary,flush=True)
    return summary
if __name__=='__main__':
    import sys
    cases(Path.cwd(),Path(os.environ['RUST_TREE']),Path(os.environ['ORIGIN_WORK'])/'providers',sys.argv[1])
