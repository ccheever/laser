"""Replay a failing witness for every compiled mutation in one fresh K run."""
import json,os,re,subprocess,hashlib
from sweep import inputs,sha,receipt
from join_design import root
from design_replay import replay

def variants(code,offset,test,number):
    # Rename just the changed function and the path from its witness.
    # Sibling imports, untouched callees and test inputs stay identical.
    matches=list(re.finditer(r'^(?:pub )?fn (\w+)\(',code,re.M))
    changed=max((m for m in matches if m.start()<=offset),key=lambda m:m.start())[1]
    bodies={}
    for m in matches:
        end=re.search(r'\n(?=[^ \n])',code[m.end():])
        bodies[m[1]]=code[m.start():m.end()+end.start() if end else len(code)].rstrip()
    assert test in bodies
    keep={changed}
    def paths(name,seen):
        if name in keep: return True
        if name in seen: return False
        seen.add(name)
        children=set(re.findall(r'\b(\w+)\(',bodies[name]))&bodies.keys()
        for child in sorted(children):
            if paths(child,seen): keep.add(name)
        return name in keep
    assert paths(test,set()),(test,changed)
    label='test_cl_mutation_'+str(number)
    renames={key:(label if key==test else 'mut_'+str(number)+'_'+key) for key in keep}
    out=[]
    for k in sorted(keep):
        body=re.sub(r'\b\w+(?=\()',lambda m:renames.get(m[0],m[0]),bodies[k])
        out.append(body.replace('pub fn ','fn ',1))
    return label,'\n\n'.join(out)

def assemble(work,source,rows,pin,records):
    parts=[source]
    witnesses={}
    def add(name,tests,pos,old,new,witness,digest=None):
        assert source[pos:pos+len(old)]==old
        changed=source[:pos]+new+source[pos+len(old):]+tests
        if digest: assert sha(changed.encode())==digest,name
        label,text=variants(changed,pos,witness,len(witnesses))
        witnesses[label]=name
        parts.append(text)
    for p,record in sorted(records.items()):
        tests,stamp=inputs(work,source,rows,p,pin)
        suites=receipt(record,p,stamp)
        assert suites is not None,p
        body=(root/p).read_text()
        start=source.rindex(body)
        lines=body.splitlines(True)
        for i,row in enumerate(record['cases']):
            if row['result']=='rejected': continue
            pos=start+sum(map(len,lines[:int(row['line'])-1]))+row['column']-1
            add(p+'#'+str(i+1),tests,pos,row['was'],row['became'],row['failures'][0],suites[i])
    # The original two scope changes had equal public results because
    # a later guard caught the invalid ID. Exercise the direct consumers.
    tests,_=inputs(work,source,rows,'scope_lookup.lsrk',pin)
    for label,old in [('invalid_frame','parent>=4294967293'),('conflicting_type','ty>=4294967293')]:
        assert source.count(old)==1
        add(label,tests,source.index(old),old,old.replace('>=','>'),'test_cl_design_0')
    tests=replay(rows)
    for tag,old,new,case in [
        ('m1','>=0.999999999','>=0.99','opacity_edge'),
        ('m2','for j in 2..<4:', 'for j in 2..<3:','folded_role'),
        ('m9','CL_DESIGN_LINE+%(band*%CL_DESIGN_BAND)+%line','CL_DESIGN_LINE+(band*CL_DESIGN_BAND)+line','package_wrap')]:
        assert source.count(old)==1
        add(tag,tests,source.index(old),old,new,'test_cl_design_'+case)
    return '\n\n'.join(parts)+'\n',witnesses

def challenge(work,source,rows,pin):
    records=json.loads((root/'oracle/mutations.json').read_text())
    assert set(records)==set((root/'sources.txt').read_text().split())
    code,witnesses=assemble(work,source,rows,pin,records)
    (work/'challenge.lsrk').write_text(code)
    proc=subprocess.run([os.environ['LASER'],'test','challenge.lsrk','--json'],cwd=work,capture_output=True,text=True)
    (work/'challenge.log').write_text(proc.stdout+proc.stderr)
    report=json.loads(proc.stdout)
    entry,=report['entries']
    assert proc.returncode==1 and not report['ok'] and report['test_report_version']==2
    assert not report['entry_errors'] and entry['path']=='challenge.lsrk' and entry['status']=='complete',entry['error']
    assert not report['fuel_exhausted'] and set(report['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    failed={r['name'] for r in entry['tests'] if r['status']=='failed'}
    passed={r['name'] for r in entry['tests'] if r['status']=='passed'}
    assert passed==set(re.findall(r'^(?:pub )?fn (test_sc_\w+)\(',source,re.M))
    assert len(failed)==report['failed']==len(report['failures'])
    assert failed==witnesses.keys(),[witnesses[k] for k in witnesses.keys()-failed]
    assert len(entry['tests'])==len(failed)+len(passed)
    print('Live mutant tests refused',len(failed),flush=True)
    return dict(command='laser test challenge.lsrk --json',refused=len(failed),witnesses=witnesses,
                suite_sha256=hashlib.sha256(code.encode()).hexdigest())
