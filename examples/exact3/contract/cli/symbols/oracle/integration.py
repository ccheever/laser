import collections, gzip, hashlib, json, os, re, shutil, struct, subprocess
from pathlib import Path
from adapter.install import focused, install, suite, restore

group=Path.cwd()

def sanitize(text):
    # The test fixture embeds the process id and the system temp root.
    for prefix in (str(Path(os.environ['TMPDIR']).resolve()),os.environ['TMPDIR'].rstrip('/')):
        text=text.replace(prefix+'/exact-symbols-','fixtures/').replace(prefix+'/symbols/field-inputs/','fixtures/')
    return re.sub(r'(fixtures/[^/" ]+)-[0-9]+/',r'\1/',text)

def normalize(p,links,nested,paths=False):
    data=bytearray(p)
    if not links: return data
    def word(at):
        return struct.unpack_from('<I',data,at)[0]
    ans=data[:word(links[0])]
    for i in links:
        at=word(i)
        n=word(at)
        s=data[at+4:at+4+n]
        if nested is not None and i==20:
            s=normalize(s,nested,None)
        elif paths and (i-4)%8==0:
            parts=[]
            cursor=0
            while cursor<len(s):
                size=struct.unpack_from('<I',s,cursor)[0]
                parts.append(s[cursor+4:cursor+4+size])
                cursor+=4+size
            # Retain equality and extension bytes, remove local scratch components.
            label=sanitize(b'/'.join(parts).decode())
            s=label.encode()
        else:
            s=sanitize(s.decode()).encode()
        struct.pack_into('<I',ans,i,len(ans))
        ans.extend(struct.pack('<I',len(s)))
        ans.extend(s)
    return ans

def test_env(work):
    os.environ['CARGO_TARGET_DIR']=str(work/'tree/target')
    os.environ['TMPDIR']=str(work.parent)
    os.environ['CARGO_PROFILE_TEST_DEBUG']='0'

def invoke(work,cmd,name):
    with (work/(name+'.log')).open('w') as f:
        return subprocess.call(cmd,cwd=work/'tree',stdout=f,stderr=subprocess.STDOUT)

def capture(work,rust):
    tree=work/'tree'
    test_env(work)
    install(work,tree,rust,False)
    output=work/'capture'
    if output.exists(): shutil.rmtree(output)
    output.mkdir()
    os.environ['SYMBOL_CAPTURE']=str(output)
    cmd=focused[:-1]+['action_hints',focused[-1]]
    (work/'field-inputs/calls').unlink(missing_ok=True)
    code=invoke(work,cmd,'capture')
    del os.environ['SYMBOL_CAPTURE']
    print((work/'capture.log').read_text()[-850:])
    return collect(work,cmd,code)

def collect(work,cmd,code):
    output=work/'capture'
    status=(work/'capture.log').read_text()
    assert 'test result:' in status and 'fatal runtime error' not in status
    failed=sorted(re.findall(r'^test (.*?) \.\.\. FAILED$',status,re.M))
    if code: assert failed and all(n.startswith('visible_fields::') for n in failed)

    cases=[]
    for file in output.iterdir():
        for line in file.read_text().splitlines():
            k,p,links,nested,result=json.loads(line)
            payload=normalize(p,links,nested if k.endswith('symbols_json') else None,k=='symbol_file_by_file')
            cases.append(json.dumps([k,list(payload),sanitize(result)],separators=(',',':')))
    print('captured',len(cases),'distinct',len(set(cases)))
    data=('\n'.join(sorted(set(cases)))+'\n').encode()
    (work/'capture.jsonl').write_bytes(data)
    fields=[json.loads(x) for x in (work/'field-inputs/calls').read_text().splitlines()]
    archive=('\n'.join(json.dumps(row) for row in fields)+'\n').encode()
    (work/'fields.jsonl').write_bytes(archive)
    return data,dict(command=' '.join(cmd),exit=code,failures=failed,calls=len(cases),unique=len(set(cases)),
                     field_calls=len(fields),field_tests=len(set(k for k,s in fields)))

