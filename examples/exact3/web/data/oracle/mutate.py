"""Run only the transitive K definitions used by tests of the mutated file."""
import re,sys,os,subprocess
from pathlib import Path
from replay import cases
import json
from outcome import outcome


def definitions(source):
    source="\n".join(line for line in source.splitlines() if line.strip() and not line.startswith("//"))
    return {m[1]:m[0] for m in re.finditer(
        r'(?m)^(?:pub )?(?:fn|record|sum|const) (\w+)[^\n]*(?:\n\t[^\n]*)*',source)}


def subset(target):
    items={}
    for name in Path('order').read_text().splitlines():
        items.update(definitions(Path(name).read_text()))
    items.update(definitions((Path(os.environ['WEB_SHARED'])/'types.lsrk').read_text()))
    items.update(definitions(cases()))
    local=set(definitions(Path(target).read_text()))
    edges={name:set(re.findall(r'\b\w+\b',body)).intersection(items) for name,body in items.items()}
    def closure(start):
        visited=set()
        todo=list(start)
        while todo:
            name=todo.pop()
            if name not in visited:
                visited.add(name)
                todo.extend(edges[name])
        return visited
    tests=[name for name in items if name.startswith('test_web_') and closure([name])&local]
    assert tests,target
    chosen=closure(tests)
    prefix=''
    if 'web_data_prepare' in chosen:
        prefix='from "digest.lsrk" import base_sha256\n'
        (Path(os.environ['TMPDIR'])/'digest.lsrk').write_bytes(Path('vendor/base/digest.lsrk').read_bytes())
    if 'web_data_files' in chosen:
        prefix+=Path('files.lsrk').read_text().splitlines()[0]+'\n'
        shared=Path(os.environ['WEB_SHARED'])/'shared/file_map.lsrk'
        (Path(os.environ['TMPDIR'])/'file_map.lsrk').write_bytes(shared.read_bytes())
    used=set(re.findall(r'\b\w+\b',' '.join(items[n] for n in chosen)))
    diag=sorted(used.intersection({'Diagnostic','DiagnosticText','DiagnosticRange','diagnostic_new','diagnostic_none'}))
    if diag:
        prefix+='from "web_diag.lsrk" import '+', '.join(diag)+'\n'
        shared=Path(os.environ['WEB_SHARED']).parent/'diag/shared/diagnostic.lsrk'
        (Path(os.environ['TMPDIR'])/'web_diag.lsrk').write_bytes(shared.read_bytes())
    return prefix+'\n'.join(v for k,v in items.items() if k in chosen)+'\n'


if __name__=='__main__':
    src=Path(os.environ['TMPDIR'])/('mut'+str(os.getpid())+'.lsrk')
    try:
        code=subset(sys.argv[1])
        src.write_text(code)
        p=subprocess.run([os.environ['LASER'],'test',src,'--json','--native-timeout-ms','3600000'],capture_output=True,text=True)
        record=outcome(p.returncode,p.stdout,code,src)
        if 'WEB_AUDIT_LOG' in os.environ:
            original=Path(os.environ['WEB_ORIGINAL']).read_text().splitlines()
            actual=Path(sys.argv[1]).read_text().splitlines()
            record['changes']=[[i,line.strip()] for i,line in enumerate(actual,1)
                               if i>len(original) or original[i-1]!=line]
            with Path(os.environ['WEB_AUDIT_LOG']).open('a') as f:
                print(json.dumps(record),file=f)
        if record['result']=='build_error':
            print(p.stderr,p.stdout,file=sys.stderr)
            if 'WEB_AUDIT_LOG' in os.environ:
                with Path(os.environ['WEB_AUDIT_LOG']).with_suffix('.errors').open('a') as f:
                    print(record,p.stderr,p.stdout,file=f)
            sys.exit(2)
        print(json.dumps(record))
        sys.exit(1 if record['result']=='refused' else 0)
    finally:
        src.unlink(missing_ok=True)
