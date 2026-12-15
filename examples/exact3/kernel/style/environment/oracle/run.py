from pathlib import Path
import sys,os
root=Path(__file__).resolve().parents[2]
here=Path(__file__).resolve().parent
sys.path.insert(0,str(root/'oracle'))

def tests():
    vectors=[bytes.fromhex(line.split()[1]) for line in (here/'vectors.txt').read_text().splitlines()]
    text=(here/'replay.lsrk').read_text()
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
    main=(here.parent/'env.lsrk').read_text()+'\n'+(here.parent/'cells.lsrk').read_text()
    main+='\n'+(here.parent/'comparison.lsrk').read_text()+'\n'+(here.parent/'units.lsrk').read_text()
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
    path.write_text(code()+'\n'+tests())
    os.execv(os.environ['LASER'],[os.environ['LASER'],'test',str(path),'--json'])
