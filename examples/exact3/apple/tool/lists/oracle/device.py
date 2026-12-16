import json,shutil,os,re,hashlib
from pathlib import Path
from cases import lit

def reference(rust):
    text=(rust/'apple/tool/src/simulator.rs').read_text()
    src=text[text.index('/// One event observed'):text.index('/// The simulator commands')]
    stale=text.split('for stale in ')[1].split('] {')[0]
    src+='fn stale(name:&str)->[String;3]{'+stale+']}\n'
    tests=rust/'apple/tool/tests'
    names=[]
    for name in ['list','list/measurement','list/row_recycle','list/window_work','nested_paging']:
        code=(tests/(name+'.rs')).read_text()
        for item in re.findall(r'"((?:list|text-measurement|recycle|list-window-\{rows\}|paging)\.json)"',code):
            for n in [100,10000]:
                value=item.replace('{rows}',str(n))
                if value not in names: names.append(value)
    assert len(names)==6, names
    return src+f'fn names()->[&\'static str;{len(names)}]{{{json.dumps(names)}}}\n'+Path('oracle/devices.rs').read_text()

def join(work):
    directory=Path('../devices')
    release=max(p for p in Path('../../../base/snapshot').iterdir() if p.is_dir() and p.name.isdigit())
    for file in (directory/'vendor/base').glob('*.lsrk'):
        assert file.read_bytes()==(release/file.name).read_bytes(), file
        shutil.copyfile(file,work/file.name)
    print('devices base',release.name,flush=True)
    shutil.copyfile('../types.lsrk',work/'types.lsrk')
    imports={}
    body=[]
    for path in (directory/'order').read_text().splitlines():
        for line in (directory/path).read_text().splitlines():
            if line.startswith('from "'):
                dep,names=line.split(' import ')
                imports.setdefault(dep,set()).update(names.split(', '))
            else: body.append(line)
    source='\n'.join([dep+' import '+', '.join(sorted(names)) for dep,names in imports.items()]+body)+'\n'

    shared=Path('../shared')
    pending=re.findall(r'^from "shared/(\w+\.lsrk)"',source,re.M)
    copied=set()
    while pending:
        name=pending.pop()
        if name in copied: continue
        copied.add(name)
        module=shared/name
        shutil.copyfile(module,work/name)
        pending.extend(dep for dep in re.findall(r'^from "(\w+\.lsrk)"',module.read_text(),re.M)
                       if (shared/dep).is_file())
    return source.replace('from "shared/', 'from "')

def cases(rows):
    tests=[]
    for i,(kind,name,*row) in enumerate(rows):
        size=len(row[-1].encode())
        steps=[f'var d: FixedArray[u8,{max(1,size)}]=fixed_new()']
        if kind=='tree':
            which,expected=row
            steps+=[f'let n=at_simulator_tree(name: {lit(name)}, which: {which}, edit d: d.as_mut_slice())',
                    f'return n=={size} and d.as_slice().eq_at(0,{lit(expected)})']
        else:
            assert kind=='event'
            raw,tag,pid,message=row
            def call(s):
                return f'at_events_next(s: {lit(s)}, waiting: {lit(name)}, received: {str(bool(s)).lower()}, edit pid: pid.as_mut_slice(), edit d: d.as_mut_slice())'
            steps+=['var pid: FixedArray[i32,1]=fixed_new()','var result_word='+call(raw),
                    'if result_word==12884901888: result_word='+call(''),
                    f'return result_word=={(tag<<32)+size} and pid[0]=={pid} and d.as_slice().eq_at(0,{lit(message)})']
        tests+=[f'\npub fn test_at_lists_{kind}_{i}() -> bool:\n\tfacets fuel\n\t'+'\n\t'.join(steps)+'\n']
    return ''.join(tests)

def verify(work,run,laser,native):
    rows=list(map(json.loads,Path('oracle/device.jsonl').read_text().splitlines()))
    src=join(work)
    (work/'device_tests.lsrk').write_text(src+cases(rows))
    cmd=[laser,'test','device_tests.lsrk','--pilot-fuel','200000000','--json']
    result=json.loads(run(cmd,env=native))
    assert result['ok'] and result['passed']==len(rows)>0 and not result['failed']
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
    assert [(e['path'],e['status']) for e in result['entries']]==[('device_tests.lsrk','complete')]
    data=dict(command=['laser',*cmd[1:]],passed=result['passed'],arms=result['arms'],source=hashlib.sha256(src.encode()).hexdigest())
    print(data,flush=True)
    return data
