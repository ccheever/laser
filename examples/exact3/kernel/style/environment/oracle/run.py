from pathlib import Path
import sys,os
root=Path(__file__).resolve().parents[2]
here=Path(__file__).resolve().parent
sys.path.insert(0,str(root/'oracle'))

def tests(only=None):
    vectors=[bytes.fromhex(line.split()[1]) for line in (here/'vectors.txt').read_text().splitlines()]
    snap=[v for v in vectors if 13<=v[0]<=16]
    vectors=[v for v in vectors if v[0]<=12]
    text=(here/'snapshot.lsrk').read_text()
    for i in range(0,len(snap),60):
        word=''.join('\\x%02x'%c for c in b''.join(snap[i:i+60]))
        text+=f'\n@export_abi\nfn test_ks_snap_{i}() -> bool:\n\tfacets fuel\n\treturn ks_snapshot_replay(b"{word}")\n'
    if only=='snapshot': return text
    text+='\n'+(here/'replay.lsrk').read_text()
    for i in range(0,len(vectors),80):
        raw=b''.join(vectors[i:i+80])
        word=''.join('\\x%02x'%c for c in raw)
        text+=f'\n@export_abi\nfn test_ks_environment_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn ks_replay_environment(b"{word}")\n'
    import re
    return text+'\n'+re.sub('^from .* import .*$','',(root/'shared/comparison_tests.lsrk').read_text(),flags=re.M).replace('pub fn test_', 'fn test_')

def code():
    from focus import focus
    base=root/'vendor/base/snapshot/007'
    files=[base/'text.lsrk',base/'libm/integral.lsrk']+[root/('vendor/num/'+name+'.lsrk') for name in ('records','decimal','writer','lib','digits','text','utf8')]
    files.extend(root/(name+'.lsrk') for name in ('types','words','position_try','style_viewport','shared/records','shared/comparison','calc/value','calc/codec'))
    import re
    body='\n'.join(re.sub('^from .* import .*$', '', p.read_text(), flags=re.M) for p in files)
    main='\n'.join(re.sub('^from .* import .*$', '', (here.parent/name).read_text(),flags=re.M)
                   for name in (here.parent/'SOURCES.txt').read_text().splitlines())
    return focus(body+'\n'+main,main,tests())

if __name__=='__main__' and sys.argv[1:]==['--joined']:
    sys.argv.pop()
    import check as c, writers, json
    c.work.mkdir(parents=True,exist_ok=True)
    result=writers.mutation_pass(here,code(),tests(),c.run,c.laser,c.arms,c.work)
    result['commands']=c.stage['commands']
    (here.parent/'joined.json').write_text(json.dumps(result,indent=2)+'\n')
    print(result['tests'],len(result['refused']))
elif __name__=='__main__':
    path=Path(os.environ['KMUTATE_ROOT'])/'environment_replay.lsrk'
    if sys.argv[1:]==['snapshot']:
        from focus import focus
        unit=(here.parent/'snapshot.lsrk').read_text().split('\n',1)[1]
        cases=tests('snapshot')
        path.write_text(focus(code(),unit,cases)+'\n'+cases)
    else:
        path.write_text(code()+'\n'+tests())
    os.execv(os.environ['LASER'],[os.environ['LASER'],'test',str(path),'--json'])
