from pathlib import Path
import shutil,json
from replay import lit

def fixtures():
    a='component SecretPayrollScreen\n  state secretSalary = 100\n  view\n    text "hi"\n'
    b='component Second\n  state x = 1\n  state y = 2\n  action save:\n    x = 2\n  view\n    text "ok"\n'
    bad='component Broken\n  view\n    ???\n'
    app='{"name":"SecretPayroll","app":{"id":"com.exact.secret","name":"SecretPayroll"}}\n'
    hosts='{"hosts":["windows","ios","tvos","web","linux","android","watchos","ios","macos","ignored"]}'
    cases=[(None,None),(b'\xff',None),(bad,app),(a,app),(a,None),(a+b,hosts),(a+a.replace('SecretPayrollScreen','Second'),hosts)]
    for m in ['{}','[]','null','{"hosts":"ios"}','{"hosts":["ios"],"hosts":null}',
              '{"hosts":["ios"],"hosts":["linux"]}','{"hosts":["ios"]}x','{"hosts":["ios",]}',
              '{"hosts":["android",1,["web"],{"a":"ios"}]}','{"a":{"hosts":["linux"]}}',
              '{"h\\u006fsts":["\\u0069os","\\u0077eb"]}','{"hosts":["IOS","","a long string"]}',
              '{"hosts":["ios"],"x":1e500}','{"hosts":["ios"],"x":123}',
              '{"hosts":["macos"],"x":['+'['*129+']'*129+']}',
              '{"hosts":["macos"],"b":["linux"]}','{"hosts":["watchos","watchos"]}',hosts]:
        cases.append((a,m))
    for host in ['android','ios','linux','macos','tvos','watchos','web','windows']:
        cases.append((bad,json.dumps({'hosts':[host]})))
    return cases

def compare(run,w,oracle,capture=False):
    original=run.tree/'cli/src/ops/feedback/surface.rs'
    shutil.copy(original,w)
    header=original.read_text().split('pub fn compute_exact3_surface_summary(')[0]
    (w/'adapted.rs').write_text(header+(oracle/'adapter/surface.rs').read_text())
    shutil.copy(oracle/'surface_cases.rs',w)
    run.link(w/'surface_cases.rs','surface_cases','-L','.','-lstatic=manual',crates=['serde','contract_syntax'])
    project=w/'project'
    for i,(contract,app) in enumerate(fixtures()):
        p=project/str(i)
        p.mkdir(parents=True)
        for f,data in [('app.contract',contract),('app.json',app)]:
            if data is not None:(p/f).write_bytes(data if isinstance(data,bytes) else data.encode())
    out=run.run(w/'surface_cases')
    assert len(out.splitlines())==len(fixtures())
    if capture and not (oracle/'surface.jsonl').exists():(oracle/'surface.jsonl').write_text(out)
    assert out==(oracle/'surface.jsonl').read_text()
    for name in ['app.contract','app.json']:shutil.copy(project/'6'/name,project)
    return len(fixtures())

def replay(oracle):
    expected=list(map(json.loads,(oracle/'surface.jsonl').read_text().splitlines()))
    assert len(expected)==len(fixtures())
    words=['android','ios','linux','macos','tvos','watchos','web','windows',
           expected[3][1]['Ok']['kind'],expected[2][1]['Ok']['auditCodes'][0],
           expected[0][1]['Err'],expected[1][1]['Err'].split(': ')[0]+': ','app.contract','app.json']
    tests='''
fn xf_label(id: u32,w: Slice[u8]) -> bool:
    var buf: FixedArray[u8,64]=fixed_new()
    let n=xcli_surface_text(id:,edit dst: buf.as_mut_slice())
    return n==as_i64(w.len) and buf.as_slice().eq_at(0,w)
'''.replace('    ','\t')
    for i,(inputs,(rows,result)) in enumerate(zip(fixtures(),expected)):
        app=inputs[1]
        lines=[f'pub fn test_xcli_surface_{i}() -> bool:', 'var st: FixedArray[u32,6]=fixed_new()',
               'var r: FixedArray[u32,8]=fixed_new()']
        for j,x in enumerate(rows or []):lines.append(f'r[{j}]={x}')
        for j,status in enumerate([True,i!=0,i!=1,rows is not None,app is not None]):
            stop=j in (1,2) and not status
            op=9+j if stop else j+1
            lines.append(f'if xcli_surface(op: {j},ok: {str(status).lower()},rows: r.as_slice().take({len(rows or [])}),app: {lit(app or "")},edit st: st.as_mut_slice())!={op}: return false')
            if stop:break
        if 'Ok' in result:
            answer=result['Ok']
            mask=sum(1<<words.index(v) for v in answer['hostTargets'])
            for j,val in enumerate([answer['screenCount'],answer['stateCount'],answer['actionCount'],mask,len(answer['auditCodes'])],1):
                lines.append(f'if st[{j}]!={val}: return false')
        if i<len(words):lines.append(f'return xf_label(id: {i},w: {lit(words[i])})')
        else:lines.append('return true')
        tests+='\n\t'.join(lines)+'\n'
    return tests

def mutations(run,batch,body,tests):
    seeds=[
        ('missing','if not ok: st[0]=10','if not ok: st[0]=11','surface_0'),
        ('read','if not ok: st[0]=11','if not ok: st[0]=10','surface_1'),
        ('parse','if not ok: st[5]=1','if not ok: st[5]=0','surface_2'),
        ('screen','st[1]=rows.len/4','st[1]=rows.len/2','surface_5'),
        ('state','st[2]+=rows[j]','st[2]+=1','surface_5'),
        ('action','st[3]+=rows[j]','st[3]+=1','surface_5'),
        ('host','mask=mask|xf_host','mask=mask&xf_host','surface_5'),
        ('default','st[4]=64','st[4]=32','surface_4'),
        ('kind','b"exact3-structural-v1"','b"any"','surface_8'),
    ]
    return batch.refuse(run,body,tests,['surface'],seeds,5,'feedback')