def counts(work,rust,name,code,cmd):
    path=work/(name+'.log')
    s=path.read_text(errors='replace')
    results=re.findall(r'^test (.*?) \.\.\. (ok|FAILED|ignored[^\n]*)$',s,re.M)
    summaries=re.findall(r'test result: \S+ (\d+) passed; (\d+) failed; (\d+) ignored',s)
    observed=tuple(sum(map(int,column)) for column in zip(*summaries))
    assert observed and sum(observed)==len(results) and 'fatal runtime error' not in s
    outcomes=hashlib.sha256(json.dumps(sorted(results)).encode()).hexdigest()
    expected=set()
    for m in ('symbols','visible_fields'):
        path=Path('contract/cli/tests/it')/(m+'.rs')
        assert (rust/path).read_bytes()==(work/'tree'/path).read_bytes()
        expected.update(m+'::'+x for x in re.findall(r'#\[test\]\s*fn (\w+)\(', (rust/path).read_text()))
    passed=[n for n,r in results if r=='ok']
    failures=sorted(n for n,r in results if r=='FAILED')
    dep=re.split('Running unittests src/lib.rs .*?exact[-_]agent[-_]mcp',s,maxsplit=1)
    logs=s.replace(str(work.parent),'$SCRATCH').replace(str(rust),'$RUST_TREE')
    (group/'oracle'/(name+'.log.gz')).write_bytes(gzip.compress(logs.encode(),mtime=0))
    return dict(command=' '.join(cmd),outcomes=outcomes,log='oracle/'+name+'.log.gz',exit=code,passed=len(passed),failed=len(failures),failures=failures,
                ignored=sum(r.startswith('ignored') for _,r in results),
                dependent=len(re.findall(r'^test .* \.\.\. ok$',dep[1],re.M)) if len(dep)>1 else 0,
                assigned=len(expected.intersection(passed)),missing=sorted(expected-set(passed)))

def stage(work,rust):
    script=group.parent/'oracle/adapter/integrate.py'
    tree=work/'tree'
    marker=work/'verified-stock'
    origin=str(rust)+' '+os.environ['EXACT3_PIN']
    cached=(tree/'.cli-scratch-copy').is_file() and (tree/'.git/index').is_file()
    if cached and marker.exists() and marker.read_text()==origin:
        restore(work,rust)
        dirty=subprocess.run(['git','diff','--quiet'],cwd=tree)
        added=subprocess.check_output(['git','ls-files','--others','--exclude-standard','--',':!target'],cwd=tree,text=True)
        cached=not dirty.returncode and not (set(added.splitlines())-{'.cli-scratch-copy'})
    else: cached=False
    if not cached:
        subprocess.run(['python3',script,'stock'],cwd=work,check=True)
        marker.write_text(origin)
    # Do not let old adapter artifacts survive an mtime-preserving copy.
    for f in (work/'tree/contract/cli/src').glob('symbols*.rs'):
        f.touch()
    test_env(work)
    return invoke(work,suite,'stock')

def integrated(work,rust,report):
    test_env(work)
    install(work,work/'tree',rust,True)
    rc=invoke(work,focused,'focused')
    report['rungs']['3'].append(counts(work,rust,'focused',rc,focused))
    focus=report['rungs']['3'][-1]
    if not focus['passed'] or focus['missing']!=report['rungs']['3'][0]['missing']:
        raise RuntimeError('see focused.log')
    rc=invoke(work,suite,'adapter')
    row=counts(work,rust,'adapter',rc,suite)
    report['rungs']['3'].append(row)
    stock=report['rungs']['3'][0]
    report['only_adapter']=sorted(set(row['failures'])-set(stock['failures']))
    report['only_stock']=sorted(set(stock['failures'])-set(row['failures']))
    assert row['dependent']>0 and row['dependent']==stock['dependent']
    assert row['missing']==stock['missing'] and not report['only_adapter']
    assert row['passed']+row['failed']==stock['passed']+stock['failed']
