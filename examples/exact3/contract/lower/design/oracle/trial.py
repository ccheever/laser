"""Run inside kmutate's copy. A compiler rejection earns no test credit."""
from pathlib import Path
import hashlib,json,os,re,subprocess,sys

def focus(source):
    # Keep whole declarations and transitive callees of the selected
    # replay. Recompute from the mutated copy (including changed calls).
    matches=list(re.finditer(r'^(?:@[^\n]*\n)*(?:pub )?(?:fn|const|record|sum|owner) (\w+)',source,re.M))
    parts={}
    for i,m in enumerate(matches):
        assert m[1] not in parts
        parts[m[1]]=source[m.start():matches[i+1].start() if i+1<len(matches) else len(source)]
    todo=[name for name in parts if name.startswith('test_cl_design_')]
    seen=set()
    used=set()
    while todo:
        key=todo.pop()
        if key in seen: continue
        seen.add(key)
        body=re.sub(r'"(?:[^"\\]|\\.)*"|//[^\n]*','',parts[key])
        words=set(re.findall(r'\b\w+\b',body))
        used.update(words)
        todo.extend(words & parts.keys()-seen)
    # Inferred record results also require the declaration in scope.
    for module in re.findall(r'^from "([^"]+)" import ',source,re.M):
        for name,signature in re.findall(r'^pub fn (\w+)([^\n]+)',Path(module).read_text(),re.M):
            if name in used: used.update(re.findall(r'\b[A-Z]\w+',signature))
    if "ClDesignState" in used: used.add("ClNoted")
    if "ClSourceMap" in used: used.add("ClThemeOrigin")
    imports=[]
    for line in source[:matches[0].start()].splitlines():
        if not line.startswith('from '): continue
        header,names=line.split(' import ')
        wanted=[n.strip() for n in names.split(',') if n.strip() in used]
        if wanted: imports.append(header+' import '+', '.join(wanted))
    return '\n'.join(imports)+'\n'+''.join(v for k,v in parts.items() if k in seen)

def execute():
    files=Path('sources.txt').read_text().split()
    full=Path('prefix').read_text()+'\n'.join(Path(f).read_text() for f in files)+Path('tests').read_text()
    text=focus(full)
    Path('trial.lsrk').write_text(text)
    cmd=[os.environ['LASER'],'test','trial.lsrk','--json']
    proc=subprocess.run(cmd,capture_output=True,text=True)
    key=hashlib.sha256(full.encode()).hexdigest()
    dst=Path(os.environ['DESIGN_OBSERVATIONS'])
    (dst/(key+'.log')).write_text(proc.stdout+proc.stderr)
    report=json.loads(proc.stdout)
    expected=set(re.findall(r'^(?:pub )?fn (test_\w+)\(',text,re.M))
    status='rejected'
    failed=[]
    if report.get('test_report_version')==2 and not report['entry_errors']:
        entry,=report['entries']
        assert entry['path']=='trial.lsrk' and entry['status']=='complete' and not entry['error']
        assert set(report['arms'])=={'native-o3','native-asan-ubsan','pilot'} and not report['fuel_exhausted']
        tests=entry['tests']
        assert expected and len(tests)==len(expected) and expected=={t['name'] for t in tests}
        assert all(t['status'] in ('passed','failed') for t in tests)
        failed=[t['name'] for t in tests if t['status']=='failed']
        assert len(failed)==report['failed']==len(report['failures'])
        assert len(tests)==report['passed']+len(failed)
        assert proc.returncode==int(bool(failed)) and report['ok']==(not failed)
        status='refused' if failed else 'survived'
    elif proc.returncode!=1 or report['entries'][0]['status']!='rejected' or not report['entries'][0]['error']:
        raise SystemExit('unexpected compiler or runner error')
    record=dict(status=status,tests=len(expected),failures=failed)
    with (dst/'runs.jsonl').open('a') as log:
        log.write(json.dumps(record)+'\n')
    return int(status!='survived')

if __name__=='__main__':
    sys.exit(execute())
